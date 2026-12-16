# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run only a compiled-in command via the user's pinned MCP for Blender addon.

No network listener, preference changes or code from the caller. Must be
called by bridge.dispatch in the bound scene on Blender's main thread.
"""
import hashlib
import importlib.util
import os
import sys
import threading
from pathlib import Path

import bpy

ADDON_SHA256 = "a7b3873aed8405bd2785292ab9b916a4392129f82a02a336b62ac14aa121828b"
CODE = "import bpy\nprint(bpy.wb_dispatch())"
_server = None


def _load():
    global _server
    if _server is not None:
        return _server
    scripts = bpy.utils.user_resource("SCRIPTS")
    paths = []
    if scripts:
        paths.append(Path(scripts) / "addons" / "blender_mcp.py")
    # Factory settings with a private BLENDER_USER_SCRIPTS directory.
    if os.environ.get("APPDATA"):
        paths.append(Path(os.environ["APPDATA"]) / "Blender Foundation" / "Blender" /
                     ("%d.%d" % bpy.app.version[:2]) / "scripts" / "addons" / "blender_mcp.py")
    if os.getenv("WB_MCP_ADDON"):
        paths.insert(0, Path(os.environ["WB_MCP_ADDON"]))
    for path in paths:
        if not path.is_file():
            continue
        payload = path.read_bytes()
        if hashlib.sha256(payload).hexdigest() != ADDON_SHA256:
            raise RuntimeError("Unverified Blender MCP addon. Expected pinned addon 1.8 protocol 15")
        spec = importlib.util.spec_from_file_location("_wb_mcp_addon", path)
        module = importlib.util.module_from_spec(spec)
        sys.modules[spec.name] = module
        # Execute the hash-verified bytes, never another file or a cached .pyc.
        exec(compile(payload, str(path), "exec"), module.__dict__)
        _server = module.BlenderMCPServer()
        return _server
    raise RuntimeError("Missing Blender MCP addon (expected version 1.8)")


def dispatch_mcp(apply=None):
    if threading.current_thread() is not threading.main_thread():
        raise RuntimeError("MCP must run on the main Blender thread")
    server = _load()
    if apply is None:
        info = server.get_addon_info()
        scene = server.get_scene_info()
        if (info.get("protocol_version") != 15 or "execute_code" not in info["capabilities"]
                or scene.get("object_count") != len(bpy.context.scene.objects)):
            raise RuntimeError("Blender MCP handshake or read-back failed")
        return {"addon": info["addon_version"], "protocol": info["protocol_version"],
                "frame": bpy.context.scene.frame_current, "objectCount": scene["object_count"]}
    if hasattr(bpy, "wb_dispatch"):
        raise RuntimeError("MCP apply already running")
    outcome = []
    failure = []

    def run_once():
        if outcome or failure:
            raise RuntimeError("MCP attempted duplicate apply")
        try:
            outcome.append(apply())
            return "WB_APPLIED"
        except Exception as exc:
            failure.append(exc)
            return "WB_REJECTED"

    bpy.wb_dispatch = run_once
    try:
        reply = server.execute_code(CODE)
    finally:
        del bpy.wb_dispatch
    if failure:
        raise failure[0]
    if len(outcome) != 1 or not reply["executed"] or "WB_APPLIED" not in reply["result"]:
        raise RuntimeError("MCP result uncertain. Inspect scene before any retry")
    return outcome[0]
