# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""T12 / T24 Blender graphics, save/reopen, projection and rejection checks.

Only temporary copies of Kitchen A are used. Replays a recorded operation
through the paired local Blender MCP plugin, no model calls or credentials.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

case = Path(__file__).resolve()
sys.path.insert(0, str(case.parent))


def inside(root, mode):
    import bpy
    from compare import capture, digest
    from mathutils import Vector
    import operations
    assert bpy.app.background
    if mode == "constraint":
        cam = bpy.context.scene.camera
        limiter = cam.constraints.new("LIMIT_LOCATION")
        limiter.owner_space = 'WORLD'
        limiter.use_max_z = True
        limiter.max_z = 1.57
        assert not (root / 'limit.blend').exists()
        bpy.ops.wm.save_as_mainfile(filepath=str(root / 'limit.blend'))
        return
    assert mode == "inspect"
    report = {}
    samples = {}
    for f in sorted((root / "states").glob("*.blend")):
        read = capture(f)
        camera = bpy.context.scene.camera
        keys = [(c.data_path,c.array_index,[(tuple(p.co),tuple(p.handle_left),tuple(p.handle_right),
                                            p.interpolation) for p in c.keyframe_points])
                for c in operations.curves(camera) + operations.curves(camera.data)]
        samples[f.stem] = read['cameras']['Shot.01']
        report[f.stem] = dict(geometry=digest(read["geometry"]),lights=digest(read["lights"]),
                              materials=digest(read["materials"]),cameras=digest(read["cameras"]),
                              authored=digest(keys),constraints=[c.type for c in camera.constraints])
    a,b = samples['before'],samples['lift']
    assert len(a)==len(b)==120
    outside = [f for f in range(1,121) if not 45<=f<=75]
    assert len(outside) == 89 and all(a[f-1]==b[f-1] for f in outside)
    assert a[44] == b[44] and a[74] == b[74]
    assert all(x[1:]==y[1:] for x,y in zip(a,b))
    assert abs((b[59][0][11]-a[59][0][11]) - .25) < 1e-6
    for name in ["move-undo","failed","failed-copy","lift-undo"]:
        assert report[name] == report["before"], name
    for name in ["conflict","conflict-copy"]:
        assert report[name] == report["limits"], name
    assert "LIMIT_LOCATION" in report["limits"]["constraints"]
    assert report["moved"]["geometry"] != report["before"]["geometry"]
    result = dict(version=bpy.app.version_string, reopened=report,
                  projectionMatricesEqual=sum(x[2]==y[2] for x,y in zip(a,b)),
                  outsideEqual=len(outside),boundaryEqual=[45,75],
                  riseMetres=b[59][0][11]-a[59][0][11],
                  changedWorldMatrices=[i for i,(x,y) in enumerate(zip(a,b),1) if x[0]!=y[0]])
    (root/'verification.json').write_text(json.dumps(result, indent=2), encoding='utf8')


def execute():
    import live
    from live import rpc, root
    dst = root/'states'
    dst.mkdir()

    def native(mode):
        env = dict(os.environ,TEMP=str(root),TMP=str(root))
        subprocess.run([live.exe,'-b','--factory-startup','--disable-autoexec',
                        *([str(live.src)] if mode=='constraint' else []),
                        '--python-exit-code','7','--python',str(case),'--',str(root),mode],
                       check=True,env=env)

    def save(name):
        rpc('snapshot',dict(path=str(dst/(name+'.blend'))))

    def move_version():
        return rpc('state')['version']

    def check_frame():
        a=rpc('capture',dict(view="camera",frame=60))
        return hashlib.sha256(Path(a['path']).read_bytes()).hexdigest()

    def current():
        return rpc("path",dict(refresh=True))

    def prep():
        rpc("state")
        live.hide()
        rpc("views",dict(mode='dual'))
        rpc("seek",dict(frame=60))
        assert rpc("mcp_status")["protocol"] == 15
        return current()

    def copy_restoration(name):
        st = rpc("state")
        restoration = Path(st["recovery"])
        assert restoration.is_file() and restoration.parent == root/"recovery"
        shutil.copyfile(restoration,dst/(name+'-copy.blend'))

    # Recreate the public lift command without reading a private conversation.
    plan = [dict(op="lift",start=45,end=75,peak=60,dz=.25)]
    native("constraint")
    live.start()
    try:
        original = prep()
        save("before")
        key = "017855fb576b418fbb3f9af4da5c684e"
        rpc("select",dict(view='camera',id=key))
        v = move_version()
        before = check_frame()
        rpc("move",dict(id=key,delta=[.4,0,0],version=v))
        save("moved")
        assert before != check_frame()
        rpc("undo",dict(version=move_version()))
        save("move-undo")
        assert check_frame() == before and current() == original
        old = move_version()
        failure = rpc("mcp_apply",dict(version=old,operations=[
            dict(op='move',id=key,delta=[.4,0,0]),
            dict(op='camera',rotation=[.2,.3,.4])]),fail=True)
        assert "constraint" in failure and "Recovery" in failure
        copy_restoration("failed")
        save("failed")
        assert check_frame() == before and current() == original
        # Even after rollback the previous version cannot be silently replayed.
        expired = rpc("mcp_apply",dict(version=old,operations=plan),fail=True)
        assert "Stale project version" in expired
        rpc("mcp_apply",dict(version=move_version(),operations=plan))
        save("lift")
        assert check_frame() != before
        rpc("undo",dict(version=move_version()))
        save("lift-undo")
        assert current() == original and check_frame() == before
    finally:
        live.finish()
    live.src = root/"limit.blend"
    live.instance = str(live.uuid.uuid4())
    live.start()
    try:
        constrained = prep()
        assert "LIMIT_LOCATION" in constrained['constraints']
        save("limits")
        image = check_frame()
        conflict = rpc("mcp_apply",dict(version=move_version(),operations=plan),fail=True)
        assert "Peak was constrained" in conflict and "Recovery" in conflict
        copy_restoration("conflict")
        save("conflict")
        assert current() == constrained and image == check_frame()
    finally:
        live.finish()
    native("inspect")
    result=json.loads((root/'verification.json').read_bytes())
    result.update(failure=failure.split("Recovery ")[0], conflict=conflict.split("Recovery ")[0],
                  rejectedReplay=expired, cameraFrame60Hash=before)
    (root/'verification.json').write_text(json.dumps(result,indent=2),encoding="utf8")
    print("Verified",len(result['reopened']),"saved files. PASS")


if __name__ == '__main__':
    if '--' in sys.argv:
        sys.path.insert(0,str(case.parents[1]))
        inside(Path(sys.argv[-2]),sys.argv[-1])
    else:
        execute()
