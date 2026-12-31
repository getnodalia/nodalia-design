# SPDX-License-Identifier: MIT
"""Standalone Nodalia Cloud server. HTTP on loopback or behind a TLS proxy."""
import argparse
import base64
import contextlib
import os
import re
import sqlite3
import tempfile
import threading
from email.utils import formatdate
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import quote, unquote, urlsplit

import accounts
import recovery
import billing
import integrations
import storage as store
from storage import BLOCK, Failure

METHODS = "OPTIONS, PROPFIND, GET, HEAD, PUT, MKCOL, MOVE, DELETE"


def dav_path(raw):
    if not raw.startswith("/") or "?" in raw or "#" in raw or re.search(r"%(?![0-9a-fA-F]{2})", raw):
        raise Failure(400)
    if raw in ("/dav", "/dav/"):
        return ""
    if not raw.startswith("/dav/"):
        raise Failure(404)
    parts = [unquote(x, errors="strict") for x in raw[5:].removesuffix("/").split("/")]
    for part in parts:
        if part in ("", ".", "..") or len(part.encode()) > 255 or any(
            x in "/\\" or not x.isprintable() for x in part
        ):
            raise Failure(400)
    value = "/".join(parts)
    if len(value.encode()) > 1024:
        raise Failure(414)
    return value


def listing(db, space, row, depth):
    if depth not in ("0", "1"):
        raise Failure(403)
    rows = [row]
    if depth == "1" and row["folder"]:
        rows.extend(db.execute("SELECT * FROM nodes WHERE space=? AND parent=? AND path<>'' ORDER BY path",
                               (space, row["path"])))
        if not row["path"]:
            rows.extend(recovery.incoming(db, space))
    used, quota = store.usage(db, space)
    out = ['<?xml version="1.0" encoding="utf-8"?><D:multistatus xmlns:D="DAV:">']
    for node in rows:
        href = "/dav/" + quote(node["path"])
        if node["folder"] and node["path"]:
            href += "/"
        kind = "<D:collection/>" if node["folder"] else ""
        access = node["access"] if "access" in node.keys() else ""
        out.append(
            f'<D:response><D:href>{href}</D:href><D:propstat><D:prop>'
            f'<D:resourcetype>{kind}</D:resourcetype>'
            f'<D:getcontentlength>{node["size"]}</D:getcontentlength>'
            f'<N:access xmlns:N="urn:nodalia">{access}</N:access>'
            f'<D:getetag>{node["tag"]}</D:getetag>'
            f'<D:getlastmodified>{formatdate(node["changed"], usegmt=True)}</D:getlastmodified>'
            f'<D:quota-used-bytes>{used}</D:quota-used-bytes>'
            f'<D:quota-available-bytes>{max(0,quota-used)}</D:quota-available-bytes>'
            '</D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>'
        )
    return ("".join(out) + "</D:multistatus>").encode()


class Server(ThreadingHTTPServer):
    def __init__(self, addr, file, registration=False, origin=None):
        self.file = file
        accounts.initialize(file)
        self.registration = registration
        self.logins = threading.BoundedSemaphore(2)
        self.slots = threading.BoundedSemaphore(16)
        self.uploads = threading.BoundedSemaphore(2)
        super().__init__(addr, Handler)
        self.origin = origin or f"http://127.0.0.1:{self.server_port}"
        self.billing = billing.Billing(self.origin)
        self.links = integrations.Links(self)

    def process_request(self, sock, addr):
        if not self.slots.acquire(False):
            self.shutdown_request(sock)
            return
        sock.settimeout(45)
        super().process_request(sock, addr)

    def process_request_thread(self, sock, addr):
        try:
            super().process_request_thread(sock, addr)
        finally:
            self.slots.release()


class Handler(BaseHTTPRequestHandler):
    server_version = "NodaliaCloud"
    sys_version = ""

    def log_message(self, *args):
        # Neither credentials nor private filenames belong in logs.
        pass

    def reply(self, status, headers=None, body=b"", length=None):
        self.send_response(status)
        self.send_header("Content-Length", str(len(body) if length is None else length))
        self.send_header("Cache-Control", "private, no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Connection", "close")
        if status == 401:
            self.send_header("WWW-Authenticate", 'Basic realm="Nodalia Cloud"')
        for k, v in (headers or {}).items():
            self.send_header(k, v)
        self.end_headers()
        if self.command != "HEAD" and body:
            self.wfile.write(body)

    def authorize(self, db, write=False):
        scheme, _, auth = self.headers.get("Authorization", "").partition(" ")
        if scheme == "Bearer" and self.command in ("PROPFIND", "GET", "PUT"):
            if self.command == "PUT" and self.headers.get("If-None-Match") != "*":
                # A browser edit always compares the strong validator from the loaded text.
                if not re.fullmatch(r'"[a-f0-9]{32}"', self.headers.get("If-Match", "")):
                    raise Failure(412)
            return accounts.workspace(self.server.file, self.headers["Authorization"])
        if scheme.lower() != "basic":
            raise Failure(401)
        try:
            user, _, token = base64.b64decode(auth, validate=True).partition(b":")
            return store.authenticate(db, user.decode(), token, write)
        except ValueError:
            raise Failure(401) from None

    def receive(self, body, limit):
        lengths = self.headers.get_all("Content-Length", [])
        transfer = self.headers.get_all("Transfer-Encoding", [])
        if len(lengths) > 1 or len(transfer) > 1 or (transfer and lengths):
            raise Failure(400)

        def copy(size):
            if size > limit - body.tell():
                raise Failure(507)
            while size:
                part = self.rfile.read(min(size, BLOCK))
                if not part:
                    raise Failure(400)
                body.write(part)
                size -= len(part)

        if transfer:
            if transfer[0].lower() != "chunked":
                raise Failure(400)
            while True:
                line = self.rfile.readline(64)
                if not re.fullmatch(rb"[0-9a-fA-F]{1,16}\r\n", line):
                    raise Failure(400)
                size = int(line, 16)
                copy(size)
                if self.rfile.read(2) != b"\r\n":
                    raise Failure(400)
                if size == 0:
                    break
        elif lengths and re.fullmatch("[0-9]{1,18}", lengths[0]):
            copy(int(lengths[0]))
        else:
            raise Failure(411)

    def download(self, db, row):
        if row["folder"]:
            raise Failure(405)
        size = row["size"]
        headers = {"Content-Type": "application/octet-stream", "ETag": row["tag"],
                   "Last-Modified": formatdate(row["changed"], usegmt=True),
                   "Accept-Ranges": "bytes", "Content-Disposition": "attachment"}
        if self.headers.get("If-None-Match") == row["tag"]:
            return self.reply(304, headers, length=size)
        store.condition(row, self.headers)
        start, end, status = 0, size, 200
        span = self.headers.get("Range")
        if span:
            m = re.fullmatch(r"bytes=(\d{0,18})-(\d{0,18})", span)
            if not m or not any(m.groups()):
                raise Failure(416)
            first, last = m.groups()
            start = int(first) if first else max(0, size - int(last))
            end = min(size, int(last) + 1) if first and last else size
            if end <= start:
                return self.reply(416, {"Content-Range": f"bytes */{size}"})
            status = 206
            headers["Content-Range"] = f"bytes {start}-{end-1}/{size}"
        self.reply(status, headers, length=end-start)
        if self.command == "GET":
            for pos, data in db.execute(
                "SELECT position,data FROM chunks WHERE node=? AND position BETWEEN ? AND ? ORDER BY position",
                (row["id"], start // BLOCK, (end - 1) // BLOCK),
            ):
                self.wfile.write(data[max(0, start-pos*BLOCK):end-pos*BLOCK])

    def dispatch(self):
        if self.path == "/healthz" and self.command in ("HEAD", "GET"):
            return self.reply(200, body=b"ok\n")
        if self.command == "POST":
            return accounts.api(self)
        if self.path.startswith("/cuenta/") and self.command in ("GET", "HEAD"):
            return accounts.page(self)
        path = dav_path(self.path)
        if self.command == "OPTIONS":
            return self.reply(200, {"Allow": METHODS, "DAV": "1"})
        write = self.command in ("PUT", "DELETE", "MOVE", "MKCOL")
        with store.transaction(self.server.file) as db:
            viewer = self.authorize(db, write)
            space, target = recovery.resolve(db, viewer, path, self.command, self.headers)
            row = store.get(db, space, target)
            if (self.command == "PUT" and self.headers.get("Authorization", "").startswith("Bearer ")
                    and self.headers.get("If-None-Match") != "*"
                    and not target.lower().endswith((".txt", ".md"))):
                raise Failure(403)
            if not write:
                if not row:
                    raise Failure(404)
                if self.command == "PROPFIND":
                    # No XML parser. Return the fixed property set the suite understands.
                    if self.headers.get("Content-Length") or self.headers.get("Transfer-Encoding"):
                        with tempfile.SpooledTemporaryFile(max_size=65536) as request:
                            self.receive(request, 65536)
                    body = listing(db, viewer, dict(row, path=path), self.headers.get("Depth", "1"))
                    return self.reply(207, {"Content-Type": "application/xml; charset=utf-8"}, body)
                return self.download(db, row)
            if self.command == "PUT":
                store.condition(row, self.headers)
                used, quota = store.usage(db, space)
                limit = max(0, quota - used + (row["size"] if row else 0))
                if self.headers.get("Authorization", "").startswith("Bearer "):
                    limit = min(limit, 64_000_000 if not row else 1_000_000)
        dest = None
        if self.command == "MOVE":
            url = urlsplit(self.headers.get("Destination", ""))
            if (url.netloc and url.netloc.lower() != self.headers.get("Host", "").lower()) or url.query or url.fragment:
                raise Failure(403)
            dest = dav_path(url.path)
        with contextlib.ExitStack() as stack:
            body = None
            if self.command == "PUT":
                if not self.server.uploads.acquire(timeout=2):
                    raise Failure(503)
                stack.callback(self.server.uploads.release)
                body = stack.enter_context(tempfile.TemporaryFile(dir=os.path.dirname(self.server.file) or "."))
                self.receive(body, limit)
            # Authenticate and check quota and ETags again under the writer lock.
            with store.transaction(self.server.file, True) as db:
                if self.authorize(db, True) != viewer:
                    raise Failure(403)
                if recovery.resolve(db, viewer, path, self.command, self.headers) != (space, target):
                    raise Failure(403)
                status, headers = store.change(db, space, target, self.command, self.headers, body, dest)
            self.reply(status, headers)

    def handle_dav(self):
        try:
            self.dispatch()
        except Failure as exc:
            self.reply(exc.status)
        except (ValueError, UnicodeError):
            self.reply(400)
        except (ConnectionError, TimeoutError):
            self.close_connection = True
        except (sqlite3.Error, OSError):
            self.reply(503)

    do_POST = do_GET = do_HEAD = do_PUT = do_MKCOL = do_MOVE = do_DELETE = do_OPTIONS = do_PROPFIND = handle_dav


def main():
    os.umask(0o077)
    parser = argparse.ArgumentParser()
    parser.add_argument("--db", default="data/cloud.sqlite")
    commands = parser.add_subparsers(dest="action", required=True)
    serve = commands.add_parser("serve")
    serve.add_argument("--registration", action="store_true")
    serve.add_argument("--origin")
    serve.add_argument("--bind", default="127.0.0.1")
    serve.add_argument("--port", type=int, default=8787)
    for name in ("create", "invite", "revoke", "quota"):
        cmd = commands.add_parser(name)
        cmd.add_argument("name")
        if name == "invite":
            cmd.add_argument("space")
            cmd.add_argument("--read-only", action="store_true")
        if name in ("quota", "create"):
            cmd.add_argument("--gb", type=int, default=2, required=name == "quota")
    args = parser.parse_args()
    store.initialize(args.db)
    if args.action == "serve":
        if args.origin:
            url = urlsplit(args.origin)
            if (not url.hostname or url.username is not None or url.path or url.query or url.fragment
                    or not (url.scheme == "https" or (url.scheme == "http" and url.hostname in ("localhost", "127.0.0.1", "::1")))):
                parser.error("Use an HTTPS origin without a path, or HTTP on loopback")
        with Server((args.bind, args.port), args.db, args.registration, args.origin) as server:
            server.serve_forever()
        return
    token = None
    with store.transaction(args.db, True) as db:
        if args.action == "create":
            token = store.issue(db, args.name, quota=args.gb * 10**9)
        elif args.action == "invite":
            token = store.issue(db, args.name, args.space, readonly=args.read_only)
        elif args.action == "revoke":
            if not db.execute("DELETE FROM members WHERE login=?", (args.name,)).rowcount:
                parser.error("Unknown login")
        elif not db.execute("UPDATE spaces SET quota=? WHERE name=?", (args.gb * 10**9, args.name)).rowcount:
            parser.error("Unknown space")
    if token:
        print(token)


if __name__ == "__main__":
    main()
