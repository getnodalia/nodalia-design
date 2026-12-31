# SPDX-License-Identifier: MIT
import base64
import concurrent.futures
import http.client
import shutil
import subprocess
import tempfile
import threading
import unittest
from pathlib import Path
from urllib.parse import quote
from xml.etree import ElementTree as ET

import server
import storage


class Cloud(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.db = self.root / "cloud.sqlite"
        storage.initialize(self.db)
        with storage.transaction(self.db, True) as db:
            self.keys = {"ana": storage.issue(db, "ana"), "bob": storage.issue(db, "bob"),
                         "reader": storage.issue(db, "reader", "ana", readonly=True),
                         "writer": storage.issue(db, "writer", "ana")}
        self.httpd = server.Server(("127.0.0.1", 0), self.db)
        self.port = self.httpd.server_port
        self.url = f"http://127.0.0.1:{self.port}/dav"
        self.addCleanup(self.httpd.server_close)
        self.addCleanup(self.httpd.shutdown)
        threading.Thread(target=self.httpd.serve_forever, args=(.03,), daemon=True).start()

    def ask(self, method, name="", body=None, user="ana", **headers):
        if user:
            pair = f"{user}:{self.keys.get(user, 'wrong')}".encode()
            headers["Authorization"] = "Basic " + base64.b64encode(pair).decode()
        c = http.client.HTTPConnection("127.0.0.1", self.port, timeout=5)
        try:
            c.request(method, "/dav/" + name, body, headers)
            r = c.getresponse()
            return r.status, r.headers, r.read()
        finally:
            c.close()

    def test_isolation_sharing_and_revocation(self):
        self.assertEqual(self.ask("PROPFIND", user=None)[0], 401)
        self.assertEqual(self.ask("GET", "x", user="unknown")[0], 401)
        self.assertEqual(self.ask("PUT", "x", b"text")[0], 201)
        self.assertEqual(self.ask("GET", "x", user="bob")[0], 404)
        self.assertEqual(self.ask("GET", "x", user="reader")[2], b"text")
        for method in ("MKCOL", "MOVE", "DELETE", "PUT"):
            self.assertEqual(self.ask(method, "x", user="reader")[0], 403)
        self.assertEqual(self.ask("PUT", "x", b"new", user="writer")[0], 204)
        with storage.transaction(self.db, True) as db:
            db.execute("DELETE FROM members WHERE login='writer'")
        self.assertEqual(self.ask("GET", "x", user="writer")[0], 401)
        self.assertEqual(self.ask("GET", "x")[2], b"new")

    def test_parallel_edits(self):
        _, headers, _ = self.ask("PUT", "book.docx", b"old")
        def update(body):
            return self.ask("PUT", "book.docx", body, **{"If-Match": headers["ETag"]})[0]
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            self.assertEqual(sorted(pool.map(update, [b"a", b"b"])), [204, 412])
        self.assertEqual(self.ask("PUT", "book.docx", b"x", **{"If-None-Match": "*"})[0], 412)
        self.assertIn(self.ask("GET", "book.docx")[2], (b"a", b"b"))

    def test_quota_and_atomicity(self):
        with storage.transaction(self.db, True) as db:
            self.assertEqual(storage.usage(db, "ana"), (0, 2_000_000_000))
            db.execute("UPDATE spaces SET quota=5")
        self.assertEqual(self.ask("PUT", "a", b"12345")[0], 201)
        self.assertEqual(self.ask("PUT", "a", b"123456")[0], 507)
        self.assertEqual(self.ask("GET", "a")[2], b"12345")
        self.assertEqual(self.ask("PUT", "b", b"1")[0], 507)
        self.assertEqual(self.ask("PUT", "a", b"")[0], 204)
        self.assertEqual(self.ask("PUT", "b", iter([b"a", b"b"]))[0], 201)
        storage.initialize(self.db)
        self.assertEqual(self.ask("GET", "b")[2], b"ab")

    def test_folders_and_names(self):
        for item in ("..", "%2e%2e/x", "a%2fb", "a%5Cb", "a%00b", "a//b", "%FF"):
            self.assertEqual(self.ask("PUT", item, b"x")[0], 400)
        self.assertEqual(self.ask("DELETE")[0], 403)
        self.assertEqual(self.ask("PUT", "dir/x", b"")[0], 409)
        self.assertEqual(self.ask("MKCOL", "dir/")[0], 201)
        name = quote("á & #%.xlsx")
        self.assertEqual(self.ask("PUT", "dir/" + name, b"abc")[0], 201)
        code, _, xml = self.ask("PROPFIND", "dir/", b"<propfind/>", Depth="1")
        self.assertEqual(code, 207)
        self.assertEqual([x.text for x in ET.fromstring(xml).iter("{DAV:}href")],
                         ["/dav/dir/", "/dav/dir/" + name])
        self.assertEqual(self.ask("MOVE", "dir", Destination=self.url+"/dir/sub")[0], 409)
        self.assertEqual(self.ask("MOVE", "dir", Destination=self.url+"/new")[0], 201)
        self.assertEqual(self.ask("GET", "new/" + name)[2], b"abc")
        self.assertEqual(self.ask("DELETE", "new")[0], 204)
        self.assertEqual(self.ask("GET", "new/" + name)[0], 404)

    def test_large_ranges(self):
        block = storage.BLOCK
        data = b"a"*block + b"bc"
        self.assertEqual(self.ask("PUT", "m", data)[0], 201)
        self.assertEqual(self.ask("GET", "m", Range=f"bytes={block-1}-{block}")[2], b"ab")
        self.assertEqual(self.ask("GET", "m", Range="bytes=-2")[2], b"bc")
        self.assertEqual(self.ask("HEAD", "m")[1]["Content-Length"], str(len(data)))
        self.assertEqual(self.ask("GET", "m", Range=f"bytes={block+2}-")[0], 416)

    @unittest.skipUnless(shutil.which("rclone"), "optional Nodalix transport")
    def test_nodalix(self):
        def run(*cmd, data=None):
            p = subprocess.run(["rclone", "--config", str(self.root / "rclone.conf"),
                                "--retries", "1", "--low-level-retries", "1", *cmd],
                               input=data, capture_output=True, timeout=15)
            self.assertEqual(p.returncode, 0, p.stderr.decode())
            return p.stdout
        secret = run("obscure", "-", data=self.keys["ana"].encode()).decode().strip()
        run("config", "create", "localcloud", "webdav", "url", self.url+"/", "vendor", "other",
            "user", "ana", "pass", secret, "--non-interactive", "--no-obscure")
        run("mkdir", "localcloud:planos")
        run("rcat", "localcloud:planos/ala.torno", data=b"Nodalia")
        self.assertIn(b"ala.torno", run("lsf", "localcloud:planos"))
        run("moveto", "localcloud:planos/ala.torno", "localcloud:planos/otra.torno")
        self.assertEqual(run("cat", "localcloud:planos/otra.torno"), b"Nodalia")
        run("deletefile", "localcloud:planos/otra.torno")

    def test_quota_parallel_distinct_files(self):
        with storage.transaction(self.db, True) as db:
            db.execute("UPDATE spaces SET quota=1024000 WHERE name='ana'")

        def upload(i):
            data = bytes([i]) * 128000
            return self.ask("PUT", f"job{i}", data, **{"If-None-Match":"*"})[0]

        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            result = list(pool.map(upload, range(40)))
        self.assertEqual(result.count(201), 8)
        self.assertEqual(result.count(507), 32)
        with storage.transaction(self.db) as db:
            self.assertEqual(storage.usage(db, "ana"), (1024000, 1024000))
            self.assertEqual(db.execute("PRAGMA integrity_check").fetchone()[0], "ok")
