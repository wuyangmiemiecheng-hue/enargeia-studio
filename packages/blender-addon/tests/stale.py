# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""T25: collect actual reordered Blender frames for the desktop/frame unit test.

Run from packages/blender-addon with Python. This launches a private test copy,
then runs the isolated Vitest file against the recorded, unmodified pixels.
Set WB_FRAMEBUS=files to test the file fallback too.
"""
import hashlib
import json
import mmap
import os
import struct
import subprocess
import time

import live
from live import root, rpc

cases = root / "cases"
cases.mkdir()


def read(view):
    target = root / f"{view}.rgba"
    if target.is_file():
        return target.read_bytes()
    with mmap.mmap(-1, 64*1024*1024, tagname=f"Local\\WB.{root.name}.{view}", access=mmap.ACCESS_READ) as data:
        for _ in range(50):
            old,w,h = struct.unpack_from("<III",data)
            if old:
                buf = data[:648 + w*h*4]
                if struct.unpack_from("<I",data)[0] == old:
                    return buf
            time.sleep(.005)
    raise AssertionError("No settled frame")


def record(label, frame, view="camera"):
    state = rpc("state")
    assert state['frame'] == frame
    cap = rpc('capture', dict(view=view,frame=frame))
    assert (cap['frame'],cap['view'],cap['camera']) == (frame,view,state['camera'])
    raw = read(view)
    gen,w,h,actual,magic,v,owner,name,source = struct.unpack_from("<IIIi4sI48s256s8s",raw)
    assert magic == b"WB03" and gen >= cap['generation'] and v == state["version"]
    assert actual == frame and owner.rstrip(b'\0').decode() == live.instance
    assert name.rstrip(b'\0').decode() == state['camera'] and source.rstrip(b'\0').decode() == view
    assert len(raw) == 648+w*h*4
    (cases/(label+'.rgba')).write_bytes(raw)
    return dict(camera=state['camera'],frame=actual,version=v,view=view,generation=gen,
                size=[w,h],hash=hashlib.sha256(raw[648:]).hexdigest())


if __name__ == '__main__':
    live.start()
    evidence = {}
    try:
        rpc("state")
        live.hide()
        rpc("views",dict(mode="dual"))
        rpc("path")
        rpc("seek",dict(frame=60))
        evidence["old"] = record("old",60)
        rpc("seek",dict(frame=61))
        evidence["late"] = record("late",61)
        for i in range(20):
            rpc("seek",dict(frame=120 if i%2==0 else 1))
        rpc("seek",dict(frame=60))
        evidence["current"] = record("current",60)
        evidence["scene"] = record("scene",60,"scene")
        assert evidence['old']['hash'] == evidence['current']['hash']
        assert evidence['old']['hash'] != evidence['late']['hash']
        new = rpc("camera",dict(version=rpc("state")["version"],duplicate="镜头.02",lens=48))
        assert rpc("path")["samples"][59]['lens'] == 48
        evidence["other"] = record("other",60)
        assert evidence['current']['hash'] != evidence['other']['hash']
        rpc("undo",dict(version=new["version"]))
        assert rpc("path")["samples"][59]['lens'] == 31
        evidence["undo"] = record("undo",60)
        assert evidence['undo']['hash'] == evidence['current']['hash']
        assert evidence['undo']['version'] > evidence['other']['version']
    finally:
        live.finish()
    print(json.dumps(evidence,ensure_ascii=True))
    (root/"observed.json").write_text(json.dumps(evidence,indent=2))
    subprocess.run(["npm.cmd","run","test","--workspace","apps/desktop","--","viewport-frame.test.mjs"],
                   env=dict(os.environ,WB_T25_FRAMES=str(cases)),cwd=live.addon.parents[1],check=True)
