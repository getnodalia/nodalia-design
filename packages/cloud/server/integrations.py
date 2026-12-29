# SPDX-License-Identifier: MIT
"""Explicit transfers between the user's own space and a provider. No credentials in the UI."""
import base64
import hashlib
import io
import json
import os
import secrets
import threading
import time
from urllib.parse import urlencode

import providers
import recovery
import storage
from storage import Failure, transaction

SCHEMA = """
CREATE TABLE IF NOT EXISTS cloud_grants(
    owner TEXT REFERENCES profiles(name) ON DELETE CASCADE,
    provider TEXT NOT NULL, binding TEXT NOT NULL, secret BLOB NOT NULL,
    PRIMARY KEY(owner, provider)
);
CREATE TABLE IF NOT EXISTS cloud_flows(
    state BLOB PRIMARY KEY, session BLOB REFERENCES sessions(digest) ON DELETE CASCADE,
    provider TEXT NOT NULL, verifier TEXT NOT NULL, expires INTEGER NOT NULL,
    UNIQUE(session, provider)
);
"""


def _digest(text):
    return hashlib.sha256(text.encode()).digest()


def _filename(name):
    if (not name or name in (".", "..") or len(name.encode()) > 255 or
            any(c in "/\\" or not c.isprintable() for c in name)):
        raise Failure(400)
    return name


def _session(db, sid, name):
    if not db.execute("SELECT 1 FROM sessions WHERE digest=? AND name=? AND expiry>?",
                      (sid, name, time.time())).fetchone():
        raise Failure(401)


class Links:
    def __init__(self, server):
        self.server = server
        self.cipher = None
        self.clients = {}
        # Fixed-size locks serialize refresh-token rotation and disconnect per account/provider.
        self.locks = [threading.Lock() for _ in range(64)]
        key = os.getenv("CLOUD_INTEGRATIONS_KEY")
        if not key:
            return
        try:
            from cryptography.hazmat.primitives.ciphers.aead import AESGCM
            from cryptography.exceptions import InvalidTag
        except ImportError as exc:
            raise RuntimeError("Install requirements-oauth.txt or rebuild with CLOUD_OAUTH=1") from exc
        self.bad_tag = InvalidTag
        raw = base64.b64decode(key, validate=True)
        if len(raw) != 32:
            raise ValueError("CLOUD_INTEGRATIONS_KEY must encode 32 random bytes")
        self.cipher = AESGCM(raw)
        for provider in providers.PROVIDERS:
            prefix = "CLOUD_" + provider.upper()
            client = os.getenv(prefix + "_CLIENT_ID")
            secret = os.getenv(prefix + "_CLIENT_SECRET")
            if client and secret:
                self.clients[provider] = {"client_id": client, "client_secret": secret}

    def status(self, db, name):
        connected = dict(db.execute("SELECT provider,binding FROM cloud_grants WHERE owner=?", (name,)))
        return {key: {"enabled": key in self.clients, "linked": key in connected, "binding": connected.get(key, "")}
                for key in providers.PROVIDERS}

    def seal(self, value, context):
        nonce = secrets.token_bytes(12)
        plain = json.dumps(value, separators=(",", ":")).encode()
        return nonce + self.cipher.encrypt(nonce, plain, context.encode())

    def open(self, blob, context):
        try:
            return json.loads(self.cipher.decrypt(blob[:12], blob[12:], context.encode()))
        except (ValueError, self.bad_tag):
            raise Failure(424) from None

    def begin(self, name, sid, provider, redirect):
        state = secrets.token_urlsafe(32)
        verifier = secrets.token_urlsafe(64)
        with transaction(self.server.file, True) as db:
            _session(db, sid, name)
            db.execute("DELETE FROM cloud_flows WHERE expires<=?", (time.time(),))
            db.execute("INSERT OR REPLACE INTO cloud_flows VALUES(?,?,?,?,?)",
                       (_digest(state), sid, provider, verifier, int(time.time())+600))
        endpoint, _, scope = providers.PROVIDERS[provider]
        query = {"client_id": self.clients[provider]["client_id"], "response_type": "code",
                 "redirect_uri": redirect, "state": state, "scope": scope, "code_challenge_method": "S256",
                 "code_challenge": base64.urlsafe_b64encode(_digest(verifier)).decode().rstrip("=")}
        if provider == "google":
            query.update(access_type="offline", prompt="consent")
        elif provider == "dropbox":
            query.update(token_access_type="offline")
        return {"url": endpoint + "?" + urlencode(query)}

    def credentials(self, provider, params, previous=None):
        reply = providers.exchange(provider, {**self.clients[provider], **params})
        refresh = reply.get("refresh_token") or previous
        if not isinstance(refresh, str) or not refresh:
            raise Failure(424)
        return {"access": reply["access_token"], "refresh": refresh,
                "expires": time.time() + int(reply.get("expires_in", 3600))}

    def finish(self, name, sid, provider, redirect, data):
        with transaction(self.server.file, True) as db:
            _session(db, sid, name)
            state = _digest(data.get("state", ""))
            flow = db.execute("SELECT verifier FROM cloud_flows WHERE state=? AND session=? AND provider=? AND expires>?",
                              (state, sid, provider, time.time())).fetchone()
            if not flow:
                raise Failure(403)
            db.execute("DELETE FROM cloud_flows WHERE state=?", (state,))
        if not data.get("code"):
            return {"cancelled": True}
        creds = self.credentials(provider, {"grant_type": "authorization_code", "code": data["code"],
                                            "redirect_uri": redirect, "code_verifier": flow["verifier"]})
        binding = secrets.token_hex(16)
        sealed = self.seal(creds, f"grant:{name}:{provider}:{binding}")
        with transaction(self.server.file, True) as db:
            _session(db, sid, name)
            db.execute("DELETE FROM cloud_flows WHERE provider=? AND session IN "
                       "(SELECT digest FROM sessions WHERE name=?)", (provider, name))
            db.execute("INSERT OR REPLACE INTO cloud_grants VALUES(?,?,?,?)", (name, provider, binding, sealed))
        return {"connected": True}

    def access(self, name, sid, provider, expected):
        with transaction(self.server.file) as db:
            _session(db, sid, name)
            grant = db.execute("SELECT * FROM cloud_grants WHERE owner=? AND provider=?", (name, provider)).fetchone()
        if not grant:
            raise Failure(424)
        binding = grant["binding"]
        if binding != expected:
            raise Failure(412)
        context = f"grant:{name}:{provider}:{binding}"
        creds = self.open(grant["secret"], context)
        if creds["expires"] < time.time() + 90:
            creds = self.credentials(provider, {"grant_type": "refresh_token", "refresh_token": creds["refresh"]},
                                     creds["refresh"])
            with transaction(self.server.file, True) as db:
                _session(db, sid, name)
                changed = db.execute("UPDATE cloud_grants SET secret=? WHERE owner=? AND provider=? AND binding=?",
                                     (self.seal(creds, context), name, provider, binding))
                if not changed.rowcount:
                    raise Failure(424)
        return creds["access"], binding

    def call(self, name, sid, action, data):
        provider = data.get("provider")
        if provider not in providers.PROVIDERS:
            raise Failure(400)
        lock = self.locks[hash((name, provider)) % len(self.locks)]
        if not lock.acquire(timeout=2):
            raise Failure(429)
        try:
            if action == "disconnect":
                with transaction(self.server.file, True) as db:
                    _session(db, sid, name)
                    removed = db.execute("DELETE FROM cloud_grants WHERE owner=? AND provider=? AND binding=?",
                                         (name, provider, data.get("binding", "")))
                    if not removed.rowcount:
                        raise Failure(412)
                    db.execute("DELETE FROM cloud_flows WHERE provider=? AND session IN "
                               "(SELECT digest FROM sessions WHERE name=?)", (provider, name))
                return {}
            if provider not in self.clients:
                raise Failure(403)
            redirect = self.server.origin + "/cuenta/connect/" + provider
            if action == "begin":
                return self.begin(name, sid, provider, redirect)
            if action == "finish":
                return self.finish(name, sid, provider, redirect, data)
            if action not in ("list", "import", "export"):
                raise Failure(404)
            if not self.server.uploads.acquire(timeout=2):
                raise Failure(429)
            try:
                return self.transfer(name, sid, provider, action, data)
            finally:
                self.server.uploads.release()
        except (KeyError, TypeError, ValueError, OverflowError):
            raise Failure(502) from None
        finally:
            lock.release()

    def transfer(self, name, sid, provider, action, data):
        token, binding = self.access(name, sid, provider, data.get("binding"))
        context = f"{name}:{provider}:{binding}:{sid.hex()}"

        def ticket(kind, value):
            payload = [int(time.time()) + 900, value]
            return base64.urlsafe_b64encode(self.seal(payload, kind + context)).decode()

        def read(kind, encoded):
            try:
                expires, value = self.open(base64.b64decode(encoded, altchars=b"-_", validate=True), kind + context)
            except (Failure, ValueError):
                raise Failure(412) from None
            if expires <= time.time():
                raise Failure(412)
            return value

        if action == "list":
            cursor = read("page:", data["page"]) if data.get("page") else None
            rows, more = providers.files(provider, token, cursor)
            return {"items": [{"name": f["name"], "size": f["size"], "key": ticket("item:", f)} for f in rows],
                    "next": ticket("page:", more) if more else ""}
        if action == "import":
            item = read("item:", data.get("key", ""))
            if not 0 <= item["size"] <= providers.LIMIT:
                raise Failure(413)
            destination = _filename(data.get("name", item["name"]))
            body = io.BytesIO(providers.download(provider, token, item))
            body.seek(0, 2)
            with transaction(self.server.file, True) as db:
                _session(db, sid, name)
                headers = {"If-None-Match": "*"}
                # A shared document can also occupy a name in the root directory.
                recovery.resolve(db, name, destination, "PUT", headers)
                storage.change(db, name, destination, "PUT", headers, body)
            return {"name": destination}
        path = data.get("path", "")
        for part in path.split("/"):
            _filename(part)
        filename = _filename(data.get("name", path.split("/")[-1]))
        with transaction(self.server.file) as db:
            _session(db, sid, name)
            row = storage.get(db, name, path)
            if not row or row["folder"]:
                raise Failure(404)
            if row["tag"] != data.get("tag"):
                raise Failure(412)
            if row["size"] > providers.LIMIT:
                raise Failure(413)
            body = b"".join(chunk[0] for chunk in db.execute(
                "SELECT data FROM chunks WHERE node=? ORDER BY position", (row["id"],)))
        if len(body) != row["size"]:
            raise Failure(412)
        providers.upload(provider, token, filename, body)
        return {"name": filename}
