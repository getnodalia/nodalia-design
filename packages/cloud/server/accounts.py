# SPDX-License-Identifier: MIT
"""Optional browser accounts. No requests to Nodalia, no dependency on external identity."""
import hashlib
import json
import re
import secrets
import time
from pathlib import Path
from urllib.parse import urlsplit

import integrations
import providers
import pairing
import recovery
import storage
from storage import Failure, transaction

SCHEMA = """
CREATE TABLE IF NOT EXISTS profiles (
    name TEXT PRIMARY KEY REFERENCES spaces(name), salt BLOB NOT NULL,
    verifier BLOB NOT NULL, personal TEXT NOT NULL DEFAULT '',
    customer TEXT UNIQUE, plan TEXT NOT NULL DEFAULT 'free'
);
CREATE TABLE IF NOT EXISTS sessions (
    digest BLOB PRIMARY KEY, name TEXT REFERENCES profiles(name), expiry INTEGER
);
CREATE TABLE IF NOT EXISTS devices (
    login TEXT PRIMARY KEY REFERENCES members(login) ON DELETE CASCADE,
    owner TEXT REFERENCES profiles(name)
);
"""
ROOT = Path(__file__).parent


def initialize(file):
    with transaction(file, True) as db:
        db.executescript(SCHEMA + pairing.SCHEMA + integrations.SCHEMA)


def digest(value):
    return hashlib.sha256(value.encode()).digest()


def verify_password(password, salt):
    return hashlib.scrypt(password.encode(), salt=salt, n=2**15, r=8, p=3, maxmem=64*1024**2)


def login(file, data, create):
    name = data.get("name", "")
    password = data.get("password", "")
    if not re.fullmatch("[a-z][a-z0-9_-]{2,39}", name) or not 12 <= len(password) <= 256:
        raise Failure(400)
    with transaction(file) as db:
        profile = db.execute("SELECT * FROM profiles WHERE name=?", (name,)).fetchone()
    salt = profile["salt"] if profile else secrets.token_bytes(16)
    verifier = verify_password(password, salt)
    key = secrets.token_urlsafe(32)
    with transaction(file, True) as db:
        if create:
            if db.execute("SELECT 1 FROM spaces WHERE name=?", (name,)).fetchone():
                raise Failure(409)
            db.execute("INSERT INTO spaces VALUES(?,2000000000)", (name,))
            storage.insert(db, name, "", True)
            db.execute("INSERT INTO profiles(name,salt,verifier) VALUES(?,?,?)", (name, salt, verifier))
        elif not profile or not secrets.compare_digest(profile["verifier"], verifier):
            raise Failure(401)
        db.execute("DELETE FROM sessions WHERE expiry<=?", (time.time(),))
        db.execute("INSERT INTO sessions VALUES(?,?,?)", (digest(key), name, int(time.time())+3600))
    return {"session": key}


def validate_url(address):
    if not address:
        return
    parsed = urlsplit(address)
    if (parsed.scheme != "https" or not parsed.hostname or parsed.username is not None
            or parsed.query or parsed.fragment or "\\" in address or len(address) > 1024
            or any(c.isspace() or not c.isprintable() for c in address)):
        raise Failure(400)
    _ = parsed.port


def call(server, route, data, auth):
    if route == "settings":
        return {"registration": server.registration}
    if route in ("register", "login"):
        if route == "register" and not server.registration:
            raise Failure(403)
        if not server.logins.acquire(False):
            raise Failure(429)
        try:
            return login(server.file, data, route == "register")
        finally:
            server.logins.release()
    if route in ("link/begin", "link/check", "link/finish", "link/cancel"):
        return pairing.device(server.file, route[5:], data)
    if not auth.startswith("Bearer "):
        raise Failure(401)
    sid = digest(auth.removeprefix("Bearer "))
    with transaction(server.file, True) as db:
        session = db.execute("SELECT name FROM sessions WHERE digest=? AND expiry>?", (sid, time.time())).fetchone()
        if not session:
            raise Failure(401)
        name = session["name"]
        if route.startswith("archive/"):
            return recovery.archive(db, name, route[8:], data)
        if route.startswith("share/"):
            return recovery.share(db, name, route[6:], data)
        if route == "logout":
            db.execute("DELETE FROM sessions WHERE digest=?", (sid,))
            return {}
        if route == "personal":
            url = data.get("url", "").strip()
            validate_url(url)
            # Metadata only. Never fetch the URL or accept the private server's credentials.
            db.execute("UPDATE profiles SET personal=? WHERE name=?", (url, name))
            return {}
        if route in ("link/preview", "link/approve", "link/deny"):
            return pairing.browser(db, name, route[5:], data)
        if route == "device":
            return pairing.create_device(db, name)
        if route == "revoke":
            db.execute("DELETE FROM members WHERE login IN (SELECT login FROM devices WHERE owner=? AND login=?)",
                       (name, data.get("user")))
            return {}
        if route == "profile":
            profile = db.execute("SELECT personal,plan,customer FROM profiles WHERE name=?", (name,)).fetchone()
            used, quota = storage.usage(db, name)
            devices = [r[0] for r in db.execute("SELECT login FROM devices WHERE owner=?", (name,))]
            labels = {row["login"]: pairing.APPS.get(row["app"], "WebDAV") for row in db.execute(
                "SELECT login,app FROM device_labels JOIN devices USING(login) WHERE owner=?", (name,))}
            return {"providers": server.links.status(db, name), "labels": labels, "name": name, "personal": profile["personal"], "plan": profile["plan"],
                    "used": used, "quota": quota, "devices": devices, "billing": server.billing.enabled(),
                    "customer": bool(profile["customer"])}
    # No provider request is made while the SQLite writer lock is held.
    if route.startswith("integrations/"):
        return server.links.call(name, sid, route[13:], data)
    if route in ("checkout", "portal", "refresh"):
        return server.billing.run(server.file, name, route, data)
    raise Failure(404)


def workspace(file, auth):
    if not auth.startswith("Bearer "):
        raise Failure(401)
    with transaction(file) as db:
        row = db.execute("SELECT name FROM sessions WHERE digest=? AND expiry>?",
                         (digest(auth[7:]), time.time())).fetchone()
        if not row:
            raise Failure(401)
        return row[0]


def page(h):
    paths = {"/cuenta/": ("account.html", "text/html; charset=utf-8"),
             "/cuenta/app.js": ("app.js", "text/javascript; charset=utf-8"),
             "/cuenta/style.css": ("style.css", "text/css; charset=utf-8")}
    paths["/cuenta/integrations.js"] = ("integrations.js", "text/javascript; charset=utf-8")
    route = h.path
    if route.partition("?")[0] in {"/cuenta/connect/" + k for k in providers.PROVIDERS}:
        route = "/cuenta/"
    if route not in paths:
        raise Failure(404)
    file, mime = paths[route]
    return h.reply(200, {"Content-Type": mime, "Referrer-Policy": "no-referrer",
                         "Content-Security-Policy": "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"},
                   (ROOT / file).read_bytes())


def api(h):
    if not h.path.startswith("/cuenta/api/") or h.headers.get("Content-Type") != "application/json":
        raise Failure(400)
    if h.headers.get("Origin") != h.server.origin or h.headers.get("Transfer-Encoding"):
        raise Failure(403)
    length = int(h.headers.get("Content-Length", "0"))
    maximum = 16384 if h.path.startswith("/cuenta/api/integrations/") else 4096
    if not 0 < length <= maximum:
        raise Failure(413)
    data = json.loads(h.rfile.read(length))
    if not isinstance(data, dict) or not all(isinstance(v, str) for v in data.values()):
        raise Failure(400)
    result = call(h.server, h.path[12:], data, h.headers.get("Authorization", ""))
    h.reply(200, {"Content-Type": "application/json"}, json.dumps(result).encode())
