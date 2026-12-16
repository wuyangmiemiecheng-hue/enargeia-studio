"""Opt-in Codex project protocol probe. No login, turn/start or existing history."""
from contextlib import contextmanager
from pathlib import Path
import json
import os
import subprocess
import threading
import uuid


@contextmanager
def server(home, cwd):
    env=dict(os.environ, CODEX_HOME=str(home), CODEX_DISABLE_UPDATE_CHECK="1")
    for key in ("OPENAI_API_KEY", "CODEX_API_KEY"):
        env.pop(key, None)
    proc = subprocess.Popen(
        ["codex", "app-server", "--stdio", "--disable", "plugins",
         "--disable", "hooks", "--disable", "apps"],
        env=env,
        cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    timer = threading.Timer(30, proc.kill)
    timer.start()
    seq = 0

    def call(method, **params):
        nonlocal seq
        if method not in {"initialize", "project/create", "project/read", "thread/list",
                          "thread/start", "thread/read", "thread/resume"}:
            raise ValueError("Unexpected protocol method")
        seq += 1
        proc.stdin.write((json.dumps(dict(id=seq, method=method, params=params))+"\n").encode())
        proc.stdin.flush()
        while True:
            line = proc.stdout.readline()
            if not line:
                raise RuntimeError("Local server ended")
            value = json.loads(line)
            if value.get("id") != seq:
                continue
            if "error" in value:
                return {"errorCode": value["error"]["code"]}
            return value["result"]

    try:
        call("initialize", clientInfo={"name":"workbench_probe","version":"1"},
             capabilities={"experimentalApi":True})
        proc.stdin.write(b'{"method":"initialized"}\n')
        yield call
    finally:
        timer.cancel()
        if proc.poll() is None:
            proc.kill()
        proc.wait()


def test_project():
    root = Path(__file__).resolve().parents[3]
    home = root / "tmp" / ("R10-probe-"+str(uuid.uuid4()))
    project = home / "projects" / "111"
    other = home / "second" / "111"
    project.mkdir(parents=True)
    other.mkdir(parents=True)
    params = dict(idempotencyKey="a"*64, name="111", roots=[dict(path=str(project))])
    with server(home, project) as call:
        remote = call("project/create", **params)["project"]
        another = call("project/create", idempotencyKey="b"*64, name="111", roots=[dict(path=str(other))])["project"]
        assert remote["id"] != another["id"]
        start = call("thread/start", cwd=str(project), projectId=remote["id"], sandbox="read-only",
                     environments=[], ephemeral=False, approvalPolicy="on-request")
        t = start["thread"]
        assert t["projectId"] == remote["id"] and Path(t["cwd"]) == project
        listed = call("thread/list", sourceKinds=["appServer","vscode"], includedThreadIds=[t["id"]],
                      cwd=str(project), currentAccountOnly=True)
    with server(home, project) as call:
        again = call("project/create", **params)["project"]
        assert again["id"] == remote["id"]
        read = call("project/read", projectId=again["id"])["project"]
        assert Path(read["roots"][0]["path"]) == project
        empty = call("thread/read", threadId=t["id"], includeTurns=False)
        resumed = call("thread/resume", threadId=t["id"], sandbox="read-only",
                       approvalPolicy="on-request", excludeTurns=True)
        after = call("thread/list", sourceKinds=["appServer","vscode"],
                    cwd=str(project), currentAccountOnly=True)
        assert "errorCode" in empty and "errorCode" in resumed
        assert not listed["data"] and not after["data"]
    print(json.dumps(dict(sameNameSeparated=True, projectAfterRestart=True, rootVerified=True,
                          source=t["source"], beforeFirstTurnRows=len(listed["data"]),
                          emptyThreadReadError=empty["errorCode"],
                          emptyThreadResumeError=resumed["errorCode"],
                          afterFailedResumeRows=len(after["data"]), turnsSent=0)))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    test_project()
