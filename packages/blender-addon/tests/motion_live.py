# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Opt-in Windows integration test. Run: python -B tests/motion_live.py --run-blender

Only the copied Kitchen-A scene in the test session is opened. During the
idle test the host reads the WB03 stream without sending a refresh request.
"""
import argparse
import hashlib
import json
import mmap
from pathlib import Path
import statistics
import struct
import time

from PIL import Image

header = struct.Struct("<IIIi4sI48s256s8s")


def read_header(view):
    path = live.root / (view + ".rgba")
    if path.exists():
        with path.open("rb") as f:
            raw = f.read(header.size)
    else:
        name = f"Local\\WB.{live.root.name}.{view}"
        with mmap.mmap(-1, 64 * 1024 * 1024, tagname=name, access=mmap.ACCESS_READ) as mm:
            raw = mm[:header.size]
            if mm[:4] != raw[:4]:
                return None
    gen, w, h, frame, magic, version, owner, camera, source = header.unpack(raw)
    if not gen:
        return None
    assert magic == b"WB03" and version == initial["version"] and frame == initial["frame"]
    assert owner.rstrip(b"\0").decode() == live.instance
    assert source.rstrip(b"\0").decode() == view
    assert camera.rstrip(b"\0").decode() == initial["camera"]
    return gen, (w, h)


def wait_for_frame(generation, expected, timeout=3):
    deadline = time.monotonic() + timeout
    seen = set()
    while time.monotonic() < deadline:
        frame = read_header("scene")
        if frame and frame[0] > generation:
            seen.add(frame)
            if frame[1] == expected:
                return frame[0]
        time.sleep(.002)
    raise AssertionError((generation, expected, seen))


def capture(view):
    cap = live.rpc("capture", dict(view=view, frame=initial["frame"]))
    path = Path(cap["path"])
    assert path.parent == live.root and cap["version"] == initial["version"]
    assert cap["instance"] == live.instance and cap["view"] == view
    assert cap["camera"] == initial["camera"] and cap["frame"] == initial["frame"]
    with Image.open(path) as im:
        assert im.format == "PNG" and im.getextrema()[0][1] - im.getextrema()[0][0] > 30
        return dict(file=path.name, size=im.size, gen=cap["generation"],
                    pixels_sha256=hashlib.sha256(im.tobytes()).hexdigest())


def burst(mode, count):
    events = []
    gen = read_header("scene")[0]
    for i in range(count):
        args = dict(mode=mode, view="scene")
        if mode == "orbit":
            args.update(dx=.8, dy=-.2)
        else:
            args.update(dz=.008, right=.002)
        sent = time.monotonic()
        live.rpc("navigate", args)
        gen = wait_for_frame(gen, full if i == 0 else reduced)
        events.append(dict(gen=gen, ms=round((time.monotonic() - sent) * 1000, 2)))
    return sent, gen, events


def exercise(mode):
    if mode == "walk":
        live.rpc("navigate", dict(mode=mode, phase="start"))
        capture("scene")
    sent, moving, events = burst(mode, 14)
    # No RPC or native UI events between the last navigation and this read.
    restored = wait_for_frame(moving, full)
    idle = (time.monotonic() - sent) * 1000
    assert idle >= 139, idle
    stable = capture("scene")
    assert stable["size"] == full and stable["gen"] >= restored
    sent, moving, _ = burst(mode, 5)
    elapsed = (time.monotonic() - sent) * 1000
    assert elapsed < 140, "Missed the capture-during-motion window"
    immediate = capture("scene")
    assert immediate["gen"] > moving and immediate["size"] == full
    assert stable["pixels_sha256"] != immediate["pixels_sha256"]
    settled = capture("scene")
    assert immediate["pixels_sha256"] == settled["pixels_sha256"]
    assert live.rpc("pose", {"view": "camera"}) == camera_pose
    if mode == "walk":
        live.rpc("navigate", dict(mode=mode, phase="cancel"))
        assert capture("scene")["size"] == full
    return dict(events=events, median_moving_ms=statistics.median(e["ms"] for e in events[2:]),
                idle_ms=round(idle, 2), restored_generation=restored, stable=stable,
                capture_requested_ms=round(elapsed, 2), capture_while_moving=immediate,
                settled=settled)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-blender", action="store_true", required=True)
    parser.parse_args()
    import live

    live.start()
    try:
        initial = live.rpc("state")
        live.hide()
        camera_pose = live.rpc("pose", dict(view="camera"))
        first = capture("scene")
        full = first["size"]
        assert max(full) > 840, "Use a larger window for this test"
        reduced = tuple(round(x * 840 / max(full)) for x in full)
        result = dict(full=full, reduced=reduced, initial=first)
        for mode in ("orbit", "walk"):
            result[mode] = exercise(mode)
        for mode in ("zoom", "pan"):
            gen = read_header("scene")[0]
            for _ in range(3):
                live.rpc("navigate", dict(mode=mode, dx=1, dy=1))
                gen = wait_for_frame(gen, full, timeout=.13)
        live.rpc("views", dict(mode="dual"))
        result["camera_before"] = capture("camera")
        capture("scene")
        sent, moving, _ = burst("orbit", 6)
        assert (time.monotonic() - sent) < .14
        result["camera_during"] = capture("camera")
        assert result["camera_during"]["size"] == result["camera_before"]["size"]
        assert result["camera_during"]["pixels_sha256"] == result["camera_before"]["pixels_sha256"]
        assert capture("scene")["size"] == full
        assert "locked" in live.rpc("navigate", dict(mode="orbit", view="camera", dx=1), fail=True)
        assert live.rpc("pose", dict(view="camera")) == camera_pose
        final = live.rpc("state")
        assert not final["viewErrors"], final["viewErrors"]
        for key in ("version", "frame", "camera", "width", "height", "fps", "dirty", "objects"):
            assert initial[key] == final[key], key
        result["camera_pose"] = camera_pose
        result["camera_unchanged"] = True
        report = json.dumps(result, indent=2)
        (live.root / "motion-observed.json").write_text(report, encoding="utf8")
        print(report)
    finally:
        live.finish()
