# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exercise real bpy camera duplication, deletion and native undo in a private GUI session."""
import json
import os
from pathlib import Path
import sys
import uuid


def native():
    import bpy
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
    from bridge import Session, ops, window_region
    session = Session(*sys.argv[sys.argv.index('--') + 1:])
    ctx = bpy.context

    def run():
        session.init()
        scene = ctx.scene
        first = scene.camera
        first_id = ops.camera_id(first)
        name = first.name
        area = session.viewport.area("scene")
        with ctx.temp_override(area=area, region=window_region(area)):
            first.name = "Native.Rename"
            assert ops.camera_id(first) == first_id
            first.name = name
            bpy.ops.ed.undo_push(message="Native camera before")
            copy = first.copy()
            copy.data = first.data.copy()
            scene.collection.objects.link(copy)
            scene.camera = copy
            bpy.data.objects.remove(first, do_unlink=True)
            copy.name = name
            assert ops.camera_id(copy) == first_id
            session.sync()
            new_id = ops.camera_id(ctx.scene.camera)
            assert new_id and new_id != first_id
            bpy.ops.ed.undo_push(message="Native camera replacement")
            assert 'FINISHED' in bpy.ops.ed.undo()
            session.sync()
            undone = ops.camera_id(ctx.scene.camera)
            assert undone == first_id, ("Native undo lost camera identity", undone, first_id)
            assert 'FINISHED' in bpy.ops.ed.redo()
            session.sync()
            redone = ops.camera_id(ctx.scene.camera)
            assert redone == new_id, ("Native redo lost camera identity", redone, new_id)
            assert 'FINISHED' in bpy.ops.ed.undo()
            session.sync()
            assert ops.camera_id(ctx.scene.camera) == first_id
            assert 'FINISHED' in bpy.ops.wm.save_mainfile()
        result = dict(original=first_id, replacement=new_id, undo=undone, redo=redone)
        (session.root / "native.json").write_text(json.dumps(result))
        bpy.app.timers.register(session.poll)

    def start():
        try:
            run()
        except Exception:
            import traceback
            session.error = traceback.format_exc()
            session.abort_lens()
            bpy.app.timers.register(session.poll)
    bpy.app.timers.register(start, first_interval=.25)


if __name__ == '__main__':
    if 'bpy' in sys.modules:
        native()
    else:
        import live
        os.environ["BLENDER_USER_CONFIG"] = str(live.root)
        original = live.addon
        # The temporary bootstrap runs this file inside the new Blender only.
        (live.root / "bridge.py").write_text(
            f"import bpy, runpy; runpy.run_path({str(Path(__file__).resolve())!r}, run_name='__main__')", encoding="utf8")
        live.addon = live.root
        live.start()
        try:
            state = live.rpc("state")
            live.hide()
            result = json.loads((live.root / "native.json").read_bytes())
            assert state["cameraId"] == result["original"]
        finally:
            live.finish()
        live.instance = str(uuid.uuid4())
        live.addon = original
        live.start(reopen=True)
        try:
            result["reopen"] = live.rpc("state")["cameraId"]
            live.hide()
            assert result["reopen"] == result["original"]
        finally:
            live.finish()
        (live.root / "camera-identity.json").write_text(json.dumps(result, indent=2))
        print("PASS", live.root)
