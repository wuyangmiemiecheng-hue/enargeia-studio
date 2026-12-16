# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Standalone hidden graphical Blender regression. Uses only generated work copies."""
import hashlib
import json
import mmap
import os
from pathlib import Path
import struct
import time
import uuid

from PIL import Image
import live
from live import root, rpc


def digest(pixels):
    return hashlib.sha256(pixels).hexdigest()


def pixels_after(generation, previous):
    header = struct.Struct("<IIIi4sI48s256s8sII48s256s")
    end = time.monotonic() + 5
    with mmap.mmap(-1, 64*1024*1024, tagname=f"Local\\WB.{root.name}.camera", access=mmap.ACCESS_READ) as m:
        while time.monotonic() < end:
            gen, w, h, frame, magic, version, owner, name, view, epoch, request, project, cam = header.unpack_from(m)
            if gen > generation:
                data = m[header.size:header.size+w*h*4]
                if struct.unpack_from("<I", m)[0] != gen:
                    continue
                assert magic == b'WB03' and frame == 60 and version == state['version']
                assert owner.rstrip(b'\0').decode() == live.instance
                assert name.rstrip(b'\0').decode() == state['camera']
                assert view.rstrip(b'\0') == b'camera'
                assert (epoch, request) == (7, 13)
                assert cam.rstrip(b'\0').decode() == state['cameraId']
                if digest(data) != previous:
                    return gen, Image.frombytes("RGBA", (w, h), data)
            time.sleep(.004)
    raise AssertionError("No changed live camera pixels")


def begin(s):
    args = dict(gesture=str(uuid.uuid4()), cameraId=s['cameraId'], version=s['version'])
    assert rpc("lens_begin", args)["lens"] == s['lens']
    return args


def capture():
    result = rpc("capture", dict(view="camera", frame=60))
    image = Image.open(result["path"])
    assert list(image.size) == result["previewSize"]
    assert result["colorProfile"]["view_transform"] == result["colorManagement"]
    assert result["previewQuality"]["shading"] == result["shading"]
    return result, digest(image.tobytes())


def check_lens():
    assert not state["lensLock"] and state["lens"] == 31 and state["cameraId"]
    assert state["renderRisks"] == []
    rpc("views", dict(mode="camera"))
    ticket = dict(epoch=7, request=13, camera=state["camera"], cameraId=state["cameraId"],
                  mode="camera", version=state["version"], instance=live.instance, project=root.name)
    rpc("seek", dict(frame=60, ticket=ticket))
    initial, original = capture()
    frame, previous = initial["generation"], original
    report["original"] = original
    report["previews"] = []
    arg = begin(state)
    rpc("lens_preview", dict(arg, cameraId="other", lens=46), fail=True)
    rpc("lens_preview", dict(arg, gesture="other", lens=46), fail=True)
    rpc("lens_preview", dict(arg, version=state["version"]+1, lens=46), fail=True)
    rpc("lens_preview", dict(arg, lens=0), fail=True)
    rpc("save", fail=True)
    rpc("camera", dict(version=state["version"], rename="blocked"), fail=True)
    rpc("capture", dict(view="camera", frame=60), fail=True)
    for mm in (39, 48, 57, 42, 64):
        start = time.monotonic()
        result = rpc("lens_preview", dict(arg, lens=mm))
        frame, image = pixels_after(frame, previous)
        previous = digest(image.tobytes())
        assert result["lens"] == mm and result["version"] == state["version"]
        report["previews"].append(dict(mm=mm, frame=60, generation=frame, pixels=previous,
                                       ms=round((time.monotonic()-start)*1000, 2)))
        image.save(root / f"preview-{mm}.png")
        assert not list((root / "recovery").glob("*.blend"))
    assert len(set(e['pixels'] for e in report["previews"])) == 5
    key = str(uuid.uuid4())
    applied = rpc("lens_commit", dict(arg, lens=64), nonce=key)
    assert rpc("lens_commit", dict(arg, lens=64), nonce=key) == applied
    assert applied["version"] == state["version"]+1 and applied["lens"] == 64
    assert len(list((root / "recovery").glob("*.blend"))) == 1
    assert capture()[1] == previous
    rpc("undo", dict(version=applied["version"]))
    current = rpc("state")
    assert current["lens"] == 31 and capture()[1] == original
    report["undo"] = current["lens"]
    for action in ["lens_cancel", "lens_commit", "lens_clear"]:
        count = len(list((root / "recovery").glob("*.blend")))
        arg = begin(current)
        rpc("lens_preview", dict(arg, lens=72))
        rpc(action, dict(arg, lens=31) if action == "lens_commit" else arg)
        after = rpc("state")
        assert after["lens"] == 31 and not after["lensBusy"] and after["version"] == current["version"]
        assert capture()[1] == original
        assert len(list((root / "recovery").glob("*.blend"))) == count
    report["cancelAndNoChange"] = True


def check_material():
    before = rpc("state")
    obj = next(o for o in before["objects"] if o["name"] == "Tall_02")
    rpc("select", dict(id=obj["id"]))
    cap, pixels = capture()
    assert cap["selected"]["id"] == obj["id"]
    change = dict(op="material", id=obj["id"], color=[.12, .052, .02])
    receipt = rpc("apply", dict(version=before["version"], operations=[change]))["changes"][0]
    after = rpc("state")
    assert after["selected"]["material"] == receipt["material"]
    assert receipt["verified"] and receipt["unchangedOthers"]
    assert receipt["beforeMaterial"] == obj["material"]
    assert receipt["material"]["grain"] and receipt["material"]["sources"] == ["TEX_NOISE"]
    assert receipt["material"]["stops"] != obj["material"]["stops"]
    assert receipt["material"]["roughness"] == obj["material"]["roughness"]
    def rest(s):
        return [o for o in s["objects"] if o["id"] != obj["id"]]
    assert rest(after) == rest(before)
    new, pixels2 = capture()
    assert cap["pose"] == new["pose"] and pixels != pixels2
    report["material"] = dict(change=receipt, unchanged=len(rest(after)), before=pixels, after=pixels2)
    rpc("undo", dict(version=after["version"]))
    assert rpc("state")["objects"] == before["objects"]
    assert capture()[1] == pixels


def check_shots():
    def write(**kwargs):
        rpc("camera", dict(version=rpc("state")["version"], **kwargs))
        return rpc("state")
    a = write(rename="Test.01")
    assert a["cameraId"] == state["cameraId"]
    b = write(duplicate=state["camera"], width=1080, height=1920, start=12, end=89, fps=30)
    assert b["cameraId"] != a["cameraId"]
    def shot(s):
        return {key:s[key] for key in ("camera","cameraId","width","height","start","end","fps","lens")}
    assert shot(write(name=a["camera"])) == shot(a)
    assert shot(write(name=b["camera"])) == shot(b)
    snap = dict(camera=b["camera"], cameraId=b["cameraId"], version=rpc("state")["version"],
                path=str(root / "bound.blend"))
    for key, value in [("camera", a["camera"]), ("cameraId", a["cameraId"]), ("version", 0)]:
        rpc("snapshot", dict(snap, **{key:value}), fail=True)
        assert not Path(snap["path"]).exists()
    info = rpc("snapshot", snap)
    assert info["cameraId"] == b["cameraId"] and info["renderRisks"] == []
    locked = write(keys=[dict(frame=12, lens=39), dict(frame=89, lens=51)])
    assert locked["lensLock"] == "LENS_KEYS"
    rpc("lens_begin", dict(version=locked["version"], gesture="locked", cameraId=locked["cameraId"]), fail=True)
    report["shots"] = [shot(a), shot(b)]
    rpc("save")


if __name__ == "__main__":
    os.environ["BLENDER_USER_CONFIG"] = str(root)
    os.environ.pop("WB_FRAMEBUS", None)
    report = {}
    live.start()
    try:
        state = rpc("state")
        live.hide()
        check_lens()
        check_material()
        check_shots()
    finally:
        live.finish()
    live.instance = str(uuid.uuid4())
    live.start(reopen=True)
    try:
        active = rpc("state")
        live.hide()
        assert active["cameraId"] == report["shots"][1]["cameraId"]
        rpc("camera", dict(version=active["version"], name=report["shots"][0]["camera"]))
        assert rpc("state")["cameraId"] == state["cameraId"]
        report["reopened"] = True
    finally:
        live.finish()
    (root / "lens-observed.json").write_text(json.dumps(report, indent=2), encoding="utf8")
    print("PASS", root)
