# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run in host Python. Requires interactive Windows desktop and Blender 5.x."""
import json
import ctypes as c
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import time
import uuid

from PIL import Image

addon = Path(__file__).resolve().parents[1]
src = addon.parents[1] / "examples/kitchen/Kitchen-A.blend"
exe = os.getenv("BLENDER") or os.getenv("WB_BLENDER") or shutil.which("blender.exe") or "blender.exe"
tmp = addon / "tests/tmp"
tmp.mkdir(exist_ok=True)
root = tmp / str(uuid.uuid4())
root.mkdir()
print(root, flush=True)
main = root / 'main.blend'
instance = str(uuid.uuid4())
(root / 'in').mkdir()
(root / 'out').mkdir()


def rpc(action, args=None, *, fail=False, nonce=None, session=None):
    key = nonce or str(uuid.uuid4())
    request = dict(instance=instance if session is None else session, action=action, args=args or {}, opId=key)
    temp = root / "request"
    temp.write_text(json.dumps(request), encoding="utf8")
    temp.replace(root / 'in' / (key + ".json"))
    result = root / 'out' / (key + ".json")
    start = time.monotonic()
    # Windows may expose a just-published directory entry while a handle
    # is still closing. Only retry reading/removing the same receipt, never
    # resubmit a request or hide JSON errors. Keep the same 25 s deadline.
    while True:
        try:
            answer = json.loads(result.read_bytes())
            result.unlink()
            break
        except (PermissionError, FileNotFoundError) as error:
            if time.monotonic() - start > 25 or process.poll() is not None:
                raise RuntimeError(action + " timeout") from error
            time.sleep(.003)
    ms = int((time.monotonic() - start)*1000)
    print(action, ms, "ms", answer.get("error", "ok"), flush=True)
    assert fail != answer["ok"], (request, answer)
    return answer.get("error") if fail else answer.get("data")


def start(empty=False, reopen=False, source=None):
    global process
    if not empty and not reopen:
        shutil.copyfile(src, main)
    with (root / "log.txt").open("ab") as log:
        process = subprocess.Popen(
            [exe, "--no-window-focus", "-p", "30", "30", "1600", "1000",
             "--factory-startup", "--disable-autoexec", *([str(main)] if not empty else []),
             "--python", str(addon / "bridge.py"), "--", str(root), instance, str(main),
             *([str(source)] if source else [])],
            stdout=log, stderr=subprocess.STDOUT, env=dict(os.environ, TEMP=str(root), TMP=str(root)),
            startupinfo=subprocess.STARTUPINFO(dwFlags=subprocess.STARTF_USESHOWWINDOW, wShowWindow=0))


def finish():
    try:
        rpc("shutdown")
        process.wait(10)
    except Exception:
        process.terminate()
    print((root / "log.txt").read_text(errors="replace")[-4000:])


def hide():
    """Only touch the child created by this test harness."""
    user = c.WinDLL("user32")
    hwnd = c.c_void_p
    user.GetWindowThreadProcessId.argtypes = hwnd, c.POINTER(c.c_uint)
    user.GetClassNameW.argtypes = hwnd, c.c_wchar_p, c.c_int
    user.ShowWindowAsync.argtypes = hwnd, c.c_int
    user.IsWindowVisible.argtypes = hwnd,
    windows = []

    @c.WINFUNCTYPE(c.c_int, hwnd, hwnd)
    def pair(w, param):
        owner = c.c_uint()
        user.GetWindowThreadProcessId(w, c.byref(owner))
        if owner.value == process.pid:
            cls = c.create_unicode_buffer(160)
            user.GetClassNameW(w, cls, 160)
            if cls.value == "GHOST_WindowClass":
                windows.append(w)
                user.ShowWindowAsync(w, 0)
        return True

    user.EnumWindows(pair, 0)
    time.sleep(.2)
    assert windows and not any(user.IsWindowVisible(w) for w in windows)


def capture(view, frame=60):
    cap = rpc("capture", dict(view=view, frame=frame))
    image = Image.open(cap["path"])
    print(view, image.size, cap["generation"])
    image.save(root / (view + ".png"))
    assert image.getextrema()[0][1] - image.getextrema()[0][0] > 30
    return cap


def demo():
    start()
    try:
        first = rpc("state")
        print({k:v for k,v in first.items() if k != 'objects'})
        rpc("seek", {"frame":60})
        rpc("views", {"mode":"dual"})
        path = rpc("path")
        print("keys", path["keys"])
        capture("scene")
        capture("camera")
        rpc("select", dict(view="camera", x=.31, y=.45))
        print(rpc("state")["selected"])
        rpc("navigate", dict(view="scene", mode="orbit", dx=30, dy=3))
        print(rpc("pose"))
        print(rpc("snapshot", {"path":str(root / "copy.blend")}))
    finally:
        finish()


if __name__ == "__main__":
    demo()
