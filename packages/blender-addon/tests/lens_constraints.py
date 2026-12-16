# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run only in Blender -b --factory-startup --disable-autoexec --python-exit-code 7."""
import json
from pathlib import Path
import sys
import tempfile

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bridge import Session, render_risks
import operations as ops


if __name__ == "__main__":
    assert bpy.app.background and not bpy.data.filepath and not bpy.app.autoexec_fail
    ctx = bpy.context
    scene = ctx.scene
    cam = scene.camera
    assert cam and cam.data.type == 'PERSP' and len(scene.objects) == 3
    root = Path(tempfile.mkdtemp(prefix="wb-focus-"))
    ctx.preferences.filepaths.temporary_directory = str(root)
    ops.ensure_ids()
    first = ops.camera_id(cam)
    assert first and not ops.lens_lock(cam)
    file = root / "camera.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(file))
    session = Session(root, 'native-constraints', file)
    assert session.bound()
    session.bind_cameras()
    # This runs on Blender's actual camera. Simulate an external native edit
    # between the start of a gesture and the user's request to cancel it.
    session.focus("lens_begin", dict(version=1, gesture="first", cameraId=first), "first")
    cam.data.lens = 53
    session.abort_lens()
    assert cam.data.lens == 53
    data = cam.data
    data.type = 'ORTHO'
    assert ops.lens_lock(cam) == "PROJECTION"
    data.type = 'PERSP'
    data.driver_add("lens").driver.expression = "42"
    assert ops.lens_lock(cam) == "DRIVER"
    data.driver_remove("lens")
    track = data.animation_data_create().nla_tracks.new()
    assert ops.lens_lock(cam) == "NLA"
    data.animation_data.nla_tracks.remove(track)
    assert not ops.lens_lock(cam)
    cam.name = "Camera.Renamed"
    assert ops.camera_id(cam) == first
    copy = cam.copy()
    scene.collection.objects.link(copy)
    assert not ops.camera_id(copy) and not ops.camera_id(cam)
    del copy["_wb_uid"]
    copy.name = "Camera"
    ops.ensure_ids()
    assert ops.camera_id(copy) and ops.camera_id(copy) != first
    assert ops.lens_lock(cam) == "SHARED"
    copy.data = data.copy()
    assert not ops.lens_lock(cam)
    assert render_risks(scene) == []
    marker = scene.timeline_markers.new("Test")
    marker.camera = copy
    scene.render.image_settings.color_depth = '16'
    scene.render.use_border = True
    scene.render.use_multiview = True
    scene.compositing_node_group = bpy.data.node_groups.new('Test Composite', 'CompositorNodeTree')
    scene.sequence_editor_create().strips.new_effect(
        name="Solid", type='COLOR', channel=1, frame_start=1, length=20)
    risks = render_risks(scene)
    assert risks == ['compositor', 'sequencer', 'markers', 'high-bit-depth', 'multiview', 'border'], risks
    cube = scene.objects.get("Cube")
    cube.data.materials.clear()
    cmd = dict(op="material", id=ops.uid(cube), color=[.12,.03,.01], roughness=.32)
    result = ops.apply([cmd], None)[0]
    assert result["verified"] and result["unchangedOthers"] and result["material"]["kind"] == "plain"
    assert not result["material"]["grain"] and abs(result["material"]["roughness"] - .32) < 1e-5
    replacement = cam.copy()
    replacement.data = cam.data.copy()
    scene.collection.objects.link(replacement)
    bpy.data.objects.remove(cam, do_unlink=True)
    replacement.name = "Camera.Renamed"
    scene.camera = replacement
    assert ops.camera_id(replacement) == first
    session.bind_cameras()
    assert ops.camera_id(replacement) != first
    print(json.dumps(dict(blender=bpy.app.version_string, conflictRetained=53, sameNameAfterDelete=True,
                          locked=["PROJECTION","DRIVER","NLA","SHARED"], cameraRename=True,
                          duplicateBlocked=True, material=result["material"], risks=risks)))
