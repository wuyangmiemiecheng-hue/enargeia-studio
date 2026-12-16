# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Graphics & IPC regression against a disposable Kitchen-A copy. No model request."""
import hashlib
import json
from pathlib import Path
import sys
import uuid
from PIL import Image, ImageChops
import live
from live import rpc, root, capture, start, finish

def state():
    return rpc("state")


def change(action, *, fail=False, **kw):
    return rpc(action, dict(version=state()["version"], **kw), fail=fail)


def find(name):
    return next((o for o in state()["objects"] if o["name"] == name), None)


def image_hash(cap):
    return hashlib.sha256(Path(cap["path"]).read_bytes()).hexdigest()


def check():
    start()
    try:
        first = state()
        assert first["camera"] == "Shot.01" and first["fps"] == 24
        assert len([o for o in first["objects"] if o["type"] == 'MESH']) == 47
        rpc("state", session="wrong", fail=True)
        rpc("views", {"mode":"dual"})
        rpc("seek", {"frame":60})
        path = rpc("path")
        assert len(path["samples"]) == 120
        assert path["keys"] == dict(position=[1, 120], rotation=[], lens=[])
        capture("scene")
        refpose = rpc("pose")
        for mode in ("orbit", "pan", "zoom"):
            rpc("navigate", dict(mode=mode, dx=50, dy=25))
            after = rpc("pose")
            assert after != refpose
            refpose = after
        rpc("navigate", dict(mode="walk", phase="start", dz=.5))
        assert rpc("pose") != refpose
        rpc("navigate", dict(mode="walk", phase="cancel"))
        restored = rpc("pose")
        assert all(abs(x-y) < 1e-5 for x,y in zip(restored['position'], refpose['position']))
        rpc("navigate", dict(mode="walk", phase="start", dz=.5))
        rpc("navigate", dict(mode="walk", phase="confirm"))
        assert rpc("pose") != restored
        assert rpc("path",dict(refresh=True)) == path
        print("Camera, lens and authored key sets verified on 120 reevaluated frames after navigation")
        rpc("navigate", dict(view="camera",mode="walk"), fail=True)
        rpc("select", dict(view="camera", x=.31, y=.45))
        assert state()["selected"]["name"] == "Tall_03"
        before = capture("camera")
        door = before["selected"]
        assert door['id'] == '017855fb576b418fbb3f9af4da5c684e'
        rpc("seek", {"frame":61})
        rpc("capture", {"view":"camera","frame":60}, fail=True)
        rpc("select", dict(view="camera", x=.43, y=.45))
        assert state()["selected"]["id"] != door['id']
        print(rpc("mcp_status"))
        key = str(uuid.uuid4())
        req = dict(version=before["version"],operations=[
            dict(op="material", id=door["id"], color=[.08,.32,.15])])
        response = rpc("mcp_apply", req, nonce=key)
        assert response == rpc("mcp_apply", req, nonce=key)
        assert Path(response['recovery']).exists()
        assert state()["frame"] == 61
        rpc("mcp_apply", req, fail=True)
        rpc("seek", {"frame":60})
        after = capture("camera")
        a,b = (Image.open(c["path"]).convert("RGB") for c in [before,after])
        bbox = ImageChops.difference(a,b).getbbox()
        print("A/B box",bbox)
        assert bbox and bbox[0] > a.width*.28 and bbox[2] < a.width*.42
        assert rpc("path") == path
        # describe() now includes the shader that this operation must change.
        # Verify all geometric / identity fields and the material contract separately.
        changed = find("Tall_03")
        mat = changed["material"]
        assert changed == {**door, "material":mat}
        assert mat != door["material"]
        assert max(abs(a-b) for a,b in zip(mat["color"], [.08,.32,.15], strict=True)) < 1e-6
        for prop in ("kind","sources","roughness","grain","positions","interpolation"):
            assert mat[prop] == door["material"][prop]
        assert mat["stops"] != door["material"]["stops"]
        assert after["version"] > before["version"]
        change("undo")
        assert find("Tall_03") == door
        restored = capture("camera")
        assert image_hash(before) == image_hash(restored)
        assert rpc("path") == path
        change("move",id=door["id"], delta=[.5,0,0])
        assert abs(find("Tall_03")["position"][0] - door["position"][0] - .5) < 1e-5
        change("undo")
        assert find("Tall_03") == door, (find("Tall_03"),door)
        change("delete", id=door["id"])
        assert not find("Tall_03")
        change("undo")
        assert find("Tall_03") == door, (find("Tall_03"),door)
        change("apply",operations=[dict(op="move",id=door["id"],delta=[.2,0,0]),
                                   dict(op="delete",id="missing")], fail=True)
        assert find("Tall_03") == door, (find("Tall_03"),door)
        change("apply",operations=[dict(op="lift",start=45,end=75,peak=60,dz=.25)])
        lifted = rpc("path")
        assert lifted["samples"][:44] == path["samples"][:44]
        assert lifted["samples"][75:] == path["samples"][75:]
        assert abs(lifted["samples"][59]["position"][2]-path["samples"][59]["position"][2]-.25)<1e-5
        change("undo")
        assert rpc("path") == path
        change("camera", duplicate="Shot.02",lens=45,width=1080,height=1920)
        s = state()
        assert (s["camera"],s["lens"],s["width"]) == ("Shot.02",45,1080)
        capture("camera")
        change("camera",name="Shot.01")
        s = state()
        assert (s["camera"],s["lens"],s["width"]) == ("Shot.01",31,960)
        change("camera",name="Shot.02")
        assert state()["height"] == 1920
        for f in range(20):
            rpc("seek",{"frame":1 if f%2 else 120})
        assert capture("scene",1)["frame"] == capture("camera",1)["frame"] == 1
        assert rpc("snapshot",{"path":str(root/"export.blend")})["dependencies"] == []
        rpc("snapshot",{"path":str(root/"export.blend")},fail=True)
        rpc("save")
        assert not state()["dirty"]
    finally:
        finish()
    start(reopen=True)
    try:
        assert state()["camera"] == "Shot.02" and find("Tall_03") == door
        rpc("views",dict(mode="dual"))
        capture("camera",1)
        capture("scene",1)
    finally:
        finish()


def empty():
    start(empty=True)
    try:
        assert not state()["objects"]
        rpc("apply",dict(version=1,operations=[
            dict(op="create", type=t,name=t,position=[i*.5,0,0],color=[.4,.5,.6],
                 rotation=[1.57,0,0],dimensions=[1,1,1])
            for i,t in enumerate(("cube","cylinder","plane","sphere","point","area","camera"))]))
        assert len(state()["objects"]) == 7
        snapshot = rpc("snapshot",{"path":str(root/"snapshot.blend")})
        assert not snapshot['dependencies']
        print("Empty scene editor resources", len(snapshot['editorResources']))
        change("camera", keys=[dict(frame=1,position=[0,-5,.1],lens=35),
                               dict(frame=48,position=[1,-4,.5],lens=45)],end=48)
        assert rpc("path")["keys"]["lens"] == [1,48]
        rpc("navigate",dict(view="scene",mode="reference"))
        pose = rpc("pose")
        assert all(abs(x-y)<1e-5 for x,y in zip(pose["position"],state()["position"]))
        rpc("views", {"mode":"dual"})
        capture("camera",1)
        rpc("save")
    finally:
        finish()


if __name__ == "__main__":
    (empty if "empty" in sys.argv else check)()
    print("PASS")
