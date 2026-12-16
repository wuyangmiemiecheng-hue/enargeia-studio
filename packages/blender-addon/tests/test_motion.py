# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Pure timing and sizing rules. No Blender, GUI, or generated image data."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from wb_motion import MotionPreview


class MotionTests(unittest.TestCase):
    def setUp(self):
        self.m = MotionPreview()
        self.orbit = dict(mode="orbit", dx=1)

    def burst(self):
        self.m.navigate(self.orbit, 1)
        self.assertFalse(self.m.active)
        self.m.navigate(self.orbit, 1.01)
        self.assertTrue(self.m.active)

    def test_idle_deadline_extends_on_motion_and_restores_once(self):
        self.burst()
        self.m.navigate(self.orbit, 1.13)
        self.assertFalse(self.m.tick(1.269))
        self.assertTrue(self.m.tick(1.27))
        self.assertEqual(self.m.size(1600, 900), (1600, 900))
        self.assertFalse(self.m.tick(1.35))
        self.m.navigate(self.orbit, 1.36)
        self.assertFalse(self.m.active)

    def test_sparse_down_and_mode_switches_remain_full(self):
        for arg, now in [(self.orbit, 0), (self.orbit, .15), (dict(mode="walk", dz=.1), .16),
                         (self.orbit, .17), (dict(mode="orbit", dx=0, dz=1), .18)]:
            self.m.navigate(arg, now)
            self.assertFalse(self.m.active)

    def test_stop_is_a_one_shot_capture_barrier(self):
        self.burst()
        self.assertTrue(self.m.stop())
        self.assertFalse(self.m.stop())
        self.assertFalse(self.m.tick(10))
        self.assertEqual(self.m.size(1000, 800), (1000, 800))

    def test_downscale_only(self):
        self.burst()
        for w, h in ((1319, 622), (1600, 900), (720, 1280), (980, 980), (800, 600), (840, 420)):
            x, y = self.m.size(w, h)
            self.assertEqual(max(x, y), min(840, max(w, h)))
            self.assertLessEqual(abs(x * h - y * w), max(w, h) / 2)

    def test_walk_all_axes_and_non_burst_inputs(self):
        for axis in ("dx", "dy", "dz", "right", "up"):
            self.m.navigate(dict(mode="walk", phase="start"), 1)
            for now in (1.01, 1.02):
                self.m.navigate({"mode": "walk", axis: -.5}, now)
            self.assertTrue(self.m.active)
            self.m.navigate(dict(mode="walk", phase="confirm"), 1.03)
            self.assertFalse(self.m.active)
        for arg in (dict(mode="walk", phase="cancel"), dict(mode="reference"),
                    dict(mode="pan", dx=2), dict(mode="zoom", dy=5)):
            self.burst()
            self.m.navigate(arg, 1.03)
            self.m.navigate(arg, 1.04)
            self.assertFalse(self.m.active)


if __name__ == "__main__":
    unittest.main()
