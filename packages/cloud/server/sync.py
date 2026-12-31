# SPDX-License-Identifier: MIT
"""Portable, opt-in working folder for document apps. Requires Python 3.11+."""
import argparse
import base64
import getpass
import hashlib
import http.client
import json
import os
import ntpath
from pathlib import Path, PureWindowsPath
import secrets
import sqlite3
import tempfile
import time
import webbrowser
from urllib.parse import quote, unquote, urlsplit
import xml.etree.ElementTree as ET

BLOCK = 1024 * 1024


class SyncError(Exception):
    pass


def reserved(name):
    # Check Windows names even on a Mac/Linux client sharing the same folder.
    # Python 3.13 added ntpath.isreserved and 3.15 removed Path.is_reserved.
    if hasattr(ntpath, "isreserved"):
        return ntpath.isreserved(name)
    return PureWindowsPath(name).is_reserved()


def safe(name):
    return bool(name and not name.startswith((".", "~")) and not name.endswith((" ", ".", "~"))
                and not reserved(name)
                and all(c.isprintable() and c not in '/\\:*?"<>|' for c in name))


def fingerprint(target):
    if target.is_symlink() or not target.is_file() or target.stat().st_nlink != 1:
        raise SyncError("Se necesita un archivo regular sin enlaces")
    with target.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


class Client:
    def __init__(self, address, user, key, identity=None):
        p = urlsplit(address)
        if any(c.isspace() or not c.isprintable() or c == chr(92) for c in address) or not p.hostname or p.username is not None or p.query or p.fragment or p.path.rstrip("/") not in ("", "/dav"):
            raise SyncError("Dirección de servidor no válida")
        local = p.hostname in ("localhost", "127.0.0.1", "::1")
        if p.scheme != "https" and not (p.scheme == "http" and local):
            raise SyncError("El servidor remoto debe usar HTTPS")
        self.connect = http.client.HTTPSConnection if p.scheme == "https" else http.client.HTTPConnection
        self.host = p.netloc
        self.identity = json.dumps([p.scheme, p.netloc, identity or user])
        self.auth = "Basic " + base64.b64encode(f"{user}:{key}".encode()).decode()

    def request(self, method, path, headers=None, body=None, output=None):
        conn = self.connect(self.host, timeout=60)
        try:
            conn.request(method, "/dav/" + quote(path), body, {"Authorization": self.auth, **(headers or {})})
            resp = conn.getresponse()
            if resp.status not in (200, 201, 204, 207):
                raise SyncError(f"{method} HTTP {resp.status}")
            if output is not None:
                size = int(resp.getheader("Content-Length", "-1"))
                if size < 0:
                    raise SyncError("Falta el tamaño")
                while chunk := resp.read(BLOCK):
                    output.write(chunk)
                if output.tell() != size:
                    raise SyncError("Descarga incompleta")
                return None
            if method == "PROPFIND":
                data = resp.read(16 * BLOCK + 1)
                if len(data) > 16 * BLOCK or b"<!DOCTYPE" in data.upper():
                    raise SyncError("Listado no válido")
                return ET.fromstring(data)
            return resp.getheader("ETag")
        finally:
            conn.close()

    def items(self, prefix):
        listing = self.request("PROPFIND", prefix, {"Depth": "1"})
        found = {}
        parent = "/dav/" + prefix
        for row in listing.findall("{DAV:}response"):
            href = unquote(row.findtext("{DAV:}href", ""), errors="strict").rstrip("/")
            if href == parent.rstrip("/"):
                continue
            if not href.startswith(parent):
                raise SyncError("Ruta fuera de la carpeta")
            name = href[len(parent):]
            if safe(name):
                folder = row.find(".//{DAV:}collection") is not None
                tag = row.findtext(".//{DAV:}getetag")
                if not folder and (not tag or not tag.startswith('"') or not tag.endswith('"')):
                    raise SyncError("El archivo no tiene versión")
                found[name] = (folder, tag)
        return found

    def send(self, path, target, previous, digest):
        with tempfile.TemporaryFile() as temp:
            with target.open("rb") as src:
                while data := src.read(BLOCK):
                    temp.write(data)
            size = temp.tell()
            temp.seek(0)
            if hashlib.file_digest(temp, "sha256").hexdigest() != digest:
                raise SyncError("El archivo cambió durante la lectura")
            temp.seek(0)
            headers = {"If-Match": previous} if previous else {"If-None-Match": "*"}
            tag = self.request("PUT", path, {**headers, "Content-Length": str(size)}, temp)
            if not tag:
                raise SyncError("Falta la versión guardada")
            return tag

    def receive(self, path, target, tag, local, conflict):
        fd, tmp = tempfile.mkstemp(dir=target.parent, prefix=".download-")
        try:
            with os.fdopen(fd, "wb") as stream:
                self.request("GET", path, {"If-Match": tag}, output=stream)
                stream.flush()
                os.fsync(stream.fileno())
            digest = fingerprint(Path(tmp))
            if local:
                if fingerprint(target) != local:
                    raise SyncError("El archivo cambió durante la descarga")
                if conflict and digest != local:
                    other = target.with_name("conflicto-" + secrets.token_hex(6) + target.suffix)
                    os.link(target, other)
                os.replace(tmp, target)
            else:
                os.link(tmp, target)
            return digest
        finally:
            Path(tmp).unlink(missing_ok=True)

    def sync(self, root):
        if root.is_symlink():
            raise SyncError("Usa una carpeta dedicada")
        root.mkdir(mode=0o700, parents=True, exist_ok=True)
        meta = root / ".nodalia"
        if meta.is_symlink():
            raise SyncError("Metadatos no válidos")
        if not meta.exists() and any(root.iterdir()):
            raise SyncError("La primera sincronización necesita una carpeta vacía")
        meta.mkdir(mode=0o700, exist_ok=True)
        state = meta / "state.db"
        if state.is_symlink():
            raise SyncError("No se permiten enlaces")
        db = sqlite3.connect(state, timeout=1)
        try:
            with db:
                db.execute("BEGIN IMMEDIATE")
                db.execute("CREATE TABLE IF NOT EXISTS identity(value TEXT)")
                db.execute("CREATE TABLE IF NOT EXISTS files(path TEXT PRIMARY KEY, digest TEXT, tag TEXT)")
                old = db.execute("SELECT value FROM identity").fetchone()
                if old and old[0] != self.identity:
                    raise SyncError("Esta carpeta pertenece a otro dispositivo o servidor")
                if not old:
                    db.execute("INSERT INTO identity VALUES(?)", (self.identity,))
            with db:
                db.execute("BEGIN IMMEDIATE")
                self.walk(db, root, "")
        finally:
            db.close()

    def walk(self, db, folder, prefix):
        if len(prefix.encode()) > 1025 or prefix.count("/") > 128:
            raise SyncError("Ruta demasiado profunda")
        remote = self.items(prefix)
        local = {item.name for item in folder.iterdir() if safe(item.name)}
        names = local | remote.keys()
        if len({n.casefold() for n in names}) != len(names):
            raise SyncError("Nombres incompatibles por mayúsculas y minúsculas")
        for name in sorted(names):
            target = folder / name
            if target.is_symlink():
                raise SyncError("No se sincronizan enlaces")
            path = prefix + name
            is_dir, tag = remote.get(name, (False, None))
            if is_dir or target.is_dir():
                if name in remote and not is_dir:
                    raise SyncError("Conflicto entre archivo y carpeta")
                target.mkdir(mode=0o700, exist_ok=True)
                if not is_dir:
                    self.request("MKCOL", path + "/")
                self.walk(db, target, path + "/")
                continue
            previous = db.execute("SELECT digest,tag FROM files WHERE path=?", (path,)).fetchone()
            if previous and (not tag or name not in local):
                # Deletions require an explicit choice. Never erase or resurrect a document.
                print("Revisar ausencia local o remota:", path)
                continue
            digest = fingerprint(target) if name in local else None
            if tag and (not previous or previous[1] != tag):
                conflict = digest and (not previous or previous[0] != digest)
                digest = self.receive(path, target, tag, digest, conflict)
            elif digest and (not previous or previous[0] != digest):
                tag = self.send(path, target, tag, digest)
            db.execute("INSERT OR REPLACE INTO files VALUES(?,?,?)", (path, digest, tag))


def pair(address, request_input=input, browser=webbrowser.open):
    endpoint = Client(address, "", "")
    parsed = urlsplit(address)
    origin = parsed.scheme + "://" + parsed.netloc

    def send(action, data):
        conn = endpoint.connect(endpoint.host, timeout=15)
        try:
            conn.request("POST", "/cuenta/api/link/" + action, json.dumps(data),
                         {"Content-Type": "application/json", "Origin": origin})
            response = conn.getresponse()
            if response.status != 200:
                raise SyncError(f"Vinculación HTTP {response.status}")
            reply = json.loads(response.read(4096))
            if not isinstance(reply, dict):
                raise SyncError("Respuesta no válida")
            return reply
        finally:
            conn.close()

    start = send("begin", {"app":"folder"})
    code = start.get("user_code")
    secret = start.get("device_code")
    if not isinstance(code, str) or not code.isprintable() or len(code) != 11 or not secret:
        raise SyncError("Código no válido")
    verification = origin + "/cuenta/#vincular"
    print("Introduce", code, "en", verification)
    browser(verification)
    private = {"device_code":secret}
    while True:
        request_input("Pulsa Intro cuando hayas confirmado el código en la web. ")
        state = send("check", private)
        if state.get("state") == "pending":
            continue
        name = state.get("name")
        if state.get("state") != "approved" or not isinstance(name, str) or not name.isprintable():
            raise SyncError("Vinculación rechazada")
        if request_input(f"Conectar la carpeta con {name} en {origin} [s/N] ").lower() != "s":
            send("cancel", private)
            raise SyncError("Vinculación cancelada")
        result = send("finish", {**private, "name":name})
        if result.get("state") != "linked":
            raise SyncError("No se pudo completar la vinculación")
        return Client(address, result["user"], result["token"], identity="account:" + name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("server")
    parser.add_argument("user", nargs="?")
    parser.add_argument("folder", type=Path)
    parser.add_argument("--watch", action="store_true")
    args = parser.parse_args()
    if args.user:
        client = Client(args.server, args.user, getpass.getpass("Clave del dispositivo: "))
    else:
        client = pair(args.server)
    while True:
        try:
            client.sync(args.folder)
        except (OSError, SyncError, http.client.HTTPException, sqlite3.Error, ET.ParseError) as error:
            if not args.watch:
                raise
            print("Sincronización pendiente:", error)
        if not args.watch:
            break
        time.sleep(30)
