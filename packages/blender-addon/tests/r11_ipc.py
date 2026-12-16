# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Real Win32 sharing violations in two independent seek requests.

Run on Windows with Python. --base HEAD reads a Git snapshot. --rc4 requires
a staged, hash-verified copy of the previously tested RC4 Blender add-on.
Without either option, test the current working-tree add-on.
"""
import argparse
import ctypes as win
from ctypes import wintypes
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time
import uuid

import live

parser = argparse.ArgumentParser(description=__doc__)
source = parser.add_mutually_exclusive_group()
source.add_argument("--base")
source.add_argument("--rc4", type=Path)
opts = parser.parse_args()
repo = live.addon.parents[1]
home = live.root
addon = home / "addon"
addon.mkdir()
evidence = repo / "docs/dev/evidence/R11/host"
evidence.mkdir(parents=True, exist_ok=True)
target = "current"
commit = None
if opts.base:
    commit = subprocess.check_output(["git", "rev-parse", "--verify", opts.base+"^{commit}"],
                                     cwd=repo, text=True).strip()
    target = "before"
if opts.rc4:
    target = "rc4"
    rc4 = json.loads((evidence.parents[0] / "install-RC4.json").read_text(encoding="utf-8-sig"))["files"]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

for name in ("bridge.py", "viewport.py", "operations.py", "mcp_bridge.py", "wb_motion.py"):
    dst = addon / name
    if opts.base:
        dst.write_bytes(subprocess.check_output(["git", "show", commit+":packages/blender-addon/"+name], cwd=repo))
    else:
        shutil.copyfile((opts.rc4 or live.addon) / name, dst)
    if opts.rc4:
        assert digest(dst).upper() == rc4["addon\\"+name].upper()

# Observe interpreter audit events in a launcher. The copied production module
# and its handlers remain byte-identical to the selected version.
(home/"bridge.py").write_text(r'''
import sys, time
from pathlib import Path
import bpy
sys.path.insert(0, str(Path(__file__).resolve().parent / "addon"))
import bridge

def audit(event, args):
    if event not in ("open", "os.rename", "os.remove"):
        return
    item = args[1] if event == "os.rename" else args[0]
    if not isinstance(item, str) or not item.endswith(".json"):
        return
    item = Path(item)
    if item.parent.name in ("in","out"):
        print("IPC_TRACE", event, item.parent.name, item.stem, time.time_ns(), flush=True)

session = bridge.Session(*sys.argv[sys.argv.index("--")+1:])
sys.addaudithook(audit)
# Observe real frame evaluation, including repeated dispatch to the same frame.
def record(scene, depsgraph):
    print("IPC_FRAME", scene.frame_current, time.time_ns(), flush=True)

bpy.app.handlers.frame_change_post.append(record)
bridge.watch_host()
bpy.app.timers.register(session.start, first_interval=.2)
''', encoding="utf8")
live.addon = home
os.environ["BLENDER_USER_CONFIG"] = str(home)
os.environ["WB_HOST_PID"] = str(os.getpid())
kernel = win.WinDLL('kernel32', use_last_error=True)
kernel.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, win.c_void_p,
                               wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
kernel.CreateFileW.restype = wintypes.HANDLE
kernel.CloseHandle.argtypes = [wintypes.HANDLE]
kernel.WriteFile.argtypes = [wintypes.HANDLE, win.c_char_p, wintypes.DWORD,
                             win.POINTER(wintypes.DWORD), win.c_void_p]


def check(flag):
    if not flag:
        raise win.WinError(win.get_last_error())


def exercise(mode, frame):
    op = str(uuid.uuid4())
    entry = home / "in" / (op + ".json")
    out = home / "out" / entry.name
    payload = json.dumps(dict(instance=live.instance, opId=op, action="seek", args={"frame":frame})).encode()
    if mode == "read":
        # Permit only DELETE so the fully published input cannot yet be read.
        staged = entry.with_suffix(".pending")
        staged.write_bytes(payload)
        lock = kernel.CreateFileW(str(staged), 0x80000000, 4, None, 3, 0, None)
    else:
        # Allow the reader, but not DELETE. Write all bytes in one call.
        lock = kernel.CreateFileW(str(entry), 0x40000000, 1, None, 1, 0, None)
    check(lock != win.c_void_p(-1).value)
    receipts = []
    started = time.time_ns()
    try:
        if mode == "read":
            staged.rename(entry)
        else:
            written = wintypes.DWORD()
            check(kernel.WriteFile(lock,payload,len(payload),win.byref(written),None))
            assert written.value == len(payload)
        deadline = time.monotonic()+.140
        while time.monotonic() < deadline:
            time.sleep(.001)
    finally:
        released = time.time_ns()
        check(kernel.CloseHandle(lock))
    limit = time.monotonic()+5
    while (entry.exists() or not out.exists()) and time.monotonic() < limit:
        time.sleep(.002)
    assert not entry.exists() and out.exists()
    first = json.loads(out.read_bytes())
    receipts.append(first)
    out.unlink()
    time.sleep(.220)
    if out.exists():
        receipts.append(json.loads(out.read_bytes()))
    state = live.rpc("state")
    return dict(mode=mode, op=op, requested=frame, actual=state["frame"], success=first["ok"],
                denied=not first["ok"] and ("Permission denied" in first["error"] or
                        "Errno 13" in first["error"] or "WinError 32" in first["error"]),
                lockMs=round((released-started)/1e6,3), releaseEpochNs=released,
                receiptFilesSeen=len(receipts))


def annotate(item, lines):
    op = item["op"]
    events = [line.split() for line in lines if line.startswith("IPC_TRACE ") and op in line]
    def count(event, directory, locked=False):
        return sum(1 for _, kind, where, _, ns in events if kind == event and where == directory
                   and (not locked or int(ns)<item["releaseEpochNs"]))
    item.update(readAttempts=count("open","in"), lockedReads=count("open","in",True),
                deleteAttempts=count("os.remove","in"), lockedDeletes=count("os.remove","in",True),
                publicationAttempts=count("os.rename","out"),
                evaluations=sum(line.startswith("IPC_FRAME "+str(item["requested"])+" ") for line in lines))
    item.pop("releaseEpochNs")
    return item


sample = digest(live.src)
live.start()
try:
    assert live.rpc("state")["frame"] == 1
    live.hide()
    live.rpc("views", {"mode":"camera"})
    live.rpc("seek", {"frame":20})
    assert live.rpc("state")["frame"] == 20
    readings = [exercise("read", 60), exercise("delete", 61)]
finally:
    live.finish()
assert digest(live.src) == sample
lines = (home / "log.txt").read_text(errors="replace").splitlines()
data = dict(kind=target, git=commit, run=home.name, sampleSha256=sample,
            hashes={p.name:digest(p) for p in addon.glob("*.py")},
            probes=[annotate(item, lines) for item in readings])
print("IPC_RESULT",json.dumps(data))
(home / "result.json").write_text(json.dumps(data,indent=2)+"\n")
first, second = readings
assert first["lockedReads"] and second["lockedDeletes"], "Did not overlap both locks"
assert second["success"] and second["actual"] == 61
if target == "current":
    assert first["success"] and first["actual"] == 60
    assert all(item["evaluations"] == item["publicationAttempts"] == item["receiptFilesSeen"] == 1
               for item in readings)
else:
    assert first["denied"] and first["actual"] == 20 and first["evaluations"] == 0
    assert second["publicationAttempts"] > 1 and second["evaluations"] > 1
shutil.copyfile(home/"result.json", evidence/("ipc-"+target+".json"))
