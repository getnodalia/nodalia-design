# SPDX-License-Identifier: MIT
import http.client
import json
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

import server
import storage


class Accounts(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.file = Path(tmp.name) / "cloud.sqlite"
        storage.initialize(self.file)
        self.app = server.Server(("127.0.0.1", 0), self.file, True)
        self.addCleanup(self.app.server_close)
        self.addCleanup(self.app.shutdown)
        threading.Thread(target=self.app.serve_forever, args=(.03,), daemon=True).start()
        self.session = ""
        self.credentials = {"name":"demo", "password":"testing-only-123"}

    def post(self, action, data=None, code=200, origin=None):
        c = http.client.HTTPConnection(*self.app.server_address, timeout=5)
        try:
            c.request("POST", "/cuenta/api/" + action, json.dumps(data or {}),
                      {"Content-Type":"application/json","Authorization":"Bearer " + self.session,
                       "Origin":origin or self.app.origin})
            r = c.getresponse()
            self.assertEqual(r.status, code, action)
            return json.loads(r.read() or b"{}")
        finally:
            c.close()

    def register(self):
        self.session = self.post("register", self.credentials)["session"]

    def test_account(self):
        self.post("register", self.credentials, 403, "https://not-the-server.invalid")
        self.app.registration = False
        self.post("register", self.credentials, 403)
        self.app.registration = True
        self.register()
        self.assertEqual(self.post("profile")["quota"], 2_000_000_000)
        self.post("personal", {"url":"https://me:password@cloud.test"}, 400)
        self.post("personal", {"url":"https://private.test/dav/"})
        self.assertEqual(self.post("profile")["personal"], "https://private.test/dav/")
        d = self.post("device")
        with storage.transaction(self.file) as db:
            self.assertEqual(storage.authenticate(db, d["user"], d["token"].encode(), True), "demo")
        self.post("revoke", {"user":d["user"]})
        self.assertFalse(self.post("profile")["devices"])
        self.post("logout")
        self.post("profile", code=401)
        self.session = self.post("login", self.credentials)["session"]
        self.assertEqual(self.post("profile")["name"], "demo")

    def test_subscription(self):
        self.register()
        billing = self.app.billing
        billing.secret = ""
        self.post("checkout", {"plan":"plus"}, 403)
        billing.secret = "sk_test_dummy"
        billing.prices = {"plus":"price_A", "pro":"price_B"}
        self.post("checkout", {"plan":"unlisted"}, 400)
        with patch.object(billing, "request", side_effect=[
            {"id":"cus_demo"}, {"data":[]}, {"data":[]}, {"url":"https://checkout.stripe.com/test"}
        ]) as api:
            self.post("checkout", {"plan":"plus", "quota":"9999999"})
            self.assertEqual(api.call_args.args[1]["line_items[0][price]"], "price_A")
        sub = {"customer":"cus_demo","status":"active","items":{"data":[{"price":{"id":"price_A"}}]}}
        with patch.object(billing, "request", return_value={"data":[sub]}):
            self.post("refresh")
            self.assertEqual(self.post("profile")["quota"],100_000_000_000)
            sub["status"] = "canceled"
            self.post("refresh")
            self.assertEqual(self.post("profile")["quota"],2_000_000_000)

    def test_browser_files(self):
        self.register()
        def request(method, headers=None, body=None):
            c = http.client.HTTPConnection(*self.app.server_address, timeout=5)
            try:
                c.request(method, "/dav/" if method == "PROPFIND" else "/dav/sample.docx", body,
                          {"Authorization": "Bearer " + self.session, **(headers or {})})
                r = c.getresponse()
                return r.status, r.read()
            finally:
                c.close()
        self.assertEqual(request("PUT", {"If-None-Match":"*"}, b"doc")[0], 201)
        self.assertEqual(request("PUT", {}, b"replace")[0], 412)
        self.assertEqual(request("PUT", {"If-None-Match":"*"}, b"replace")[0], 412)
        self.assertIn(b"sample.docx", request("PROPFIND")[1])
        self.assertEqual(request("GET"), (200, b"doc"))
        self.post("logout")
        self.assertEqual(request("GET")[0], 401)
