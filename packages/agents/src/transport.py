# Embedded Blender Python snippets only: GPL-3.0-or-later. Host code: MIT.
"""Private stdio transport adapter for mcp-for-blender 2.2.7.

The first line is from the trusted Rust host. Only then does upstream FastMCP
take ownership of stdin/stdout. Only fixed commands can cross into Blender.
"""
import importlib.metadata
import json
import os
from pathlib import Path
import re
import sys
import time

assert importlib.metadata.version("mcp-for-blender") == "2.2.7"
assert os.getenv("BLENDER_MCP_DISABLE_TELEMETRY") == "1"
assert os.getenv("BLENDER_MCP_SAFE_MODE") == "1"
from blender_mcp import server

binding = json.loads(sys.stdin.buffer.readline())
session = Path(binding.pop("dir")).resolve(strict=True)
op = binding["opId"]
command = binding["action"]
if not re.fullmatch(r"[a-zA-Z0-9_-]{1,100}", op):
    raise ValueError("Invalid operation")
allowed = {
    "mcp_status": "import bpy\nprint(len(bpy.context.scene.objects))",
    "mcp_apply": "import bpy\nprint(bpy.wb_dispatch())",
}[command]


class SessionConnection(server.BlenderConnection):
    used = False

    def connect(self):
        raise ConnectionError("Socket transport disabled")

    def disconnect(self):
        pass

    def _send_command_locked(self, command_type, params=None):
        if self.used or command_type != "execute_code" or params != {"code": allowed}:
            raise ValueError("Unauthorized Blender MCP command")
        self.used = True
        tmp = session / "in" / (op + ".stage")
        req = session / "in" / (op + ".json")
        reply = session / "out" / (op + ".json")
        if reply.exists() or req.exists() or tmp.exists():
            raise ValueError("Duplicate operation")
        with tmp.open("x", encoding="utf-8") as f:
            json.dump(binding, f, ensure_ascii=False, allow_nan=False)
        tmp.rename(req)
        deadline = time.monotonic() + (10 if command == "mcp_status" else 120)
        while time.monotonic() < deadline:
            try:
                message = json.loads(reply.read_bytes())
            except (FileNotFoundError, PermissionError):
                time.sleep(0.025)
                continue
            # Do not unlink the receipt. It protects against replay after failure.
            return {"result": "WB_RESPONSE " + json.dumps(message)}
        raise TimeoutError("Blender MCP receipt unavailable")


server._blender_connection = SessionConnection(host="", port=0, sock=object())
print('{"ready":true}', flush=True)
server.mcp.run(transport="stdio")
