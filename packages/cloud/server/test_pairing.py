# SPDX-License-Identifier: MIT
from concurrent.futures import ThreadPoolExecutor
import unittest
from unittest.mock import patch

import pairing
import storage
import test_accounts


class Link(unittest.TestCase):
    setUp = test_accounts.Accounts.setUp
    post = test_accounts.Accounts.post
    register = test_accounts.Accounts.register

    def begin(self):
        challenge = self.post("link/begin", {"app":"launcher"})
        return {"code":challenge["user_code"]}, {"device_code":challenge["device_code"]}

    def test_consent_and_single_use(self):
        code, secret = self.begin()
        self.post("link/approve", code, 401)
        self.register()
        self.assertEqual(self.post("link/preview", code)["app"], "Nodalia Launcher")
        self.assertEqual(self.post("link/check", secret), {"state":"pending"})
        self.post("link/approve", code)
        self.assertEqual(self.post("link/deny", code)["state"], "unavailable")
        self.post("link/check", {"device_code":code["code"]}, 410)
        self.assertEqual(self.post("link/check", secret)["name"], "demo")
        self.post("link/finish", {**secret, "name":"otro"}, 403)
        self.assertFalse(self.post("profile")["devices"])
        def finish(_):
            try:
                return pairing.device(self.file, "finish", {**secret, "name":"demo"})
            except storage.Failure as err:
                return err.status
        with ThreadPoolExecutor(4) as pool:
            outcomes = list(pool.map(finish, range(4)))
        self.assertEqual(outcomes.count(410), 3)
        device = next(x for x in outcomes if isinstance(x, dict))
        self.assertEqual(self.post("profile")["labels"], {device["user"]:"Nodalia Launcher"})
        with storage.transaction(self.file) as db:
            self.assertEqual(storage.authenticate(db, device["user"], device["token"].encode(), True), "demo")
        self.post("revoke", {"user":device["user"]})
        self.assertEqual(self.post("profile")["labels"], {})

    def test_app_names_are_server_controlled(self):
        self.register()
        self.post("link/begin", {"app":"Cliente desconocido"}, 400)
        for app, label in pairing.APPS.items():
            challenge = self.post("link/begin", {"app":app})
            preview = self.post("link/preview", {"code":challenge["user_code"]})
            self.assertEqual(preview, {"state":"pending", "app":label})
            self.post("link/cancel", {"device_code":challenge["device_code"]})

    def test_expired_denied_cancelled(self):
        self.register()
        code, secret = self.begin()
        self.post("link/deny", code)
        self.assertEqual(self.post("link/finish", secret)["state"], "denied")
        self.post("link/cancel", secret)
        self.post("link/check", secret, 410)
        code, secret = self.begin()
        self.post("link/approve", code)
        import time
        with patch("pairing.time.time", return_value=time.time()+301):
            self.post("link/finish", {**secret, "name":"demo"}, 410)
        self.assertFalse(self.post("profile")["devices"])

    def test_throttle(self):
        self.register()
        for _ in range(16):
            self.assertEqual(self.post("link/preview", {"code":"invalid"})["state"], "unavailable")
        self.post("link/preview", {"code":"invalid"}, 429)

    def test_browser_folder_pairing(self):
        import sync
        from pathlib import Path
        self.register()
        codes = []
        def message(*parts):
            codes.append(parts[1])
        def confirm(url):
            self.assertEqual(url, self.app.origin + "/cuenta/#vincular")
            self.assertNotIn(codes[0], url)
            self.post("link/approve", {"code": codes[0]})
        with patch("builtins.print", side_effect=message):
            client = sync.pair(self.app.origin, lambda _: "s", confirm)
        folder = Path(self.file).parent / "linked"
        client.sync(folder)
        (folder / "test.bin").write_bytes(b"hello")
        client.sync(folder)
        self.assertEqual(self.post("profile")["used"], 5)
