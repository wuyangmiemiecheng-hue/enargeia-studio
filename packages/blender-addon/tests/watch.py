# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run and hide a disposable Blender child, then let its explicitly paired
short-lived dummy parent go away. Never touch other windows or host processes."""
import ctypes as c
import os
import subprocess
import sys
import time
import live

user = c.WinDLL("user32")
hwnd = c.c_void_p
user.GetWindowThreadProcessId.argtypes = hwnd,c.POINTER(c.c_uint)
user.GetClassNameW.argtypes = hwnd, c.c_wchar_p, c.c_int
user.ShowWindowAsync.argtypes = hwnd, c.c_int
user.IsWindowVisible.argtypes = hwnd,
windows = []

@c.WINFUNCTYPE(c.c_int, hwnd, hwnd)
def pair(w, param):
    owner = c.c_uint()
    user.GetWindowThreadProcessId(w, c.byref(owner))
    if owner.value == live.process.pid:
        cls = c.create_unicode_buffer(160)
        user.GetClassNameW(w, cls, 160)
        if cls.value == "GHOST_WindowClass" or 'blender' in cls.value.lower():
            windows.append(w)
    return True


host = subprocess.Popen([sys.executable,"-c","import sys;sys.stdin.read()"],stdin=subprocess.PIPE)
os.environ['WB_HOST_PID'] = str(host.pid)
live.start()
try:
    live.rpc("state")
    user.EnumWindows(pair, 0)
    assert windows
    for win in windows:
        user.ShowWindowAsync(win,0)
    time.sleep(.6)
    assert not any(user.IsWindowVisible(w) for w in windows)
    host.stdin.close()
    host.wait(2)
    time.sleep(1.2)
    assert any(user.IsWindowVisible(w) for w in windows)
    assert live.rpc("state")["instance"] == live.instance
    print("PASS: this Blender instance's hidden window reappeared")
finally:
    host.stdin.close()
    live.finish()
