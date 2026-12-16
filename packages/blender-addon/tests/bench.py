# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Measure navigation RPC-to-published-scene time; excludes Tauri/WebView."""
import contextlib
import io
import json
import mmap
import os
import statistics
import struct
import sys
import time

from live import start, rpc, finish, root, hide

duration = float(sys.argv[1]) if len(sys.argv)>1 else 30
maps = {}


def generation(view):
    f = root / (view+'.rgba')
    if f.exists():
        try:
            with f.open("rb") as stream:
                return int.from_bytes(stream.read(4), 'little')
        except PermissionError:
            return 0
    if view not in maps:
        maps[view] = mmap.mmap(-1, 16, tagname=f"Local\\WB.{root.name}.{view}", access=mmap.ACCESS_READ)
    return int.from_bytes(maps[view][0:4], 'little')


def measure(mode):
    rpc("views",dict(mode=mode))
    rpc("seek",dict(frame=60))
    rpc("path")
    time.sleep(.6)
    start_generation = generation('scene')
    time.sleep(.5)
    idle = generation('scene')-start_generation
    dt = []
    begin = time.monotonic()
    with contextlib.redirect_stdout(io.StringIO()):
        while time.monotonic()-begin < duration:
            old = generation("scene")
            tic = time.monotonic()
            rpc("navigate",dict(mode="orbit",view="scene",dx=2,dy=0))
            while generation("scene") in (old,0):
                time.sleep(.001)
                assert time.monotonic()-tic < 5
            dt.append((time.monotonic()-tic)*1000)
    elapsed = time.monotonic()-begin
    return dict(mode=mode, seconds=round(elapsed,3), received=len(dt), fps=round(len(dt)/elapsed,2),
                mean_ms=round(statistics.mean(dt),2), p95_ms=round(statistics.quantiles(dt,n=20)[-1],2),
                idle_advances=idle)


if __name__=="__main__":
    start()
    try:
        rpc("state")
        hide()
        results = [measure(m) for m in ("scene","dual")]
        report = dict(transport="mmap" if maps else "replace", results=results)
        print(json.dumps(report))
        (root / "bench.json").write_text(json.dumps(report,indent=2))
    finally:
        finish()
