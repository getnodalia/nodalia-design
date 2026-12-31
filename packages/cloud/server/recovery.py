# SPDX-License-Identifier: MIT
"""Owner-only recovery and explicit, revocable grants for individual files."""
import secrets
import time

SCHEMA = """
CREATE TABLE IF NOT EXISTS snapshots (
    id TEXT PRIMARY KEY, space TEXT NOT NULL REFERENCES spaces(name), path TEXT NOT NULL,
    kind TEXT NOT NULL, created INTEGER NOT NULL, size INTEGER NOT NULL, entries INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS snapshots_by_space ON snapshots(space, path);
CREATE TABLE IF NOT EXISTS revisions (
    id INTEGER PRIMARY KEY, snapshot TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
    path TEXT NOT NULL, folder INTEGER NOT NULL, size INTEGER NOT NULL, UNIQUE(snapshot,path)
);
CREATE TABLE IF NOT EXISTS revision_chunks (
    revision INTEGER NOT NULL REFERENCES revisions(id) ON DELETE CASCADE,
    position INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY(revision,position)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS shares (
    id TEXT PRIMARY KEY, owner TEXT NOT NULL REFERENCES spaces(name), path TEXT NOT NULL,
    guest TEXT NOT NULL REFERENCES spaces(name), alias TEXT NOT NULL, role TEXT NOT NULL,
    accepted INTEGER NOT NULL DEFAULT 0, UNIQUE(owner,path,guest), UNIQUE(guest,alias)
);
"""

# At most one extra live quota per space. Metadata is bounded even for empty files.
def trim(db, space):
    quota = db.execute("SELECT quota FROM spaces WHERE name=?", (space,)).fetchone()[0]
    rows = db.execute("SELECT * FROM snapshots WHERE space=? ORDER BY rowid DESC", (space,)).fetchall()
    versions = {}
    cutoff = int(time.time()) - 30 * 86400
    total = entries = count = 0
    for row in rows:
        path = row["path"]
        if row["kind"] == "version":
            versions[path] = versions.get(path, 0) + 1
        if (row["created"] <= cutoff or count >= 1000 or entries + row["entries"] > 100000
                or total + row["size"] > quota
                or (row["kind"] == "version" and versions[path] > 20)):
            db.execute("DELETE FROM snapshots WHERE id=?", (row["id"],))
        else:
            total += row["size"]
            entries += row["entries"]
            count += 1


def capture(db, row, kind):
    import storage
    space, path = row["space"], row["path"]
    children = storage.subtree(db, space, path) if row["folder"] else [row]
    key = secrets.token_hex(16)
    db.execute("INSERT INTO snapshots VALUES(?,?,?,?,?,?,?)",
               (key, space, path, kind, int(time.time()), sum(c["size"] for c in children), len(children)))
    for child in children:
        rid = db.execute("INSERT INTO revisions(snapshot,path,folder,size) VALUES(?,?,?,?)",
                         (key, child["path"], child["folder"], child["size"])).lastrowid
        db.execute("INSERT INTO revision_chunks SELECT ?,position,data FROM chunks WHERE node=?",
                   (rid, child["id"]))
    return children


def revoke_tree(db, space, path):
    db.execute("DELETE FROM shares WHERE owner=? AND (path=? OR substr(path,1,length(?)+1)=?||'/')",
               (space, path, path, path))


def resolve(db, space, path, method, headers):
    """Resolve the recipient's alias again under the writer lock, never trusting a cached grant."""
    import storage
    grant = db.execute("SELECT * FROM shares WHERE guest=? AND alias=? AND accepted=1",
                       (space, path)).fetchone()
    if not grant:
        return space, path
    if method not in ("GET", "HEAD", "PROPFIND"):
        if method != "PUT" or grant["role"] != "edit":
            raise storage.Failure(403)
        if headers.get("If-Match") in (None, "*"):
            raise storage.Failure(412)
    return grant["owner"], grant["path"]


def incoming(db, space):
    return db.execute("""SELECT n.id,s.alias AS path,s.role AS access,n.folder,n.tag,n.changed,n.size
        FROM shares s JOIN nodes n ON s.owner=n.space AND s.path=n.path
        WHERE s.guest=? AND s.accepted=1 ORDER BY s.alias""", (space,))


def share(db, space, action, data):
    from storage import Failure, get
    if action == "list":
        # A recipient sees the alias, never the owner's directory names.
        return {"shares": [dict(row) for row in db.execute("""
            SELECT id,owner,guest,alias,role,accepted,CASE WHEN owner=? THEN path ELSE alias END AS path
            FROM shares WHERE owner=? OR guest=? ORDER BY rowid DESC""", (space, space, space))]}
    if action == "invite":
        path, guest, role = (data.get(key, "") for key in ("path", "guest", "role"))
        row = get(db, space, path)
        if not row or row["folder"] or role not in ("read", "edit") or guest == space:
            raise Failure(400)
        if row["tag"] != data.get("tag"):
            raise Failure(412)
        if not db.execute("SELECT 1 FROM profiles WHERE name=?", (guest,)).fetchone():
            raise Failure(404)
        for user in (space, guest):
            if db.execute("SELECT count(*) FROM shares WHERE owner=? OR guest=?", (user, user)).fetchone()[0] >= 200:
                raise Failure(429)
        if db.execute("SELECT 1 FROM shares WHERE owner=? AND path=? AND guest=?", (space, path, guest)).fetchone():
            raise Failure(409)
        key = secrets.token_hex(16)
        alias = f'{space}-{key[:10]}-{path.rsplit("/", 1)[-1]}'
        if len(alias.encode()) > 255:
            raise Failure(414)
        db.execute("INSERT INTO shares VALUES(?,?,?,?,?,?,0)", (key, space, path, guest, alias, role))
        return {"id": key}
    key = data.get("id")
    row = db.execute("SELECT * FROM shares WHERE id=? AND (owner=? OR guest=?)", (key, space, space)).fetchone()
    if not row:
        raise Failure(404)
    if action == "accept" and row["guest"] == space:
        if get(db, space, row["alias"]):
            raise Failure(409)
        db.execute("UPDATE shares SET accepted=1 WHERE id=?", (key,))
    elif action == "remove":
        db.execute("DELETE FROM shares WHERE id=?", (key,))
    else:
        raise Failure(403)
    return {}


def archive(db, space, action, data):
    import storage
    from storage import Failure
    trim(db, space)
    if action == "list":
        return {"items": [dict(r) for r in db.execute("""
            SELECT s.id,s.kind,s.path,s.created,s.size,n.tag FROM snapshots s
            LEFT JOIN nodes n ON n.path=s.path AND n.space=s.space
            WHERE s.space=? ORDER BY s.rowid DESC""", (space,))]}
    if action == "trash":
        path = data.get("path", "")
        row = storage.get(db, space, path)
        if not row or not path:
            raise Failure(404)
        if row["tag"] != data.get("tag"):
            raise Failure(412)
        storage.change(db, space, path, "DELETE", {"If-Match": row["tag"]})
        return {}
    key = data.get("id")
    item = db.execute("SELECT * FROM snapshots WHERE space=? AND id=?", (space, key)).fetchone()
    if not item:
        raise Failure(404)
    if action == "restore":
        path = item["path"]
        current = storage.get(db, space, path)
        if current:
            if current["folder"] or item["kind"] != "version":
                raise Failure(409)
            if data.get("tag") != current["tag"]:
                raise Failure(412)
        elif data.get("tag"):
            raise Failure(412)
        used, quota = storage.usage(db, space)
        if used + item["size"] - (current["size"] if current else 0) > quota:
            raise Failure(507)
        # Replacing a version is reversible. Don't trim until all chunks have been restored.
        if current:
            capture(db, current, "version")
            db.execute("DELETE FROM nodes WHERE id=?", (current["id"],))
        storage.parent_exists(db, space, path)
        if db.execute("SELECT count(*) FROM nodes WHERE space=?", (space,)).fetchone()[0] + item["entries"] > 100000:
            raise Failure(507)
        for child in db.execute("SELECT * FROM revisions WHERE snapshot=? ORDER BY path", (key,)):
            resolve(db, space, child["path"], "MKCOL", {})
            node, _ = storage.insert(db, space, child["path"], child["folder"], child["size"])
            db.execute("INSERT INTO chunks SELECT ?,position,data FROM revision_chunks WHERE revision=?",
                       (node, child["id"]))
    elif action != "purge":
        raise Failure(404)
    db.execute("DELETE FROM snapshots WHERE id=?", (key,))
    trim(db, space)
    return {}
