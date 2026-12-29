# SPDX-License-Identifier: MIT
import unittest
import test_cloud
from sync import Client, SyncError, safe


class Sync(unittest.TestCase):
    setUp = test_cloud.Cloud.setUp

    def test_portable_names(self):
        for name in ("con.TXT", "Com1.csv", "LPT9", "PRN", "AUX.png", "x.", "x ", "a|b"):
            with self.subTest(name=name):
                self.assertFalse(safe(name))
        for name in ("Revisión 2.xlsx", "Nube", "Contactos.txt", "COM10", "Plan de vuelo.pdf"):
            with self.subTest(name=name):
                self.assertTrue(safe(name))

    def test_two_computers(self):
        a = Client(self.url, "ana", self.keys["ana"])
        b = Client(self.url, "writer", self.keys["writer"])
        x, y = self.root / "pc", self.root / "mac"
        a.sync(x)
        (x / "Proyecto").mkdir()
        for filename in ["Informe.docx", "Costes.xlsx", "Ala.torno", "Diseño.bin"]:
            (x / "Proyecto" / filename).write_bytes(b"first")
        a.sync(x)
        b.sync(y)
        for f in (x / "Proyecto").iterdir():
            self.assertEqual((y / "Proyecto" / f.name).read_bytes(), b"first")
        (x / "Proyecto" / "Informe.docx").write_bytes(b"pc")
        (y / "Proyecto" / "Informe.docx").write_bytes(b"mac")
        a.sync(x)
        b.sync(y)
        self.assertEqual((y / "Proyecto" / "Informe.docx").read_bytes(), b"pc")
        self.assertEqual(next((y / "Proyecto").glob("conflicto-*.docx")).read_bytes(), b"mac")
        with self.assertRaises(SyncError):
            a.sync(y)

    def test_private_local_files(self):
        for name in ("..", ".ssh", "a/b", "abc:xyz", "NUL", "a\\b"):
            self.assertFalse(safe(name))
        with self.assertRaises(SyncError):
            Client("http://remote.test", "login", "key")
        a = Client(self.url, "ana", self.keys["ana"])
        with self.assertRaises(SyncError):
            a.sync(self.root)
        folder = self.root / "sync"
        a.sync(folder)
        (folder / "test").symlink_to(self.db)
        with self.assertRaises(SyncError):
            a.sync(folder)
