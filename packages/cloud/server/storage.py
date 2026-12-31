# SPDX-License-Identifier: MIT
"""Nodalia Cloud. Paths are database keys, never host filenames."""
import recovery
import contextlib
import hashlib
import re
import secrets
import sqlite3
import time
from pathlib import Path

BLOCK = 1024 * 1024
SCHEMA = """
CREATE TABLE IF NOT EXISTS spaces (
    name TEXT PRIMARY KEY, quota INTEGER NOT NULL CHECK(quota >= 0)
);
CREATE TABLE IF NOT EXISTS members (
    login TEXT PRIMARY KEY, token BLOB NOT NULL,
    space TEXT NOT NULL REFERENCES spaces(name), readonly INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS nodes (
    id INTEGER PRIMARY KEY, space TEXT NOT NULL REFERENCES spaces(name),
    path TEXT NOT NULL, parent TEXT NOT NULL, folder INTEGER NOT NULL,
    size INTEGER NOT NULL, tag TEXT NOT NULL, changed INTEGER NOT NULL,
    UNIQUE(space,path)
);
CREATE INDEX IF NOT EXISTS children ON nodes(space,parent);
CREATE TABLE IF NOT EXISTS chunks (
    node INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    position INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY(node,position)
) WITHOUT ROWID;
"""


class Failure(Exception):
    def __init__(self, status):
        self.status = status


@contextlib.contextmanager
def transaction(file, write=False):
    with contextlib.closing(sqlite3.connect(file, timeout=20)) as db:
        db.row_factory = sqlite3.Row
        db.execute("PRAGMA foreign_keys=ON")
        with db:
            db.execute("BEGIN IMMEDIATE" if write else "BEGIN")
            yield db


def initialize(file):
    Path(file).parent.mkdir(parents=True, exist_ok=True)
    with contextlib.closing(sqlite3.connect(file)) as db:
        db.execute("PRAGMA journal_mode=WAL")
        db.executescript(SCHEMA + recovery.SCHEMA)


def issue(db, login, space=None, quota=2_000_000_000, readonly=False):
    if not re.fullmatch(r"[a-z0-9][a-z0-9_-]{0,62}", login):
        raise ValueError("Invalid login")
    if space is None:
        space = login
        db.execute("INSERT INTO spaces VALUES(?,?)", (space, quota))
        insert(db, space, "", True)
    token = secrets.token_urlsafe(32)
    digest = hashlib.sha256(token.encode()).digest()
    db.execute("INSERT INTO members VALUES(?,?,?,?)", (login, digest, space, readonly))
    return token


def authenticate(db, login, token, write):
    row = db.execute("SELECT * FROM members WHERE login=?", (login,)).fetchone()
    if not row or not secrets.compare_digest(row["token"], hashlib.sha256(token).digest()):
        raise Failure(401)
    if write and row["readonly"]:
        raise Failure(403)
    return row["space"]


def get(db, space, path):
    return db.execute("SELECT * FROM nodes WHERE space=? AND path=?", (space, path)).fetchone()


def usage(db, space):
    quota = db.execute("SELECT quota FROM spaces WHERE name=?", (space,)).fetchone()[0]
    used = db.execute("SELECT sum(size) FROM nodes WHERE space=?", (space,)).fetchone()[0]
    return used, quota


def insert(db, space, path, folder, size=0):
    tag = '"' + secrets.token_hex(16) + '"'
    row = db.execute(
        "INSERT INTO nodes(space,path,parent,folder,size,tag,changed) VALUES(?,?,?,?,?,?,?)",
        (space, path, path.rpartition("/")[0], folder, size, tag, int(time.time())),
    )
    return row.lastrowid, tag


def parent_exists(db, space, path):
    parent = get(db, space, path.rpartition("/")[0])
    if not parent or not parent["folder"]:
        raise Failure(409)
    count = db.execute("SELECT count(*) FROM nodes WHERE space=? AND parent=?",
                       (space, parent["path"])).fetchone()[0]
    if count >= 5000 or db.execute("SELECT count(*) FROM nodes WHERE space=?", (space,)).fetchone()[0] >= 100000:
        raise Failure(507)


def condition(row, headers):
    match = headers.get("If-Match")
    absent = headers.get("If-None-Match")
    if match is not None and (not row or match not in ("*", row["tag"])):
        raise Failure(412)
    if row and absent in ("*", row["tag"]):
        raise Failure(412)


def subtree(db, space, path):
    # Literal comparisons, including names with percent signs and underscores.
    return db.execute(
        "SELECT * FROM nodes WHERE space=? AND (path=? OR substr(path,1,length(?)+1)=?||'/')",
        (space, path, path, path),
    ).fetchall()


def change(db, space, path, method, headers, body=None, dest=None):
    if not path:
        raise Failure(403)
    row = get(db, space, path)
    condition(row, headers)
    if method == "MKCOL":
        if row:
            raise Failure(405)
        parent_exists(db, space, path)
        insert(db, space, path, True)
        return 201, {}
    if method == "PUT":
        if row and row["folder"]:
            raise Failure(409)
        if not row:
            parent_exists(db, space, path)
        used, quota = usage(db, space)
        size = body.tell()
        if used + size - (row["size"] if row else 0) > quota:
            raise Failure(507)
        if row:
            recovery.capture(db, row, "version")
            recovery.trim(db, space)
            db.execute("DELETE FROM nodes WHERE id=?", (row["id"],))
        node, tag = insert(db, space, path, False, size)
        body.seek(0)
        for i, block in enumerate(iter(lambda: body.read(BLOCK), b"")):
            db.execute("INSERT INTO chunks VALUES(?,?,?)", (node, i, block))
        return (204 if row else 201), {"ETag": tag}
    if not row:
        raise Failure(404)
    if method == "DELETE":
        children = recovery.capture(db, row, "trash")
        recovery.revoke_tree(db, space, path)
        db.executemany("DELETE FROM nodes WHERE id=?", [(r["id"],) for r in children])
        recovery.trim(db, space)
        return 204, {}
    if method != "MOVE" or not dest or dest == path or dest.startswith(path + "/"):
        raise Failure(409)
    recovery.resolve(db, space, dest, "MOVE", {})
    target = get(db, space, dest)
    if target:
        if headers.get("Overwrite", "F") != "T":
            raise Failure(412)
        if target["folder"] or row["folder"]:
            raise Failure(409)
        recovery.capture(db, target, "version")
        recovery.trim(db, space)
        recovery.revoke_tree(db, space, dest)
        db.execute("DELETE FROM nodes WHERE id=?", (target["id"],))
    recovery.revoke_tree(db, space, path)
    parent_exists(db, space, dest)
    for child in subtree(db, space, path):
        new = dest + child["path"][len(path):]
        if len(new.encode()) > 1024:
            raise Failure(414)
        db.execute("UPDATE nodes SET path=?,parent=? WHERE id=?",
                   (new, new.rpartition("/")[0], child["id"]))
    return (204 if target else 201), {}
