# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Request smaller scene buffers only during a burst of navigation events."""


class MotionPreview:
    limit = 840
    hold = .140

    def __init__(self):
        self.mode = None
        self.deadline = 0
        self.active = False

    def stop(self):
        """True means the last frame may be small and must be invalidated."""
        redraw = self.active
        self.mode = None
        self.deadline = 0
        self.active = False
        return redraw

    def navigate(self, arg, now):
        mode = arg["mode"]
        axes = ("dx", "dy", "dz", "right", "up") if mode == "walk" else ("dx", "dy")
        if (mode not in ("orbit", "walk") or arg.get("phase") in ("start", "confirm", "cancel")
                or not any(arg.get(k) for k in axes)):
            self.stop()
            return
        self.active = self.mode == mode and now < self.deadline
        self.mode = mode
        self.deadline = now + self.hold

    def tick(self, now):
        return self.active and now >= self.deadline and self.stop()

    def size(self, w, h):
        longest = max(w, h)
        if not self.active or longest <= self.limit or min(w, h) < 2:
            return w, h
        factor = self.limit / longest
        return max(2, round(w * factor)), max(2, round(h * factor))
