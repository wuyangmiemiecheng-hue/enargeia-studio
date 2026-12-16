# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Enargeia session entry point, launched with --factory-startup --disable-autoexec.

This is *not* an arbitrary code endpoint. Input and results are per-instance,
named by opId, atomically exchanged on disk, processed on Blender's UI thread.
"""
import json
import ctypes
import os
from pathlib import Path
import re
import sys
import time
import traceback
import uuid

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
import operations as ops
from viewport import Viewports, atomic, png, window_region

ctx = bpy.context
WRITES = {"apply", "mcp_apply", "move", "delete", "camera", "undo", "lens_commit"}
ALLOWED = re.compile(r"[A-Za-z0-9_-]{1,100}")


def watch_host():
    """Recover the paired native window when the controlling desktop host exits.

    The monitored process handle pins the original host identity even if its
    PID is reused. No other process's windows or files are ever changed.
    """
    pid = os.getenv("WB_HOST_PID", "")
    if not pid.isdecimal() or not 0 < int(pid) < 2**32 or os.name != "nt":
        return
    kernel = ctypes.WinDLL('kernel32', use_last_error=True)
    user = ctypes.WinDLL('user32', use_last_error=True)
    handle = ctypes.c_void_p
    kernel.OpenProcess.restype = handle
    kernel.OpenProcess.argtypes = (ctypes.c_uint, ctypes.c_int, ctypes.c_uint)
    kernel.WaitForSingleObject.argtypes = (handle, ctypes.c_uint)
    kernel.CloseHandle.argtypes = (handle,)
    host = kernel.OpenProcess(0x00100000, False, int(pid))  # SYNCHRONIZE
    if not host:
        return
    user.GetWindowThreadProcessId.argtypes = (handle, ctypes.POINTER(ctypes.c_uint))
    user.GetClassNameW.argtypes = (handle, ctypes.c_wchar_p, ctypes.c_int)
    user.IsWindowVisible.argtypes = (handle,)
    user.ShowWindowAsync.argtypes = (handle, ctypes.c_int)

    @ctypes.WINFUNCTYPE(ctypes.c_int, handle, handle)
    def reveal(window, data):
        owner = ctypes.c_uint()
        user.GetWindowThreadProcessId(window, ctypes.byref(owner))
        if owner.value == os.getpid() and not user.IsWindowVisible(window):
            cls = ctypes.create_unicode_buffer(160)
            user.GetClassNameW(window, cls, 160)
            if cls.value == "GHOST_WindowClass" or "blender" in cls.value.lower():
                user.ShowWindowAsync(window, 4)  # SW_SHOWNOACTIVATE
        return True

    def poll():
        result = kernel.WaitForSingleObject(host, 0)
        if result == 258:  # WAIT_TIMEOUT
            return .5
        kernel.CloseHandle(host)
        if result == 0:
            session.abort_lens()
            user.EnumWindows(reveal, 0)
        return None

    bpy.app.timers.register(poll, first_interval=.5, persistent=True)


def save_copy(path):
    if not path.is_absolute() or path.suffix.lower() != ".blend" or path.exists():
        raise ValueError("Snapshot requires an unused absolute .blend path")
    result = bpy.ops.wm.save_as_mainfile(filepath=str(path), copy=True, relative_remap=True,
                                         check_existing=True)
    if 'FINISHED' not in result or not path.is_file() or path.stat().st_size < 100:
        raise RuntimeError("Could not create recovery file")


def dependencies():
    """Blender 5.2's default grease-pencil brush path is editor-only.

    Keep all user assets (including missing files) and any explicitly linked
    library in the render manifest. Do not ignore arbitrary paths by basename.
    """
    deps = set(bpy.utils.blend_paths(absolute=True, packed=False))
    bundled = bpy.utils.system_resource("DATAFILES", path="assets/brushes")
    editor = set()
    if bundled:
        brush = Path(bundled) / "essentials_brushes-gp_draw.blend"
        linked = {Path(bpy.path.abspath(lib.filepath)) for lib in bpy.data.libraries}
        if brush.is_file() and brush not in linked:
            editor = {entry for entry in deps if Path(entry) == brush}
    return dict(dependencies=sorted(deps-editor), editorResources=sorted(editor))


def fingerprint():
    # Compare the persisted identity and authored values, not the selection,
    # frame number, object label or orbit camera. Refresh after internal seeking.
    scene = ctx.scene
    return hash((scene.session_uid, scene.camera.session_uid if scene.camera else None,
                 scene.frame_start, scene.frame_end, scene.render.resolution_x,
                 scene.render.resolution_y, scene.render.fps, scene.render.fps_base,
                 scene.render.engine, scene.view_settings.view_transform,
                 scene.view_settings.look, scene.view_settings.exposure,
                 tuple((ops.uid(o), o.session_uid, o.data.session_uid if o.data else 0,
                        tuple(o.location), tuple(o.rotation_euler), tuple(o.scale),
                        (o.data.lens, o.data.type, o.data.sensor_width, o.data.shift_x,
                         o.data.shift_y) if o.type == 'CAMERA' else None,
                        (o.data.energy,tuple(o.data.color)) if o.type == 'LIGHT' else None,
                        len(o.data.vertices) if o.type == "MESH" else None,
                        tuple((s.material.session_uid, tuple(s.material.diffuse_color),
                               s.material.roughness, s.material.metallic)
                              for s in o.material_slots if s.material))
                       for o in scene.objects)))


def labels():
    # A rename deserves a save prompt but does not invalidate a frozen target.
    return tuple((o.session_uid, o.name) for o in ctx.scene.objects)


def render_risks(scene):
    r, editor = scene.render, scene.sequence_editor
    compositor = getattr(scene, "compositing_node_group", None) or getattr(scene, "node_tree", None)
    risks = []
    if r.use_compositing and compositor:
        risks.append("compositor")
    if r.use_sequencer and editor and (getattr(editor, "strips", None) or getattr(editor, "sequences", None)):
        risks.append("sequencer")
    if any(marker.camera for marker in scene.timeline_markers):
        risks.append("markers")
    if int(r.image_settings.color_depth) > 8:
        risks.append("high-bit-depth")
    if r.use_multiview:
        risks.append("multiview")
    if r.use_border:
        risks.append("border")
    return risks


class Session:
    def __init__(self, directory, instance, filename, source=None):
        self.root = Path(directory).resolve()
        # Blender's embedded interpreter can hit Win32 MAX_PATH opening
        # <session>/in/<uuid>.json. Use the extended form only for filesystem
        # calls. Keep Blender paths, UUIDs, transport and public responses intact.
        self.ipc = self.root
        if os.name == "nt" and len(self.root.drive) == 2 and len(str(self.root).encode("utf-16-le")) > 410:
            self.ipc = Path("\\\\?\\" + str(self.root))
        self.instance = instance
        self.file = Path(filename).resolve()
        self.source = Path(source).resolve() if source else None
        self.version = 1
        self.saved = 1
        self.pending = None
        self.answers = {}
        self.viewport = None
        self.error = None
        self.quit = False
        self.recovery = None
        self.signature = None
        self.path_cache = None
        self.navigated = False
        self.last_activity = 0
        self.lens = None
        self.camera_owners = {}
        self.saved_names = ()
        self.native_edits = False

    def bound(self):
        return bool(bpy.data.filepath and Path(bpy.data.filepath) == self.file)

    def identity(self):
        camera = ctx.scene.camera
        return self.instance, self.version, camera.name if camera else ''

    def init(self):
        prefs = ctx.preferences
        prefs.filepaths.temporary_directory = str(self.root)
        prefs.filepaths.use_auto_save_temporary_files = False
        prefs.view.smooth_view = 0
        prefs.edit.use_global_undo = True
        if not bpy.data.filepath:
            if self.file.exists():
                raise RuntimeError("Blender failed to load the project")
            for obj in list(ctx.scene.objects):
                bpy.data.objects.remove(obj, do_unlink=True)
            if 'FINISHED' not in bpy.ops.wm.save_as_mainfile(filepath=str(self.file)):
                raise RuntimeError("New project creation failed")
        if not self.bound():
            raise RuntimeError("Project binding mismatch")
        if self.source and self.source != self.file:
            self.remap(self.source)
        self.version = max(1, int(ctx.scene.get("_wb_version", 1)))
        self.saved = self.version
        self.navigated = bool(ctx.scene.get("_wb_navigated"))
        ops.ensure_ids()
        ops.init_shots()
        self.bind_cameras()
        self.viewport = Viewports(self.root, self.bound, self.identity)
        self.signature = fingerprint()
        self.saved_names = labels()
        bpy.ops.ed.undo_push(message="Enargeia session")
        self.undo_version = None
        # Watch changes to authored data that may not move the object's origin,
        # e.g. an edit-mode vertex move or a keyframe handle tweak.
        def note_edits(scene, dg):
            if not self.bound() or scene != ctx.scene:
                return
            for update in dg.updates:
                if isinstance(update.id, (bpy.types.Mesh, bpy.types.Action, bpy.types.Material,
                                          bpy.types.NodeTree, bpy.types.World, bpy.types.Light)):
                    self.native_edits = True
                    break
        bpy.app.handlers.depsgraph_update_post.append(note_edits)
        def before_save(_):
            if self.bound():
                self.bind_cameras()
        bpy.app.handlers.save_pre.append(before_save)
        self.error = None

    @staticmethod
    def remap(source):
        for group in (bpy.data.images, bpy.data.libraries, bpy.data.fonts, bpy.data.sounds,
                      bpy.data.movieclips, bpy.data.cache_files, bpy.data.volumes):
            for item in group:
                if (not item.library and item.filepath.startswith("//")
                        and not getattr(item, 'packed_file', None) and item.is_editable):
                    item.filepath = str(source.parent / item.filepath[2:])
                    if isinstance(item, bpy.types.Image):
                        item.reload()

    def bind_cameras(self):
        # Blender duplicates custom properties too. Keep the original owner
        # even after deletion, so a replacement cannot inherit its poses.
        # session_uid is used only in this loaded file, never across reopens.
        cameras = [o for o in ctx.scene.objects if o.type == 'CAMERA' and o.is_editable and not o.library]
        for cam in cameras:
            key = cam.get("_wb_uid")
            if not key or (key in self.camera_owners and self.camera_owners[key] != cam.session_uid):
                cam["_wb_uid"] = uuid.uuid4().hex
        for cam in cameras:
            key = ops.camera_id(cam)
            # Do not guess ownership of ambiguous IDs already in an imported file.
            if key:
                self.camera_owners[key] = cam.session_uid

    def changed(self):
        self.bind_cameras()
        self.version += 1
        self.signature = fingerprint()
        self.native_edits = False
        self.path_cache = None
        self.viewport.route.clear()
        self.viewport.invalidate()

    def sync(self):
        if self.native_edits or fingerprint() != self.signature:
            self.abort_lens()
            self.changed()

    def abort_lens(self):
        txn, self.lens = self.lens, None
        if not txn or not self.bound():
            return
        cam = ctx.scene.camera
        # No reference to a freed bpy object survives an undo. Roll back only
        # our own temporary value on the exact same camera and data block.
        if (cam and self.version == txn["version"] and ops.camera_id(cam) == txn["cameraId"]
                and (cam.session_uid, cam.data.session_uid) == txn["owner"]
                and cam.data.lens == txn["last"] and not ops.lens_lock(cam)):
            if txn["original"] != txn["last"]:
                cam.data.lens = txn["original"]
                ctx.view_layer.update()
                self.viewport.invalidate("camera")
            self.signature = fingerprint()

    def focus(self, action, arg, op_id):
        scene = ctx.scene
        cam = scene.camera
        gesture = arg.get("gesture")
        if not isinstance(gesture, str) or not ALLOWED.fullmatch(gesture):
            raise ValueError("Invalid lens gesture")
        if action == "lens_cancel":
            if self.lens and self.lens["gesture"] == gesture:
                self.abort_lens()
            return dict(version=self.version, **ops.camera_info(cam))
        if (not cam or not arg.get("cameraId") or arg["cameraId"] != ops.camera_id(cam)
                or self.version != arg.get("version") or ctx.mode != "OBJECT"):
            raise RuntimeError("Camera binding changed. Refresh before focusing.")
        reason = ops.lens_lock(cam)
        if reason:
            raise RuntimeError("Lens is not editable: " + reason)
        if action == "lens_begin":
            if self.lens:
                raise RuntimeError("Another focus adjustment is active")
            self.lens = dict(gesture=gesture, version=self.version, cameraId=arg["cameraId"],
                             owner=(cam.session_uid, cam.data.session_uid), frame=scene.frame_current,
                             original=cam.data.lens, last=cam.data.lens, touched=time.monotonic())
            return dict(version=self.version, **ops.camera_info(cam))
        txn = self.lens
        if (not txn or txn["gesture"] != gesture or txn["cameraId"] != arg["cameraId"]
                or txn["owner"] != (cam.session_uid, cam.data.session_uid)
                or txn["frame"] != scene.frame_current or txn["last"] != cam.data.lens):
            raise RuntimeError("Expired lens preview. Read back the camera.")
        value = ops.bounded(arg["lens"], 1, 5000)
        if action == "lens_preview":
            txn["touched"] = time.monotonic()
            if value != txn["last"]:
                cam.data.lens = value
                txn["last"] = cam.data.lens
                ctx.view_layer.update()
                self.signature = fingerprint()
                self.viewport.invalidate("camera")
            return dict(version=self.version, **ops.camera_info(cam))
        # Restore before creating a single recovery file and undo state.
        self.abort_lens()
        if abs(value - txn["original"]) < 1e-6:
            return dict(version=self.version, changed=False, **ops.camera_info(cam))
        result = self.write("lens_commit", dict(version=self.version, lens=value), op_id)
        return dict(result, changed=True, **ops.camera_info(scene.camera))

    def state(self):
        scene, view = ctx.scene, self.viewport
        obj = ops.selected()
        r = scene.render
        selected = ops.describe(obj) if obj else None
        return dict(instance=self.instance, frame=scene.frame_current, start=scene.frame_start,
                    end=scene.frame_end, width=r.resolution_x, height=r.resolution_y,
                    fps=r.fps/r.fps_base, version=self.version, lensBusy=self.lens is not None,
                    renderRisks=render_risks(scene),
                    dirty=self.version != self.saved or self.saved_names != labels() or ctx.mode != "OBJECT",
                    cameras=[o.name for o in scene.objects if o.type == 'CAMERA'],
                    selected=selected, gizmo=view.gizmo(obj),
                    shading=view.area("camera" if view.mode == "camera" else "scene").spaces.active.shading.type,
                    viewErrors=view.errors, objects=[ops.describe(o) for o in scene.objects],
                    recovery=self.recovery, **ops.camera_info(scene.camera))

    def route(self):
        if self.path_cache is None:
            self.path_cache = ops.path(ctx.scene)
            self.viewport.route = [p["position"] for p in self.path_cache["samples"]]
            self.signature = fingerprint()
            self.native_edits = False
            self.viewport.invalidate()
        return self.path_cache

    def write(self, action, arg, op_id):
        if arg.get("version") != self.version:
            raise RuntimeError(f"Stale project version. Expected {self.version}, refresh before writing.")
        if ctx.mode != "OBJECT":
            raise RuntimeError("Leave native edit mode before writing")
        vp = self.viewport
        file = self.file.parent / "recovery" / (op_id + ".blend")
        file.parent.mkdir(exist_ok=True)
        if file.resolve().parent.parent != self.file.parent:
            raise ValueError("Recovery path left project")
        save_copy(file)
        self.recovery = str(file)
        area = vp.area("scene")
        no_cam = ctx.scene.camera is None
        with ctx.temp_override(area=area, region=window_region(area)):
            if action == "undo":
                frame = ctx.scene.frame_current
                if not bpy.ops.ed.undo.poll() or 'FINISHED' not in bpy.ops.ed.undo():
                    raise RuntimeError("No native undo available")
                ctx.scene.frame_set(min(ctx.scene.frame_end, max(ctx.scene.frame_start, frame)))
                results = []
            else:
                commands = arg.get('operations') if action in ("apply", "mcp_apply") else [
                    dict(arg, op=action)]
                # The previous successful edit already pushed its final state.
                # Pushing an identical Before state here would consume an
                # extra undo without reverting any user change. A native
                # modification bumps version and needs a fresh boundary.
                if action != "lens_commit" and self.undo_version != self.version:
                    bpy.ops.ed.undo_push(message="Before " + action)
                try:
                    def execute():
                        return ops.apply(commands, vp)

                    if action == "lens_commit":
                        cam = ctx.scene.camera
                        cam.data.lens = arg["lens"]
                        ctx.view_layer.update()
                        if abs(cam.data.lens - arg["lens"]) > max(.00001, abs(arg["lens"]) * 1e-7):
                            raise RuntimeError("Lens read-back mismatch")
                        results = [dict(op="camera", id=ops.uid(cam), lens=cam.data.lens)]
                    elif action == 'mcp_apply':
                        from mcp_bridge import dispatch_mcp
                        results = dispatch_mcp(execute)
                    else:
                        results = execute()
                    bpy.ops.ed.undo_push(message="Enargeia " + action)
                except Exception as e:
                    bpy.ops.ed.undo_push(message="Interrupted " + action)
                    try:
                        if bpy.ops.ed.undo.poll():
                            bpy.ops.ed.undo()
                    finally:
                        self.changed()
                    raise RuntimeError(f"{e} · Check result. Recovery {file.name}") from e
        self.changed()
        self.undo_version = None if action == "undo" else self.version
        vp.views(vp.mode)
        if no_cam and not self.navigated and ctx.scene.camera and ctx.scene.camera.data.type == "PERSP":
            vp.navigate(dict(mode="reference"))
        return dict(version=self.version, changes=results, recovery=str(file))

    def capture(self, arg, op_id):
        scene = ctx.scene
        key = arg.get("view", "scene")
        view = self.viewport
        if arg.get('frame', scene.frame_current) != scene.frame_current:
            raise ValueError("Frame changed. Attach again.")
        if key not in ("scene", "camera") or view.mode not in (key, 'dual'):
            raise ValueError("Inactive source viewport")
        if key == 'camera' and not scene.camera:
            raise ValueError("No camera")
        if key == 'scene' and view.motion.stop():
            # A pending capture owns this request until Blender has redrawn
            # the original region size. Never encode a navigation preview.
            view.invalidate(key)
            return None
        if key in view.errors:
            raise RuntimeError(view.errors[key])
        if key not in view.current:
            view.area(key).tag_redraw()
            return None
        frame, pixels, generation = view.current[key]
        if frame != scene.frame_current:
            view.invalidate(key)
            return None
        obj = ops.selected()
        filename = self.root / (op_id + '.png')
        atomic(self.ipc / filename.name, png(pixels))
        shading = view.area(key).spaces.active.shading.type
        settings = scene.view_settings
        return dict(path=str(filename), frame=frame, view=key, generation=generation,
                    version=self.version, selected=ops.describe(obj) if obj else None,
                    shading=shading, previewSize=[pixels.shape[1], pixels.shape[0]],
                    previewQuality=dict(antiAliasing=ctx.preferences.system.viewport_aa,
                                        engine=scene.render.engine, shading=shading),
                    colorProfile=dict(view_transform=settings.view_transform, look=settings.look,
                                      exposure=settings.exposure, gamma=settings.gamma,
                                      display_device=scene.display_settings.display_device),
                    colorManagement=scene.view_settings.view_transform,
                    instance=self.instance, pose=view.pose() if key == 'scene' else ops.camera_info(scene.camera),
                    **ops.camera_info(scene.camera))

    def dispatch(self, req):
        action, arg, op_id = req["action"], req.get("args") or {}, req["opId"]
        if req["instance"] != self.instance:
            raise RuntimeError("Wrong instance")
        if self.error:
            raise RuntimeError(self.error)
        if not self.bound():
            raise RuntimeError("Project binding lost; native file changed")
        if action == 'shutdown':
            self.abort_lens()
            self.quit = True
            return {}
        scene, vp = ctx.scene, self.viewport
        if action not in ('navigate', 'shade', 'views'):
            self.sync()
        if action == 'state':
            return self.state()
        if action == "lens_clear":
            self.abort_lens()
            return {}
        if action in ("lens_begin", "lens_preview", "lens_commit", "lens_cancel"):
            return self.focus(action, arg, op_id)
        if self.lens and action not in ("mcp_status", "pose"):
            raise RuntimeError("Finish focusing before this action")
        if action == 'mcp_status':
            from mcp_bridge import dispatch_mcp
            return dispatch_mcp()
        if action in WRITES:
            return self.write(action, arg, op_id)
        if action == 'path':
            if arg.get("refresh"):
                self.path_cache = None
            return self.route()
        if action == 'pose':
            return vp.pose() if arg.get("view") != "camera" else ops.camera_info(scene.camera)
        if action == 'capture':
            return self.capture(arg, op_id)
        if action == 'seek':
            started = time.perf_counter()
            ticket = arg.get("ticket")
            if ticket:
                def matches():
                    cam = scene.camera
                    return (ticket['mode'] == vp.mode and ticket["version"] == self.version
                            and ticket["project"] == self.file.parent.name and ticket["instance"] == self.instance
                            and ticket["camera"] == (cam.name if cam else "")
                            and ticket["cameraId"] == ops.camera_id(cam) and (not cam or ticket["cameraId"]))
                if not matches() or len(ticket["cameraId"].encode("utf-8")) >= 256 or not all(
                        type(ticket[k]) is int and 0 < ticket[k] <= 0xffffffff for k in ("epoch", "request")):
                    raise ValueError("Playback binding changed")
            frame = round(arg["frame"])
            if not scene.frame_start <= frame <= scene.frame_end:
                raise ValueError("Outside shot range")
            scene.frame_set(frame)
            self.signature = fingerprint()
            self.native_edits = False
            if ticket:
                if not matches() or scene.frame_current != frame:
                    vp.evaluation = None
                    vp.invalidate()
                    raise RuntimeError("Camera cut or evaluation changed. Refresh before playing.")
                floor = vp.generation
                evaluated = time.perf_counter()
                hit = vp.evaluate(ticket, self.signature)
                return dict(frame=scene.frame_current, ticket=ticket, generation=floor, cache=hit,
                            cacheBytes=vp.preview_bytes, queueMs=arg.get("_queue_ms", 0),
                            pose=ops.camera_info(scene.camera), evaluateMs=(evaluated-started)*1000)
            vp.evaluation = None
            vp.invalidate()
        elif action == 'views':
            vp.views(arg["mode"])
        elif action == 'shade':
            vp.shade(arg.get('view', 'scene'), arg['shading'])
        elif action == 'select':
            if 'id' in arg:
                obj = ops.target(arg['id'])
                if ctx.mode != 'OBJECT' or not obj.visible_get() or obj.hide_select:
                    raise RuntimeError("Object not selectable")
                bpy.ops.object.select_all(action='DESELECT')
                obj.select_set(True)
                ctx.view_layer.objects.active = obj
                vp.invalidate()
            else:
                vp.select(arg.get('view', 'scene'), arg['x'], arg['y'])
        elif action == 'navigate':
            vp.navigate(arg)
            if vp.mode == 'scene':
                self.navigated = True
        elif action == 'save':
            ops.ensure_ids()
            scene["_wb_navigated"] = self.navigated
            scene["_wb_version"] = self.version
            if 'FINISHED' not in bpy.ops.wm.save_mainfile():
                raise RuntimeError("Could not save")
            self.saved = self.version
            self.signature = fingerprint()
            self.saved_names = labels()
            self.native_edits = False
        elif action == 'snapshot':
            identity = dict(camera=scene.camera.name if scene.camera else "",
                            cameraId=ops.camera_id(scene.camera), version=self.version)
            if any(key in arg and arg[key] != val for key, val in identity.items()):
                raise RuntimeError("Shot or version changed before snapshot")
            deps = dependencies()
            save_copy(Path(arg["path"]))
            return dict(deps, renderRisks=render_risks(scene), **identity)
        else:
            raise ValueError("Unsupported action")
        return {}

    def poll(self):
        if self.quit:
            self.viewport.close()
            bpy.ops.wm.quit_blender()
            return None
        try:
            if self.viewport:
                self.viewport.after_draw()
            if self.lens and time.monotonic() - self.lens["touched"] > 90:
                self.abort_lens()
            if self.pending is None:
                entry = next((self.ipc / "in").glob("*.json"), None)
                if not entry:
                    return .001 if time.monotonic() - self.last_activity < .25 else .016
                self.last_activity = time.monotonic()
                if not ALLOWED.fullmatch(entry.stem):
                    return .2
                self.pending = (entry, time.monotonic(), None, False)
            entry, start, encoded, sent = self.pending
            op_id = entry.stem
            if encoded is None and op_id not in self.answers:
                req = {}
                try:
                    # The rename can become visible while the producer or a
                    # Windows file observer still holds the handle. Yield to
                    # Blender, retaining this exact message and its deadline.
                    try:
                        raw = entry.read_bytes()
                    except PermissionError:
                        if time.monotonic() - start < .35:
                            return .002
                        raise
                    req = json.loads(raw)
                    if req["opId"] != op_id:
                        raise ValueError("Operation ID mismatch")
                    if req.get("action") == "seek" and req.get("args", {}).get("queuedUs"):
                        req["args"]["_queue_ms"] = max(0, time.time_ns()//1000 - req["args"]["queuedUs"])/1000
                    result = self.dispatch(req)
                    if result is None:
                        if time.monotonic() - start < 4:
                            return .02
                        raise RuntimeError("No matching viewport redraw")
                    response = dict(ok=True, data=result)
                except Exception as e:
                    traceback.print_exc()
                    response = dict(ok=False, error=str(e) or type(e).__name__)
                encoded = json.dumps(response, ensure_ascii=False, allow_nan=False).encode()
                if isinstance(req, dict) and req.get("action") in WRITES:
                    self.answers[op_id] = encoded
            elif encoded is None:
                encoded = self.answers[op_id]
            # Publication and cleanup may each hit a sharing violation. Keep
            # their progress so retries never dispatch twice or republish an
            # acknowledged frame. This applies to non-write commands as well.
            self.pending = (entry, start, encoded, sent)
            try:
                if not sent:
                    atomic(self.ipc / 'out' / entry.name, encoded)
                    self.pending = (entry, start, encoded, True)
                    if self.viewport:
                        self.viewport.signal()
                entry.unlink(missing_ok=True)
            except PermissionError:
                if time.monotonic() - start < .35:
                    return .002
                raise
            self.pending = None
        except Exception:
            traceback.print_exc()
            return .1
        return .001

    def start(self):
        try:
            self.init()
        except Exception as e:
            traceback.print_exc()
            self.error = str(e) or type(e).__name__
        bpy.app.timers.register(self.poll)
        return None


if __name__ == '__main__':
    session = Session(*sys.argv[sys.argv.index('--') + 1:])
    watch_host()
    bpy.app.timers.register(session.start, first_interval=.2)
