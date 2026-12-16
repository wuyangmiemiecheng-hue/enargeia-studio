# Embedded Blender Python snippets only: GPL-3.0-or-later. Host code: MIT.
"""T13 opt-in. Two disposable copies, real MCP transport. No model or live socket."""
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import threading
import time
import uuid

root = Path(__file__).resolve().parents[3]
sample = root / "examples/kitchen/Kitchen-A.blend"
transport = root / "packages/agents/src/transport.py"
addon = root / "packages/blender-addon/bridge.py"
blender = os.getenv("WB_BLENDER") or shutil.which("blender.exe") or "blender.exe"
python = os.environ["WB_MCP_PYTHON"]
run = root / "tmp" / ("T13-" + str(uuid.uuid4()))
run.mkdir(parents=True)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def nonce():
    return str(uuid.uuid4())


def wait(path, child):
    deadline = time.monotonic() + 20
    while not path.exists():
        if child.poll() is not None or time.monotonic() > deadline:
            raise RuntimeError("No Blender receipt")
        time.sleep(.001)


def rpc(session, action):
    folder, instance, child = session
    op = nonce()
    name = op + ".json"
    tmp = folder / "in" / (op + ".stage")
    tmp.write_text(json.dumps(dict(opId=op, instance=instance, action=action, args={})))
    tmp.rename(folder / "in" / name)
    output = folder / "out" / name
    wait(output, child)
    data = json.loads(output.read_bytes())
    assert data["ok"]
    return data["data"]


@contextmanager
def project(label):
    folder = run / label
    (folder / "in").mkdir(parents=True)
    (folder / "out").mkdir()
    main = folder / "main.blend"
    shutil.copyfile(sample, main)
    instance = nonce()
    child = sp.Popen([blender, "--factory-startup", "--disable-autoexec", "--no-window-focus",
                      "-p", "0", "0", "800", "600", main, "--python", addon, "--",
                      folder, instance, main], cwd=folder, stdout=sp.DEVNULL, stderr=sp.DEVNULL,
                     env=dict(os.environ, TEMP=str(folder), TMP=str(folder), WB_HOST_PID=str(os.getpid())),
                     startupinfo=sp.STARTUPINFO(dwFlags=sp.STARTF_USESHOWWINDOW, wShowWindow=0))
    session = folder, instance, child
    try:
        yield session
    finally:
        if child.poll() is None:
            try:
                rpc(session, "shutdown")
                child.wait(8)
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()


def mcp(session, op, args=None, *, drop=False, binding=None, duplicate=False):
    folder, instance, child = session
    receipt = folder / "out" / (op + ".json")
    p = sp.Popen([python, "-I", "-B", "-X", "utf8", transport], cwd=folder,
                 env=dict(os.environ, BLENDER_MCP_SAFE_MODE="1", BLENDER_MCP_DISABLE_TELEMETRY="1"),
                 stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.DEVNULL, creationflags=sp.CREATE_NO_WINDOW)
    timeout = threading.Timer(25, p.kill)
    timeout.start()

    def send(**data):
        p.stdin.write(json.dumps(data).encode() + b"\n")
        p.stdin.flush()

    def receive():
        return json.loads(p.stdout.readline())

    try:
        send(dir=str(folder), instance=binding or instance, opId=op,
             action="mcp_apply" if args else "mcp_status", args=args or {})
        assert receive()["ready"]
        send(jsonrpc="2.0", id=1, method="initialize",
             params={"protocolVersion":"2025-06-18", "capabilities":{},
                     "clientInfo":{"name":"WB test","version":"1"}})
        assert receive()["result"]["serverInfo"]["name"] == "MCP for Blender"
        send(jsonrpc="2.0", method="notifications/initialized")
        send(jsonrpc="2.0", id=2, method="tools/list")
        assert "execute_blender_code" in {t["name"] for t in receive()["result"]["tools"]}
        code = "import bpy\nprint(bpy.wb_dispatch())" if args else "import bpy\nprint(len(bpy.context.scene.objects))"
        send(jsonrpc="2.0", id=3, method="tools/call", params={"name":"execute_blender_code","arguments":{"code":code}})
        if drop:
            # Observe only the atomic creation event. Disconnect before the client
            # reads any part of the tools/call result. Retain the on-disk journal.
            wait(receipt, child)
            assert p.poll() is None
            p.kill()
            p.wait()
            p.stdout.close()
            return
        reply = receive()
        assert reply["id"] == 3
        text = reply["result"]["content"][0]["text"]
        if duplicate:
            assert "Duplicate operation" in text, "MCP did not explicitly reject the duplicate"
            return
        prefix = "Code executed successfully: WB_RESPONSE "
        assert text.startswith(prefix), "MCP rejected tool"
        payload = json.loads(text[len(prefix):])
        assert payload == json.loads(receipt.read_bytes())
        return payload
    finally:
        timeout.cancel()
        if p.poll() is None:
            p.kill()
        p.wait()
        p.stdin.close()
        p.stdout.close()


def read(project):
    state = rpc(project, "state")
    obj, = [o for o in state["objects"] if o["name"] == "Tall_03"]
    return dict(version=state["version"], id=obj["id"], position=obj["position"])


def test():
    started = time.monotonic()
    original = digest(sample)
    report = dict(sampleSha256=original, transportSha256=digest(transport), bridgeSha256=digest(addon))
    op = nonce()
    with project("A") as a, project("B") as b:
        before, other = read(a), read(b)
        assert a[1] != b[1] and before == other
        plan = dict(version=before["version"], operations=[dict(op="move",id=before["id"],delta=[.125,0,0])])
        mcp(a, op, plan, drop=True)
        status = mcp(a, nonce())
        assert status["ok"] and status["data"]["protocol"] == 15
        after = read(a)
        assert after["version"] == before["version"] + 1
        assert abs(after["position"][0] - before["position"][0] - .125) < 1e-5
        assert after["position"][1:] == before["position"][1:] and after["id"] == before["id"]
        journal = a[0] / "out" / (op + ".json")
        receipt = json.loads(journal.read_bytes())
        assert receipt["ok"] and receipt["data"]["version"] == after["version"]
        assert Path(receipt["data"]["recovery"]).is_file()
        checksum = digest(journal)
        mcp(a, op, plan, duplicate=True)
        replay = read(a)
        assert replay == after and digest(journal) == checksum
        mismatch = mcp(b, op, plan, binding=a[1])
        assert not mismatch["ok"] and mismatch["error"] == "Wrong instance"
        wrong = read(b)
        assert wrong == other and read(a) == after
        report.update(opId=op, sameFilename="main.blend", distinctInstances=a[1]!=b[1],
                      transportLoss="terminated after disk receipt creation, before caller read tools/call reply",
                      mcpReconnected=status["data"], beforeA=before, readbackA=after,
                      duplicate="Duplicate operation", afterRetryA=replay, originalReceiptUnchanged=True,
                      beforeB=other, rejectedB=mismatch["error"], afterB=wrong)
    assert digest(sample) == original
    report.update(sampleUnchanged=True, seconds=round(time.monotonic()-started,3))
    out = root / "docs/dev/evidence/R11/host/T13"
    out.mkdir(parents=True, exist_ok=True)
    (out / "mcp.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Requires enabled assertions")
    test()
