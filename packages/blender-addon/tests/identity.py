# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Use Blender's unittest to verify stable targets against live bpy mutations."""
from pathlib import Path
import sys
import unittest
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bridge import fingerprint
from operations import apply, describe, ensure_ids, target, uid


class ObjectRefTests(unittest.TestCase):
    def setUp(self):
        self.obj = bpy.data.objects["Tall_03"]
        self.reference = describe(self.obj)
        self.key = self.reference["id"]
        self.move = [dict(op="move",id=self.key,delta=[.1,0,0])]

    def test_native_rename(self):
        old = fingerprint()
        self.obj.name = "Temporary changed name"
        try:
            self.assertEqual(target(self.key), self.obj)
            self.assertEqual(fingerprint(), old)
            self.assertEqual(describe(target(self.key))['name'], 'Temporary changed name')
        finally:
            self.obj.name = "Tall_03"

    def test_duplicate(self):
        old = fingerprint()
        duplicate = self.obj.copy()
        bpy.context.scene.collection.objects.link(duplicate)
        try:
            self.assertNotEqual(fingerprint(), old)
            with self.assertRaisesRegex(RuntimeError, "ambiguous"):
                apply(self.move,None)
            self.assertEqual(describe(self.obj), self.reference)
        finally:
            bpy.data.objects.remove(duplicate, do_unlink=True)

    def test_same_name_replacement(self):
        data = self.obj.data.copy()
        bpy.data.objects.remove(self.obj, do_unlink=True)
        replacement = bpy.data.objects.new("Tall_03", data)
        bpy.context.scene.collection.objects.link(replacement)
        ensure_ids()
        self.assertNotEqual(uid(replacement), self.key)
        with self.assertRaisesRegex(RuntimeError, "missing"):
            apply(self.move,None)
        self.assertEqual(list(replacement.location), [0,0,0])


if __name__ == "__main__":
    assert bpy.app.background and len(bpy.context.scene.objects) == 53
    ensure_ids()
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(ObjectRefTests)
    if not unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful():
        raise RuntimeError("Identity test failed")
