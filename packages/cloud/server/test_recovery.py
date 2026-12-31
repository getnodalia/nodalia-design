# SPDX-License-Identifier: MIT
import base64
import http.client
import threading
import unittest
from concurrent.futures import ThreadPoolExecutor
from unittest.mock import patch

import storage
import test_accounts


class Recovery(unittest.TestCase):
    post = test_accounts.Accounts.post

    def setUp(self):
        test_accounts.Accounts.setUp(self)
        self.owner, self.device = self.account("owner")
        self.session = self.owner

    def account(self, name):
        self.session = self.post("register", dict(self.credentials, name=name))["session"]
        d = self.post("device")
        token = base64.b64encode((d["user"] + ":" + d["token"]).encode()).decode()
        return self.session, "Basic " + token

    def dav(self, method, name, status, data=None, token=None, **headers):
        c = http.client.HTTPConnection(*self.app.server_address, timeout=6)
        try:
            c.request(method, "/dav/" + name, data, {"Authorization":token or self.device, **headers})
            result = c.getresponse()
            self.assertEqual(status, result.status, (method, name))
            return result.getheader("ETag"), result.read()
        finally:
            c.close()

    def test_restore_and_purge(self):
        path = "draft.docx"
        first, _ = self.dav("PUT", path, 201, b"one")
        second, _ = self.dav("PUT", path, 204, b"two")
        self.dav("PUT", path, 412, b"conflict", **{"If-Match":first})
        version, = self.post("archive/list")["items"]
        self.assertEqual(version["tag"], second)
        self.post("archive/restore", {"id":version["id"], "tag":first}, 412)
        guest, _ = self.account("other")
        self.assertEqual(self.post("archive/list")["items"], [])
        self.post("archive/purge", {"id":version["id"]}, 404)
        self.post("archive/restore", {"id":version["id"]}, 404)
        self.session = self.owner
        self.post("archive/restore", {"id":version["id"], "tag":second})
        tag, body = self.dav("GET", path, 200)
        self.assertEqual(body, b"one")
        self.assertNotIn(tag, (first, second))
        version, = self.post("archive/list")["items"]
        self.post("archive/purge", {"id":version["id"]})
        self.post("archive/trash", {"path":path, "tag":first}, 412)
        self.post("archive/trash", {"path":path, "tag":tag})
        trash, = self.post("archive/list")["items"]
        self.assertEqual(trash["kind"], "trash")
        self.dav("GET", path, 404)
        self.dav("PUT", path, 201, b"new")
        self.post("archive/restore", {"id":trash["id"]}, 409)
        self.assertEqual(self.dav("GET", path, 200)[1], b"new")

    def test_directory_restore_quota_collision_and_rollback(self):
        self.dav("MKCOL", "work", 201)
        self.dav("MKCOL", "work/a", 201)
        self.dav("PUT", "work/a/file", 201, b"nested")
        with storage.transaction(self.file, True) as db:
            db.execute("UPDATE spaces SET quota=7")
        self.dav("DELETE", "work", 204)
        trash, = self.post("archive/list")["items"]
        self.dav("PUT", "extra", 201, b"12")
        self.post("archive/restore", {"id":trash["id"]}, 507)
        self.dav("GET", "work/a/file", 404)
        self.dav("PUT", "extra", 204, b"")
        # Previous 2-byte version makes a 6-byte trash exceed the separate 7-byte cap.
        self.post("archive/restore", {"id":trash["id"]}, 404)
        self.dav("MKCOL", "again", 201)
        self.dav("PUT", "again/file", 201, b"abc")
        self.dav("DELETE", "again", 204)
        self.post("archive/restore", {"id":self.post("archive/list")["items"][0]["id"]})
        self.assertEqual(self.dav("GET", "again/file", 200)[1], b"abc")

    def test_share_scope_concurrency_and_revoke(self):
        self.dav("MKCOL", "private", 201)
        path = "private/notes.xlsx"
        tag, _ = self.dav("PUT", path, 201, b"one")
        guest, key = self.account("editor")
        _, outsider = self.account("outsider")
        for role in ("read", "edit"):
            self.session = self.owner
            grant = self.post("share/invite", {"path":path, "tag":tag, "guest":"editor", "role":role})
            self.post("share/accept", grant, 403)
            self.session = guest
            info, = self.post("share/list")["shares"]
            alias = info["alias"]
            self.assertNotIn("private", str(info))
            self.dav("GET", alias, 404, token=key)
            self.post("share/accept", grant)
            self.dav("GET", alias, 404, token=outsider)
            self.dav("GET", path, 404, token=key)
            self.assertIn(alias.encode(), self.dav("PROPFIND", "", 207, token=key)[1])
            self.assertNotIn(b"private", self.dav("PROPFIND", alias, 207, token=key)[1])
            self.assertEqual(self.dav("GET", alias, 200, token=key), (tag, b"one"))
            self.dav("DELETE", alias, 403, token=key)
            self.dav("PUT", "my-doc", 201 if role == "read" else 204, b"mine", key)
            self.dav("MOVE", "my-doc", 403, token=key, Destination="/dav/"+alias, Overwrite="T")
            if role == "read":
                self.dav("PUT", alias, 403, b"two", key, **{"If-Match":tag})
                self.post("share/remove", grant)
        self.dav("PUT", alias, 412, b"two", key)
        self.dav("PUT", alias, 412, b"two", key, **{"If-Match":"*"})
        edit, _ = self.dav("PUT", alias, 204, b"two", key, **{"If-Match":tag})
        self.dav("PUT", path, 412, b"stale", **{"If-Match":tag})
        self.assertEqual(self.post("profile")["used"], 4)
        self.session = self.owner
        self.assertEqual(self.post("profile")["used"], 3)
        self.assertEqual(self.dav("GET", path, 200), (edit, b"two"))
        import server
        ready, resume = threading.Event(), threading.Event()
        receive = server.Handler.receive
        def pause(handler, *args):
            receive(handler, *args)
            ready.set()
            resume.wait(4)
        with patch.object(server.Handler, "receive", pause), ThreadPoolExecutor(1) as pool:
            result = pool.submit(self.dav, "PUT", alias, 403, b"late", key, **{"If-Match":edit})
            self.assertTrue(ready.wait(3))
            self.post("share/remove", grant)
            resume.set()
            result.result()
        self.dav("GET", alias, 404, token=key)
        self.assertEqual(self.dav("GET", path, 200)[1], b"two")
        self.post("share/invite", {"path":path, "tag":edit, "guest":"editor", "role":"read"})
        self.dav("DELETE", "private", 204)
        self.assertFalse(self.post("share/list")["shares"])

    def test_retention_and_move(self):
        self.dav("PUT", "target", 201, b"0")
        for n in range(24):
            self.dav("PUT", "target", 204, str(n).encode())
        self.dav("PUT", "source", 201, b"moved")
        self.dav("MOVE", "source", 204, Destination="/dav/target", Overwrite="T")
        snapshots = self.post("archive/list")["items"]
        self.assertEqual(len(snapshots), 20)
        newest = snapshots[0]
        self.post("archive/restore", {"id":newest["id"], "tag":newest["tag"]})
        self.assertEqual(self.dav("GET", "target", 200)[1], b"23")
        with storage.transaction(self.file, True) as db:
            db.execute("UPDATE snapshots SET created=0")
        self.assertFalse(self.post("archive/list")["items"])

    def test_browser_conditional_text_only(self):
        for path in ("example.txt", "notes.md", "binary.docx"):
            tag, _ = self.dav("PUT", path, 201, b"initial")
            token = "Bearer " + self.session
            self.dav("PUT", path, 412, b"new", token, **{"If-Match":"*"})
            if path.endswith(".docx"):
                self.dav("PUT", path, 403, b"new", token, **{"If-Match":tag})
                continue
            self.dav("PUT", path, 204, b"new", token, **{"If-Match":tag})
            self.dav("PUT", path, 412, b"stale", token, **{"If-Match":tag})
            self.assertEqual(self.dav("GET", path, 200)[1], b"new")
