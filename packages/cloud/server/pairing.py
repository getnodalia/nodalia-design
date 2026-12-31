# SPDX-License-Identifier: MIT
"""Browser-authorized device linking. Short-lived codes, no persistent secrets in URLs."""
import hashlib
import secrets
import time

from storage import Failure, issue, transaction

LIFETIME = 300
ALPHABET = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ"
APPS = {"launcher": "Nodalia Launcher", "folder": "Nodalia Cloud",
        "letra": "Letra", "celdas": "Celdas", "lamina": "Lámina", "nodalix": "Nodalix",
        "trama": "Trama", "anima": "Ánima", "papel": "Papel", "circuito": "Circuito",
        "forja": "Forja", "pulso": "Pulso", "toma": "Toma"}
SCHEMA = """
CREATE TABLE IF NOT EXISTS pairing (
    secret BLOB PRIMARY KEY, code BLOB UNIQUE NOT NULL, app TEXT NOT NULL,
    expiry INTEGER NOT NULL, owner TEXT REFERENCES profiles(name),
    status TEXT NOT NULL DEFAULT 'pending'
);
CREATE TABLE IF NOT EXISTS pair_attempts (
    owner TEXT PRIMARY KEY REFERENCES profiles(name), until_at INTEGER, attempts INTEGER
);
CREATE TABLE IF NOT EXISTS device_labels (
    login TEXT PRIMARY KEY REFERENCES devices(login) ON DELETE CASCADE,
    app TEXT NOT NULL, created INTEGER NOT NULL
);
"""


def digest(value):
    return hashlib.sha256(value.encode()).digest()


def create_device(db, name, app="manual"):
    if db.execute("SELECT count(*) FROM devices WHERE owner=?", (name,)).fetchone()[0] >= 32:
        raise Failure(409)
    user = "d_" + secrets.token_hex(10)
    token = issue(db, user, name)
    db.execute("INSERT INTO devices VALUES(?,?)", (user, name))
    db.execute("INSERT INTO device_labels VALUES(?,?,?)", (user, app, int(time.time())))
    return {"user": user, "token": token}


def device(file, action, data):
    now = int(time.time())
    with transaction(file, True) as db:
        db.execute("DELETE FROM pairing WHERE expiry<=?", (now,))
        if action == "begin":
            app = data.get("app", "")
            if app not in APPS:
                raise Failure(400)
            if db.execute("SELECT count(*) FROM pairing").fetchone()[0] >= 256:
                raise Failure(429)
            secret = secrets.token_urlsafe(32)
            code = "".join(secrets.choice(ALPHABET) for _ in range(10))
            db.execute("INSERT INTO pairing(secret,code,app,expiry) VALUES(?,?,?,?)",
                       (digest(secret), digest(code), app, now + LIFETIME))
            return {"device_code": secret, "user_code": code[:5] + "-" + code[5:], "expires_in": LIFETIME}
        private = digest(data.get("device_code", ""))
        row = db.execute("SELECT * FROM pairing WHERE secret=?", (private,)).fetchone()
        if not row:
            raise Failure(410)
        if action == "cancel":
            db.execute("DELETE FROM pairing WHERE secret=?", (private,))
            return {}
        if row["status"] != "approved":
            return {"state": row["status"]}
        if action == "check":
            return {"state": "approved", "name": row["owner"]}
        if action != "finish" or data.get("name") != row["owner"]:
            raise Failure(403)
        # One writer can consume the grant. A failed issue rolls back the deletion.
        db.execute("DELETE FROM pairing WHERE secret=?", (private,))
        return {"state": "linked", **create_device(db, row["owner"], row["app"])}


def browser(db, name, action, data):
    now = int(time.time())
    code = data.get("code", "").upper().replace("-", "").strip()
    db.execute("DELETE FROM pair_attempts WHERE until_at<=?", (now,))
    db.execute("INSERT INTO pair_attempts VALUES(?,?,1) ON CONFLICT(owner) DO UPDATE SET attempts=attempts+1",
               (name, now + 60))
    if db.execute("SELECT attempts FROM pair_attempts WHERE owner=?", (name,)).fetchone()[0] > 16:
        raise Failure(429)
    row = db.execute("SELECT * FROM pairing WHERE code=? AND expiry>? AND status='pending'",
                     (digest(code), now)).fetchone()
    if not row:
        # Return a normal result so failed attempts count towards the rate limit.
        return {"state": "unavailable"}
    if action == "preview":
        return {"state": "pending", "app": APPS[row["app"]]}
    decision = "approved" if action == "approve" else "denied"
    db.execute("UPDATE pairing SET status=?, owner=? WHERE secret=?", (decision, name, row["secret"]))
    return {"state": decision}
