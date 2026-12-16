# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Typed, local operations only. Never evaluate user or model supplied source."""
import math
import uuid

import bpy
from mathutils import Vector

ctx = bpy.context


def bounded(x, lo, hi):
    if type(x) not in (int, float) or not lo <= x <= hi:
        raise ValueError(f"Expected number in [{lo},{hi}]")
    return x


def vec(a, lo=-1e5, hi=1e5):
    if not isinstance(a, (list, tuple)) or len(a) != 3:
        raise ValueError("Expected three components")
    return tuple(bounded(i, lo, hi) for i in a)


def label(name):
    if not isinstance(name, str) or not name.strip() or len(name.encode()) > 63:
        raise ValueError("Name required, up to 63 bytes")
    return name


def uid(obj):
    # Never resolve a selection by object name. Preserve imported part identifiers.
    return obj.get("_wb_uid") or str(obj.get("part_id") or f"session-{obj.session_uid}")


def ensure_ids():
    for obj in ctx.scene.objects:
        if obj.is_editable and not obj.get("_wb_uid"):
            obj["_wb_uid"] = uuid.uuid4().hex if obj.type == "CAMERA" else str(obj.get("part_id") or uuid.uuid4().hex)


def target(key):
    found = [obj for obj in ctx.scene.objects if uid(obj) == key]
    if len(found) != 1 or not found[0].is_editable or found[0].library:
        raise RuntimeError("Target missing, ambiguous or linked. Attach again.")
    return found[0]


def describe(obj):
    return dict(id=uid(obj), name=obj.name, type=obj.type,
                material=material_info(obj) if obj.type == "MESH" else None,
                position=list(obj.matrix_world.translation), dimensions=list(obj.dimensions))


def selected():
    active = ctx.view_layer.objects.active
    if active and active.select_get():
        return active
    return None


def curves(owner):
    anim = owner.animation_data
    if not anim or not anim.action:
        return []
    act = anim.action
    if not hasattr(act, 'layers'):
        return list(act.fcurves)
    if not anim.action_slot:
        return []
    return [curve for layer in act.layers for strip in layer.strips
            if (bag := strip.channelbag(anim.action_slot)) for curve in bag.fcurves]


def camera_id(cam):
    if not cam or not cam.get("_wb_uid"):
        return ""
    key = uid(cam)
    return key if sum(uid(obj) == key for obj in ctx.scene.objects) == 1 else ""


def lens_lock(cam):
    if not cam:
        return "AMBIGUOUS"
    d = cam.data
    if not cam.is_editable or not d.is_editable or cam.library or d.library or d.is_property_readonly("lens"):
        return "LINKED"
    if not camera_id(cam):
        return "AMBIGUOUS"
    if d.users > 1:
        return "SHARED"
    if d.type != "PERSP":
        return "PROJECTION"
    anim = d.animation_data
    if anim and any(c.data_path == "lens" for c in anim.drivers):
        return "DRIVER"
    if any(c.data_path == "lens" for c in curves(d)):
        return "LENS_KEYS"
    if anim and anim.nla_tracks:
        return "NLA"
    return ""


def camera_info(cam):
    if cam is None:
        return dict(camera="", cameraId="", lens=0, constraints=[])
    d = cam.data
    constraints = [c.type for c in cam.constraints if not c.mute]
    if cam.parent:
        constraints.append("PARENT")
    if d.animation_data and d.animation_data.drivers:
        constraints.append("DRIVER")
    if any(c.data_path == 'lens' for c in curves(d)):
        constraints.append("LENS_KEYS")
    return dict(camera=cam.name, cameraId=camera_id(cam), lensLock=lens_lock(cam),
                position=list(cam.matrix_world.translation),
                rotation=list(cam.matrix_world.to_euler()), lens=d.lens, fov=math.degrees(d.angle),
                projection=d.type, sensor=d.sensor_width, sensorFit=d.sensor_fit,
                clipStart=d.clip_start, clipEnd=d.clip_end, shiftX=d.shift_x, shiftY=d.shift_y,
                dof=d.dof.use_dof, focusDistance=d.dof.focus_distance,
                aperture=d.dof.aperture_fstop, constraints=constraints)


def sample(scene):
    cam = scene.camera
    matrix = cam.matrix_world
    return dict(frame=scene.frame_current, position=list(matrix.translation),
                rotation=list(matrix.to_euler()), lens=cam.data.lens,
                matrix=[v for row in matrix for v in row], shift=[cam.data.shift_x, cam.data.shift_y])


def path(scene):
    cam = scene.camera
    keys = dict(position=[], rotation=[], lens=[])
    samples = []
    if cam:
        if scene.frame_end - scene.frame_start >= 20000:
            raise RuntimeError("Split paths longer than 20,000 frames into smaller shots")
        for curve in curves(cam) + curves(cam.data):
            group = {"location": "position", "rotation_euler": "rotation",
                     "rotation_quaternion": "rotation", "rotation_axis_angle": "rotation",
                     "lens": "lens"}.get(curve.data_path)
            if group and not curve.mute:
                keys[group].extend(float(p.co.x) for p in curve.keyframe_points)
        for group in keys:
            keys[group] = sorted(set(keys[group]))
        current, sub = scene.frame_current, scene.frame_subframe
        try:
            for f in range(scene.frame_start, scene.frame_end + 1):
                scene.frame_set(f)
                samples.append(sample(scene))
        finally:
            scene.frame_set(current, subframe=sub)
    return dict(samples=samples, keys=keys, **camera_info(cam))


def shader(mat):
    if not mat.use_nodes or not mat.node_tree:
        return None
    # Verify the connected shader, never an unused Principled node off to the side.
    outputs = [n for n in mat.node_tree.nodes if n.type == 'OUTPUT_MATERIAL' and n.is_active_output]
    if len(outputs) == 1 and outputs[0].inputs['Surface'].is_linked:
        node = outputs[0].inputs['Surface'].links[0].from_node
        if node.type == "BSDF_PRINCIPLED" and not node.mute:
            return node
    return None


def material_info(obj):
    mat = obj.active_material
    if not mat:
        return None
    result = dict(name=mat.name, kind="plain", color=list(mat.diffuse_color[:3]),
                  roughness=mat.roughness, grain=False)
    if not mat.use_nodes:
        return result
    node = shader(mat)
    if not node or len(obj.material_slots) > 1:
        return dict(result, kind="complex", roughness=None)
    rough = node.inputs["Roughness"]
    result["roughness"] = None if rough.is_linked else rough.default_value
    base = node.inputs["Base Color"]
    if not base.is_linked:
        return dict(result, color=list(base.default_value[:3]))
    source = base.links[0].from_node
    if source.type != "VALTORGB" or source.mute:
        return dict(result, kind="linked", sources=[source.type])
    ramp = source.color_ramp
    stops = [list(stop.color[:3]) for stop in ramp.elements]
    sources = [link.from_node.type for link in source.inputs["Fac"].links]
    return dict(result, kind="ramp", stops=stops, sources=sources,
                grain=any(t in ("TEX_NOISE", "TEX_WAVE") for t in sources),
                positions=[stop.position for stop in ramp.elements], interpolation=ramp.interpolation)


def ramp_colors(stops, color):
    luminance = [sum(x*y for x, y in zip(stop, (.2126, .7152, .0722))) for stop in stops]
    avg = sum(luminance) / len(stops)
    return [[min(1, x * (lum / avg if avg else 1)) for x in color[:3]] for lum in luminance]


def check_surface(obj, before, arg):
    actual = material_info(obj)
    def matches(a, b):
        return len(a) == len(b) and all(abs(x-y) < 1e-5 for x, y in zip(a, b))
    rough = arg.get("roughness", before["roughness"] if before else None)
    if (not actual or not matches(actual["color"], arg["color"]) or
            (rough is not None and (actual["roughness"] is None or abs(actual["roughness"]-rough) > 1e-5))):
        raise RuntimeError("Material read-back did not match color or roughness")
    if before and before["kind"] == "ramp":
        expected = ramp_colors(before["stops"], arg["color"])
        if (any(before[k] != actual.get(k) for k in ("kind", "positions", "sources", "interpolation"))
                or not all(matches(a, b) for a, b in zip(expected, actual["stops"]))):
            raise RuntimeError("Color ramp read-back mismatch")


def surface(obj, arg):
    if obj.type != 'MESH':
        raise ValueError("Material target must be a mesh")
    if obj.data.users > 1:
        obj.data = obj.data.copy()
    if len(obj.material_slots) > 1:
        raise ValueError("Specify one single-material object before editing")
    mat = obj.active_material
    mat = mat.copy() if mat else bpy.data.materials.new("Enargeia")
    color = (*vec(arg["color"], 0, 1), mat.diffuse_color[3])
    mat.diffuse_color = color
    if "roughness" in arg:
        mat.roughness = bounded(arg["roughness"], 0, 1)
    if mat.use_nodes:
        node = shader(mat)
        if not node:
            raise ValueError("Complex material needs a manual node edit")
        socket = node.inputs["Base Color"]
        if socket.is_linked:
            source = socket.links[0].from_node
            if source.type != 'VALTORGB' or source.mute or socket.links[0].from_socket.name != 'Color':
                raise ValueError("Complex material needs a manual node edit")
            # Preserve grain contrast and interpolation in the isolated copy.
            stops = source.color_ramp.elements
            for stop, rgb in zip(stops, ramp_colors([s.color for s in stops], color)):
                stop.color = (*rgb, stop.color[3])
        else:
            socket.default_value = color
        if "roughness" in arg:
            if node.inputs["Roughness"].is_linked:
                raise ValueError("Roughness controlled by linked nodes")
            node.inputs["Roughness"].default_value = mat.roughness
    if obj.material_slots:
        obj.active_material = mat
    else:
        obj.data.materials.append(mat)


def create(arg):
    kind, name = arg["type"], label(arg['name'])
    position = vec(arg["position"])
    rotation = vec(arg.get("rotation", [0, 0, 0]))
    if kind in ('cube', 'plane', 'sphere', 'cylinder'):
        fn = dict(cube=bpy.ops.mesh.primitive_cube_add, plane=bpy.ops.mesh.primitive_plane_add,
                  sphere=bpy.ops.mesh.primitive_uv_sphere_add, cylinder=bpy.ops.mesh.primitive_cylinder_add)[kind]
        fn(location=position)
        obj = ctx.active_object
        obj.name = name
        if "dimensions" in arg:
            obj.dimensions = vec(arg["dimensions"], 0, 10000)
        if "color" in arg:
            surface(obj, arg)
    elif kind in ('area', 'point', 'camera'):
        if kind == "camera":
            data = bpy.data.cameras.new(name)
            data.lens = bounded(arg.get("lens", 50), 1, 5000)
        else:
            data = bpy.data.lights.new(name, kind.upper())
            data.energy = bounded(arg.get("energy", 100), 0, 1e7)
            if "color" in arg:
                data.color = vec(arg["color"], 0, 1)
            if kind == "area":
                data.size = bounded(arg.get("size", 1), .01, 1000)
        obj = bpy.data.objects.new(name, data)
        ctx.scene.collection.objects.link(obj)
        obj.location = position
        if kind == "camera":
            ctx.scene.camera = obj
    else:
        raise ValueError(f"Unsupported object: {kind}")
    obj.rotation_euler = rotation
    obj["_wb_uid"] = uuid.uuid4().hex
    ctx.view_layer.update()
    return obj


def set_pose(cam, arg, frame=None):
    for key, attr in [("position", "location"), ("rotation", "rotation_euler"), ("lens", "lens")]:
        if key not in arg:
            continue
        owner = cam.data if attr == "lens" else cam
        if owner == cam and (cam.parent or (key == "rotation" and cam.constraints)):
            raise RuntimeError("Transform controlled by parent or constraint")
        if owner.animation_data and any(c.data_path == attr for c in owner.animation_data.drivers):
            raise RuntimeError(f"{key} controlled by driver")
        if frame is None and any(c.data_path == attr for c in curves(owner)):
            raise RuntimeError(f"{key} is animated. Specify keyframes.")
        value = bounded(arg[key], 1, 5000) if attr == "lens" else vec(arg[key])
        if key == "rotation" and cam.rotation_mode != "XYZ":
            raise RuntimeError("Camera uses a different rotation mode")
        setattr(owner, attr, value)
        if frame is not None:
            if not owner.keyframe_insert(data_path=attr, frame=int(bounded(frame, 0, 1048574))):
                raise RuntimeError(f"Cannot key {attr}")


def shot_settings(scene):
    r = scene.render
    return [r.resolution_x, r.resolution_y, scene.frame_start, scene.frame_end,
            r.fps, round(r.fps_base * 1000000)]


def init_shots():
    # An imported inactive camera without a preset starts with the opening
    # scene settings, even after the user edits the active shot.
    for cam in ctx.scene.objects:
        if cam.type == "CAMERA" and cam.is_editable and not cam.get("_wb_shot"):
            cam["_wb_shot"] = shot_settings(ctx.scene)


def switch(cam):
    scene, r = ctx.scene, ctx.scene.render
    old = scene.camera
    if old == cam:
        return
    if old and old.is_editable:
        old["_wb_shot"] = shot_settings(scene)
    scene.camera = cam
    if cam.get("_wb_shot"):
        w, h, start, end, fps, base = cam["_wb_shot"]
        r.resolution_x, r.resolution_y = w, h
        scene.frame_start, scene.frame_end = start, end
        r.fps, r.fps_base = fps, base / 1000000


def camera(arg, viewport):
    scene, r = ctx.scene, ctx.scene.render
    if arg.get('name'):
        cam = scene.objects.get(arg['name'])
        if not cam or cam.type != 'CAMERA':
            raise RuntimeError("Camera does not exist")
        switch(cam)
    if arg.get("create"):
        old = scene.camera
        cam = create(dict(type="camera", name=arg["create"], **viewport.pose()))
        scene.camera = old
        switch(cam)
    cam = scene.camera
    if not cam:
        raise RuntimeError("No active camera")
    if target(uid(cam)) != cam:
        raise RuntimeError("Ambiguous camera")
    if arg.get("duplicate"):
        clone = cam.copy()
        clone.data = cam.data.copy()
        clone["_wb_uid"] = uuid.uuid4().hex
        clone["_wb_shot"] = shot_settings(scene)
        clone.name = label(arg["duplicate"])
        scene.collection.objects.link(clone)
        for owner in (clone, clone.data):
            if owner.animation_data and owner.animation_data.action:
                owner.animation_data.action = owner.animation_data.action.copy()
        switch(clone)
        cam = clone
    if 'rename' in arg:
        name = label(arg["rename"])
        if scene.objects.get(name) not in (None, cam):
            raise ValueError("Camera name already in use")
        cam.name = name
    d = cam.data
    if d.users > 1 and set(arg).intersection({"lens", "sensor", "keys", "projection",
                                              "clipStart", "clipEnd", "dof", "aperture",
                                              "shiftX", "shiftY", "focusDistance"}):
        raise RuntimeError("Shared camera data. Duplicate this shot first.")
    if 'projection' in arg:
        if arg['projection'] not in ('ORTHO', 'PERSP', 'PANO'):
            raise ValueError('Unknown projection')
        d.type = arg['projection']
    for key, owner, attr, lo, hi in (
        ('width', r, 'resolution_x', 4, 65536), ('height', r, 'resolution_y', 4, 65536),
        ('start', scene, 'frame_start', 0, 1048574), ('end', scene, 'frame_end', 0, 1048574),
        ('sensor', d, 'sensor_width', 1, 1000), ('clipStart', d, 'clip_start', .0001, 10000),
        ('clipEnd', d, 'clip_end', .001, 1e7), ('shiftX', d, 'shift_x', -10, 10),
        ('shiftY', d, 'shift_y', -10, 10), ('aperture', d.dof, 'aperture_fstop', .1, 128),
        ('focusDistance', d.dof, 'focus_distance', 0, 1e5)
    ):
        if key in arg:
            value = bounded(arg[key], lo, hi)
            setattr(owner, attr, int(value) if isinstance(getattr(owner, attr), int) else value)
    if 'dof' in arg:
        d.dof.use_dof = bool(arg['dof'])
    if 'fps' in arg:
        fps = bounded(arg['fps'], 1, 240)
        r.fps, r.fps_base = round(fps), round(fps) / fps
    if d.clip_start >= d.clip_end or arg.get('start', scene.frame_start) > arg.get('end', scene.frame_end):
        raise ValueError("Invalid range")
    set_pose(cam, arg)
    for key in arg.get("keys", []):
        set_pose(cam, key, key['frame'])
    scene.frame_set(min(scene.frame_end, max(scene.frame_start, scene.frame_current)))
    return describe(cam)


def lift(arg):
    """Bake the evaluated local Z channel. Reject if *any* exterior frame changes."""
    scene = ctx.scene
    cam = scene.camera
    a, b, peak = (int(arg[key]) for key in ('start', 'end', 'peak'))
    dz = bounded(arg["dz"], -100, 100)
    if not cam or cam.parent or not scene.frame_start <= a < peak < b <= scene.frame_end:
        raise ValueError("Expected unparented camera and an interior frame")
    if cam.animation_data and (cam.animation_data.drivers or cam.animation_data.nla_tracks or
                               (cam.animation_data.action and cam.animation_data.action.users > 1)):
        raise RuntimeError("Driver, NLA or shared action requires isolation")
    before = path(scene)["samples"]
    for p in before:
        f = p["frame"]
        t = (f-a)/(peak-a) if f <= peak else (b-f)/(b-peak)
        amount = (1-math.cos(max(0, t)*math.pi)) * dz / 2
        cam.location.z = p["position"][2] + amount
        cam.keyframe_insert(data_path="location", frame=f, index=2)
    scene.frame_set(scene.frame_current)
    after = path(scene)["samples"]
    for old, new in zip(before, after):
        f = old["frame"]
        if f <= a or f >= b:
            if (any(abs(x-y) > 1e-6 for x, y in zip(old["matrix"], new["matrix"]))
                    or old["lens"] != new["lens"] or old["shift"] != new["shift"]):
                raise RuntimeError(f"Outside shot changed at {f}")
        if f == peak and abs(new["position"][2]-old["position"][2]-dz) > 1e-5:
            raise RuntimeError("Peak was constrained")
    return describe(cam)


def apply(operations, viewport):
    if not isinstance(operations, list) or not 1 <= len(operations) <= 2000:
        raise ValueError("Expected 1–2000 operations")
    results = []
    material_ids = {op['id'] for op in operations if op['op'] == 'material'}
    deleted = {op['id'] for op in operations if op['op'] == 'delete'}
    def others():
        return {o.session_uid: (tuple(s.material.session_uid if s.material else 0 for s in o.material_slots),
                                material_info(o)) for o in ctx.scene.objects
                if o.type == "MESH" and uid(o) not in material_ids | deleted}
    baseline = others() if material_ids else {}
    edits = []
    for op in operations:
        kind = op["op"]
        if kind == "create":
            result = describe(create(op))
        elif kind == "camera":
            result = camera(op, viewport)
        elif kind == "lift":
            result = lift(op)
        else:
            obj = target(op["id"])
            result = describe(obj)
            if kind == "move":
                if obj.constraints or curves(obj) or obj.children:
                    raise RuntimeError("Animated, constrained or parent object requires review")
                mat = obj.matrix_world.copy()
                mat.translation += Vector(vec(op["delta"]))
                obj.matrix_world = mat
            elif kind == "delete":
                if obj.children or obj.type == "CAMERA" or len(obj.users_scene) > 1:
                    raise RuntimeError("Shared object or camera requires explicit native review")
                bpy.data.objects.remove(obj, do_unlink=True)
            elif kind == "material":
                before = result["material"]
                surface(obj, op)
                ctx.view_layer.update()
                check_surface(obj, before, op)
                result = dict(describe(obj), beforeMaterial=before)
                edits.append((op, before, len(results)))
            else:
                raise ValueError(f"Unsupported operation: {kind}")
        results.append(dict(op=kind, **result))
    ctx.view_layer.update()
    if edits:
        remaining = others()
        if any(remaining.get(key) != value for key, value in baseline.items()):
            raise RuntimeError("An unrelated object's material changed")
        for op, before, index in edits:
            obj = target(op["id"])
            check_surface(obj, before, op)
            results[index].update(describe(obj), verified=True, unchangedOthers=True)
    return results
