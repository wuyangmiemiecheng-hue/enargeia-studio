# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Two bound Blender regions. All drawing and input runs on Blender's main thread."""
import math
from collections import OrderedDict
import ctypes
import mmap
import os
import struct
import time
import zlib

import bpy
import gpu
import numpy as np
from bpy_extras import view3d_utils as project
from gpu_extras.batch import batch_for_shader
from mathutils import Vector, Quaternion
from wb_motion import MotionPreview

ctx = bpy.context


class FrameBus:
    """Single-writer Windows named section paired with framebus.rs.

    A small named mutex serializes access to the header and pixels. The name
    is derived from the launch-specific random session directory.
    """
    capacity = 64 * 1024 * 1024

    def __init__(self, root, view):
        if os.name != "nt" or os.getenv("WB_FRAMEBUS") == "files":
            raise OSError("File transport selected")
        name = "Local\\WB." + root.name + "." + view
        api = self.api = ctypes.WinDLL("kernel32", use_last_error=True)
        handle = ctypes.c_void_p
        api.CreateMutexW.restype = handle
        api.CreateMutexW.argtypes = (handle, ctypes.c_int, ctypes.c_wchar_p)
        api.WaitForSingleObject.argtypes = (handle, ctypes.c_uint)
        api.ReleaseMutex.argtypes = api.CloseHandle.argtypes = (handle,)
        self.lock = api.CreateMutexW(None, False, name + '.lock')
        if not self.lock:
            raise OSError("Cannot create frame mutex")
        try:
            if ctypes.get_last_error() == 183:
                raise OSError("A frame producer already exists")
            self.map = mmap.mmap(-1, self.capacity, tagname=name)
        except BaseException:
            api.CloseHandle(self.lock)
            raise

    def write(self, head, ar):
        if len(head) + ar.nbytes > self.capacity:
            raise OSError("Shared frame too large")
        if self.api.WaitForSingleObject(self.lock, 40) not in (0, 0x80):
            raise PermissionError("Frame reader busy")
        try:
            self.map[0:4] = bytes(4)
            self.map[len(head):len(head)+ar.nbytes] = memoryview(ar).cast('B')
            self.map[0:len(head)] = head
        finally:
            self.api.ReleaseMutex(self.lock)

    def close(self):
        self.map.close()
        self.api.CloseHandle(self.lock)


def window_region(area):
    return next(r for r in area.regions if r.type == "WINDOW")


def atomic(path, *blocks):
    tmp = path.with_suffix(".part")
    with tmp.open("wb") as stream:
        for block in blocks:
            stream.write(block)
    os.replace(tmp, path)


def png(ar):
    def chunk(kind, content):
        return (struct.pack(">I", len(content)) + kind + content
                + struct.pack(">I", zlib.crc32(kind + content)))

    h, w = ar.shape[:2]
    # PNG filter 0 per scanline. No linear/display transform on viewport pixels.
    data = np.zeros((h, 1 + 4 * w), dtype=np.uint8)
    data[:, 1:] = ar.reshape(h, w * 4)
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">2I5B", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(data, 2)) + chunk(b"IEND", b""))


class Viewports:
    def __init__(self, root, bound, identity):
        self.root = root
        self.bound = bound
        self.identity = identity
        self.mode = "scene"
        self.generation = 0
        # Attached by the evaluator, never reconstructed from a UI clock.
        self.evaluation = None
        self.ready = None
        if os.name == "nt":
            api = self.kernel = ctypes.WinDLL("kernel32", use_last_error=True)
            api.CreateEventW.restype = ctypes.c_void_p
            api.CreateEventW.argtypes = (ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_wchar_p)
            api.SetEvent.argtypes = api.CloseHandle.argtypes = (ctypes.c_void_p,)
            self.ready = api.CreateEventW(None, False, False, "Local\\WB." + root.name + ".ready")
        self.current = {}
        # Per-play-session, whole pairs only. No snapshots, external files or shared
        # transport buffers are retained. A manual seek is always freshly drawn.
        self.preview = OrderedDict()
        self.preview_bytes = 0
        self.preview_key = self.cache_frame = None
        self.preview_until = 0.
        self.errors = {}
        self.route = []
        self.walk = None
        self.motion = MotionPreview()
        self.poses = {}
        self.shading = {"scene": "SOLID", "camera": "SOLID"}
        self.areas = {}
        self.offscreen = {}
        self.drawing = False
        self.composites = {}
        self.transport = {}
        self.bind()
        self.draw = bpy.types.SpaceView3D.draw_handler_add(
            self.publish, (), "WINDOW", "POST_PIXEL")
        self.path = bpy.types.SpaceView3D.draw_handler_add(
            self.draw_path, (), "WINDOW", "POST_VIEW")

    def bind(self):
        self.motion.stop()
        # Keep an explicit (window, area, region) mapping. Never fall back to
        # whatever area happens to be first when the native layout changes.
        screen = ctx.window.screen
        areas = [a for a in screen.areas if a.type == 'VIEW_3D']
        if not areas:
            area = max(screen.areas, key=lambda a: a.width * a.height)
            area.type = 'VIEW_3D'
            areas = [area]
        first = len(areas) == 1
        if first:
            with ctx.temp_override(area=areas[0], region=window_region(areas[0])):
                result = bpy.ops.screen.area_split(direction='HORIZONTAL', factor=.28)
                if 'FINISHED' not in result:
                    raise RuntimeError("Cannot establish second viewport")
            areas = [a for a in screen.areas if a.type == 'VIEW_3D']
        areas = sorted(areas, key=lambda a: a.width * a.height, reverse=True)[:2]
        self.window = ctx.window.as_pointer()
        self.areas.clear()
        for key, a in zip(("scene", "camera"), areas):
            self.areas[key] = (a.as_pointer(), window_region(a).as_pointer())
            sp = a.spaces.active
            sp.show_region_toolbar = sp.show_region_ui = False
            sp.show_gizmo = False
            sp.overlay.show_text = False
            sp.overlay.show_cursor = False
            sp.overlay.show_extras = False
            sp.overlay.show_relationship_lines = False
            sp.overlay.show_overlays = key == "scene"
            sp.lock_camera = False
            sp.shading.type = self.shading[key]
            sp.shading.color_type = "MATERIAL"
            sp.shading.light = "STUDIO"
            if key == 'scene':
                if sp.region_3d.view_perspective == 'CAMERA':
                    sp.region_3d.view_perspective = 'PERSP'
                if (first or not ctx.scene.get("_wb_navigated")) and ctx.scene.camera and ctx.scene.camera.data.type == 'PERSP':
                    # Start inside the room looking through the reference camera,
                    # then navigate the user's own free view independently.
                    self.reference(sp)
            else:
                self.fit_camera(sp, window_region(a))
        self.invalidate()

    def signal(self):
        if self.ready:
            self.kernel.SetEvent(self.ready)

    def close(self):
        if self.ready:
            self.kernel.CloseHandle(self.ready)
            self.ready = None
        for handle in (self.draw, self.path):
            bpy.types.SpaceView3D.draw_handler_remove(handle, 'WINDOW')
        for off in self.offscreen.values():
            off.free()
        self.offscreen.clear()
        for bus in self.transport.values():
            if bus:
                bus.close()

    @staticmethod
    def reference(sp):
        camera = ctx.scene.camera
        if not camera or camera.data.type != 'PERSP':
            raise RuntimeError("No perspective camera to match")
        matrix = camera.matrix_world.normalized()
        rv = sp.region_3d
        rv.view_perspective = "PERSP"
        rv.view_rotation = matrix.to_quaternion()
        distance = max(.25, min(8, matrix.translation.length))
        rv.view_distance = distance
        rv.view_location = matrix @ Vector((0, 0, -distance))
        sp.lens = 72 * camera.data.lens / camera.data.sensor_width

    def area(self, key):
        for win in ctx.window_manager.windows:
            if win.as_pointer() != self.window:
                continue
            for a in win.screen.areas:
                if a.type == 'VIEW_3D' and (
                        a.as_pointer(), window_region(a).as_pointer()) == self.areas[key]:
                    return a
        raise RuntimeError("Viewport binding lost, restore original layout or rebind")

    def clear_preview(self):
        self.preview.clear()
        self.preview_bytes = 0
        self.preview_key = self.cache_frame = None
        self.preview_until = 0.

    def evaluate(self, ticket, signature):
        self.motion.stop()
        self.evaluation = (ticket, self.identity(), ctx.scene.frame_current)
        keys = ("scene", "camera") if self.mode == "dual" else (self.mode,)
        for key in keys:
            self.current.pop(key, None)
            self.composites.pop(key, None)
        self.cache_frame = None
        scene = ctx.scene
        camera = scene.camera
        stream = ticket.get("stream")
        cacheable = (type(stream) is int and stream > 0 and camera is not None
                     and all(self.area(k).spaces.active.shading.type == 'SOLID' for k in keys)
                     and not scene.rigidbody_world and not bpy.app.handlers.frame_change_pre
                     and not bpy.app.handlers.frame_change_post)
        if cacheable:
            key = (stream, self.identity(), ticket["project"], ticket["cameraId"], self.mode,
                   scene.render.resolution_x, scene.render.resolution_y,
                   scene.render.pixel_aspect_x, scene.render.pixel_aspect_y,
                   scene.view_settings.gamma, scene.display_settings.display_device)
            if key != self.preview_key:
                self.clear_preview()
                self.preview_key = key
            self.preview_until = time.monotonic() + 2
            matrix = tuple(v for row in camera.matrix_world for v in row)
            self.cache_frame = (scene.frame_current, signature, matrix)
            hit = self.preview.get(self.cache_frame)
            if hit:
                self.preview.move_to_end(self.cache_frame)
                # Every hit has just passed frame_set, version, camera and active
                # projection checks. Assign new generations and WB03 tickets.
                for view, ar in zip(keys, hit):
                    self.publish_pixels(view, ar, scene.frame_current)
                return True
        else:
            self.clear_preview()
        for k in keys:
            self.area(k).tag_redraw()
        return False

    def cache_pair(self):
        key = self.cache_frame
        if key is None or key in self.preview or not self.stamp():
            return
        views = ('scene','camera') if self.mode == 'dual' else (self.mode,)
        if not all(v in self.current and self.current[v][0] == key[0] for v in views):
            return
        pair = tuple(self.current[v][1] for v in views)
        size = sum(a.nbytes for a in pair)
        limit = 512 * 1024 * 1024
        if size > limit:
            return
        while self.preview and (self.preview_bytes + size > limit or len(self.preview) >= 192):
            _, old = self.preview.popitem(last=False)
            self.preview_bytes -= sum(a.nbytes for a in old)
        self.preview[key] = pair
        self.preview_bytes += size

    def stamp(self):
        if self.evaluation:
            t, identity, frame = self.evaluation
            if identity == self.identity() and frame == ctx.scene.frame_current and self.mode == t["mode"]:
                return t
        return {}

    def invalidate(self, key=None):
        self.clear_preview()
        for view in [key] if key else self.areas:
            self.current.pop(view, None)
            self.composites.pop(view, None)
            self.area(view).tag_redraw()

    @staticmethod
    def fit_camera(sp, region):
        rv = sp.region_3d
        cam = ctx.scene.camera
        if cam is None:
            return
        sp.camera = cam
        rv.view_perspective = 'CAMERA'
        rv.view_camera_offset = (0, 0)
        r = ctx.scene.render
        aspect = (r.resolution_x * r.pixel_aspect_x) / (r.resolution_y * r.pixel_aspect_y)
        w, h = region.width, region.height
        factor = max(min(w, h * aspect), min(h, w / aspect)) / max(1, w, h)
        rv.view_camera_zoom = 50 * (math.sqrt(4 * .97 * factor) - math.sqrt(2))

    @staticmethod
    def crop(region, rv):
        camera = ctx.scene.camera
        if camera is None:
            raise RuntimeError('No active camera')
        matrix = camera.matrix_world.normalized()
        points = [project.location_3d_to_region_2d(region, rv, matrix @ p)
                  for p in camera.data.view_frame(scene=ctx.scene)]
        if None in points:
            raise RuntimeError("Camera border not projected")
        x, y = zip(*points)
        return (max(0, math.ceil(min(x))), max(0, math.ceil(min(y))),
                min(region.width, math.floor(max(x))), min(region.height, math.floor(max(y))))

    def active(self):
        if ctx.window.as_pointer() == self.window and self.bound():
            for view, pair in self.areas.items():
                if (ctx.area.as_pointer(), ctx.region.as_pointer()) == pair:
                    if self.mode == view or self.mode == 'dual':
                        return view
        return None

    def publish(self):
        view = self.active()
        if not view or self.drawing:
            return
        # A continuous observer orbit invalidates only the observer. Blender
        # may repaint both regions. Skip redundant SOLID redraws until the next
        # invalidation. An evaluation first removes both current surfaces.
        if (self.motion.active and view in self.current and
                self.current[view][0] == ctx.scene.frame_current and
                ctx.space_data.shading.type == 'SOLID'):
            return
        # Blender may issue several POST_PIXEL passes for a single request.
        if self.cache_frame and view in self.current and self.stamp():
            return
        self.drawing = True
        try:
            r, rv = ctx.region, ctx.region_data
            if ctx.space_data.shading.type == "RENDERED" and ctx.scene.render.engine == "CYCLES":
                # A Cycles viewport has a progressive render engine bound to
                # its region. Offscreen redraws contain only the clear colour.
                # Read the actual post-composited region on the next UI tick.
                self.composites[view] = (ctx.scene.frame_current, r.x, r.y, r.width, r.height, self.identity(), self.stamp())
                return
            target = view
            if view == "camera":
                if not ctx.scene.camera:
                    return
                if rv.view_perspective != 'CAMERA' or ctx.space_data.camera != ctx.scene.camera:
                    self.fit_camera(ctx.space_data, r)
                    ctx.area.tag_redraw()
                    return
                render = ctx.scene.render
                cam = ctx.scene.camera
                aspect = render.resolution_x * render.pixel_aspect_x / (render.resolution_y * render.pixel_aspect_y)
                w = round(min(960, 960 * aspect))
                h = round(w / aspect)
                modelview = cam.matrix_world.normalized().inverted()
                projection = cam.calc_matrix_camera(ctx.evaluated_depsgraph_get(), x=w, y=h)
            else:
                w, h = self.motion.size(r.width, r.height)
                if self.mode == 'dual' and self.motion.active and max(w, h) > 640:
                    # Preserve the projection. The second region remains full size.
                    scale = 640 / max(w, h)
                    w, h = max(2, round(w * scale)), max(2, round(h * scale))
                if self.mode == 'dual' and self.stamp() and not self.motion.active:
                    # Keep the original view frustum and square pixels, crop vertically.
                    w, h = 960, 540
                    target = "scene-playback"
                if target == view and (w, h) != (r.width, r.height):
                    # Keep the full-size GPU buffer ready for the first still frame.
                    target = "scene-motion"
                modelview, projection = rv.view_matrix.copy(), rv.window_matrix.copy()
                if target == "scene-playback":
                    projection[1][1] *= (w / h) / (r.width / r.height)
            if min(w, h) < 2:
                raise ValueError("Viewport too small")
            off = self.offscreen.get(target)
            if not off or (off.width, off.height) != (w, h):
                if off:
                    off.free()
                off = self.offscreen[target] = gpu.types.GPUOffScreen(w, h)
            off.draw_view3d(ctx.scene, ctx.view_layer, ctx.space_data, r,
                            modelview, projection, do_color_management=True)
            with off.bind():
                if view == 'scene' and self.mode == 'dual':
                    with gpu.matrix.push_pop(), gpu.matrix.push_pop_projection():
                        gpu.matrix.load_matrix(modelview)
                        gpu.matrix.load_projection_matrix(projection)
                        self.draw_path()
                fb = gpu.state.active_framebuffer_get()
                pixels = fb.read_color(0, 0, w, h, 4, 0, 'UBYTE')
            self.commit(view, pixels, ctx.scene.frame_current)
        except PermissionError:
            ctx.area.tag_redraw()
        except Exception as e:
            self.errors[view] = str(e)
        finally:
            self.drawing = False

    def commit(self, view, pixels, frame):
        ar = np.ascontiguousarray(np.asarray(pixels)[::-1])
        ar[:, :, 3] = 255
        self.publish_pixels(view, ar, frame)
        self.cache_pair()

    def publish_pixels(self, view, ar, frame):
        self.generation += 1
        # WB03 preserves offsets 0..335. Tickets are bound to scene.frame_set.
        instance, version, camera = self.identity()
        name = camera.encode("utf-8")
        owner = instance.encode("ascii")
        if len(name) >= 256 or len(owner) >= 48:
            raise ValueError("Viewport identity field exceeds frame header")
        stamp = self.stamp()
        head = struct.pack("<IIIi4sI48s256s8sII48s256s", self.generation, ar.shape[1], ar.shape[0], frame,
                           b"WB03", version, owner, name, view.encode("ascii"),
                           stamp.get("epoch", 0), stamp.get("request", 0),
                           stamp.get("project", "").encode("ascii"), stamp.get("cameraId", "").encode("utf-8"))
        if view not in self.transport:
            try:
                self.transport[view] = FrameBus(self.root, view)
            except OSError:
                self.transport[view] = None
        bus = self.transport[view]
        if bus:
            try:
                bus.write(head, ar)
            except PermissionError:
                raise
            except OSError:
                bus.close()
                self.transport[view] = None
        if not self.transport[view]:
            atomic(self.root / f"{view}.rgba", head, ar)
        self.current[view] = (frame, ar, self.generation)
        self.errors.pop(view, None)
        self.signal()

    def after_draw(self):
        if self.preview_until and time.monotonic() > self.preview_until:
            self.clear_preview()
        if self.motion.tick(time.monotonic()):
            self.invalidate("scene")
        if not self.composites:
            return
        queue, self.composites = self.composites, {}
        for view, stamp in queue.items():
            try:
                if (ctx.window.as_pointer() != self.window or not self.bound()
                        or len(ctx.window_manager.windows) != 1):
                    raise RuntimeError("Cycles preview requires the bound window only")
                a = self.area(view)
                r, rv = window_region(a), a.spaces.active.region_3d
                if stamp != (ctx.scene.frame_current, r.x, r.y, r.width, r.height, self.identity(), self.stamp()):
                    self.invalidate(view)
                    continue
                x, y, w, h = r.x, r.y, r.width, r.height
                if view == "camera":
                    l,b,right,top = self.crop(r, rv)
                    x,y,w,h = r.x+l, r.y+b, right-l, top-b
                else:
                    for overlay in a.regions:
                        if overlay.type in ('HEADER','TOOL_HEADER') and overlay.height>1:
                            if overlay.y < r.y + r.height/2:
                                y += overlay.height
                            h -= overlay.height
                _, _, width, height = gpu.state.viewport_get()
                if not (0 <= x < x+w <= width and 0 <= y < y+h <= height):
                    raise RuntimeError("Viewport reconfiguring")
                fb = gpu.state.active_framebuffer_get()
                self.commit(view, fb.read_color(x, y, w, h, 4, 0, "UBYTE"), stamp[0])
            except Exception as e:
                self.errors[view] = str(e)

    def draw_path(self):
        if self.mode != "dual" or self.active() != "scene" or len(self.route) < 2:
            return
        shader = gpu.shader.from_builtin("UNIFORM_COLOR")
        shader.bind()
        shader.uniform_float("color", (1, .25, .012, 1))
        old = gpu.state.depth_test_get()
        gpu.state.depth_test_set("NONE")
        try:
            gpu.state.line_width_set(3)
            batch_for_shader(shader, "LINE_STRIP", {"pos": self.route}).draw(shader)
            gpu.state.point_size_set(10)
            batch_for_shader(shader, "POINTS", {"pos": [self.route[0], self.route[-1]]}).draw(shader)
            cam = ctx.scene.camera
            if cam:
                m = cam.matrix_world.normalized()
                corners = [m @ (p * .65) for p in cam.data.view_frame(scene=ctx.scene)]
                lines = []
                for i, p in enumerate(corners):
                    lines.extend([p, corners[i-1], m.translation, p])
                lines.extend([m.translation, m @ Vector((0, 0, -1.1))])
                gpu.state.line_width_set(1.5)
                batch_for_shader(shader, "LINES", {"pos": lines}).draw(shader)
        finally:
            gpu.state.line_width_set(1)
            gpu.state.point_size_set(1)
            gpu.state.depth_test_set(old)

    def views(self, mode):
        if mode not in ("scene", "camera", "dual"):
            raise ValueError("Unknown layout")
        self.motion.stop()
        sp = self.area('scene').spaces.active
        rv = sp.region_3d
        if self.mode != mode and self.mode != 'camera':
            self.poses[self.mode] = (rv.view_rotation.copy(), rv.view_location.copy(), rv.view_distance, sp.lens)
        if self.mode != mode and mode in self.poses:
            rv.view_rotation, rv.view_location, rv.view_distance, sp.lens = self.poses[mode]
        elif mode == "dual" and self.mode != mode and ctx.scene.camera:
            cam = ctx.scene.camera.matrix_world.normalized()
            # Observer follows neither the playback head nor the camera. Frame
            # the camera body *and* the subject from behind the camera.
            rv.view_rotation = cam.to_quaternion() @ Quaternion((1, 0, 0), -.08)
            rv.view_location = cam @ Vector((0, 0, -2))
            rv.view_distance = 7
            sp.lens = 40
        self.evaluation = None
        self.mode = mode
        sp.shading.type = "SOLID" if mode == "dual" else self.shading['scene']
        sp.shading.color_type = "SINGLE" if mode == "dual" else "MATERIAL"
        sp.shading.single_color = (.82, .82, .82)
        a = self.area("camera")
        self.fit_camera(a.spaces.active, window_region(a))
        self.invalidate()

    def shade(self, view, shading):
        if shading not in ('WIREFRAME', 'SOLID', 'MATERIAL', 'RENDERED'):
            raise ValueError("Unsupported shading")
        self.area(view).spaces.active.shading.type = shading
        self.shading[view] = shading
        if view == "scene":
            self.motion.stop()
        self.invalidate(view)

    def select(self, view, x, y):
        if not (0 <= x <= 1 and 0 <= y <= 1):
            raise ValueError("Selection outside viewport")
        area = self.area(view)
        rv = area.spaces.active.region_3d
        r = window_region(area)
        if view == "camera":
            l, b, right, top = self.crop(r, rv)
            coord = l + x * (right - l), top - y * (top - b)
        else:
            coord = x * r.width, (1-y) * r.height
        with ctx.temp_override(area=area, region=r):
            if ctx.mode != 'OBJECT':
                raise RuntimeError('Leave edit mode before selecting')
            result = bpy.ops.view3d.select(location=tuple(int(i) for i in coord),
                                          deselect_all=True)
            if 'CANCELLED' in result:
                bpy.ops.object.select_all(action='DESELECT')
        self.invalidate(view)

    def gizmo(self, obj):
        if not obj:
            return None
        a = self.area('scene')
        rv, r = a.spaces.active.region_3d, window_region(a)
        center = obj.matrix_world.translation
        size = max(.05, (rv.view_matrix @ center).length * .1)

        def uv(p):
            q = project.location_3d_to_region_2d(r, rv, p)
            if q is not None:
                return [q.x / r.width, 1 - q.y / r.height]

        result = dict(center=uv(center), x=uv(center + Vector((size, 0, 0))),
                      y=uv(center + Vector((0, size, 0))),
                      z=uv(center + Vector((0, 0, size))), size=size)
        return result if None not in result.values() else None

    def navigate(self, arg):
        if arg.get("view", "scene") != "scene":
            raise RuntimeError("Camera monitor is locked")
        a = self.area("scene")
        rv = a.spaces.active.region_3d
        if rv.view_perspective == "CAMERA":
            rv.view_perspective = "PERSP"
        mode = arg["mode"]
        dx, dy = float(arg.get("dx", 0)), float(arg.get("dy", 0))
        q = rv.view_rotation.copy()
        turn = (Quaternion((0, 0, 1), -dx * .005) @ q
                @ Quaternion((1, 0, 0), -dy * .005))
        if mode == "reference":
            self.reference(a.spaces.active)
            self.poses.pop('scene', None)
        elif mode == "orbit":
            rv.view_rotation = turn
        elif mode == "pan":
            rv.view_location += q @ Vector((-dx, dy, 0)) * rv.view_distance / max(1, a.width)
        elif mode == "zoom":
            rv.view_distance = max(.01, min(50000, rv.view_distance *
                                   math.exp(max(-1, min(1, dy * .0015)))))
        elif mode == "walk":
            if self.walk is None or arg.get("phase") == "start":
                self.walk = q, rv.view_location.copy(), rv.view_distance
            if arg.get("phase") == "cancel":
                rv.view_rotation, rv.view_location, rv.view_distance = self.walk
                self.walk = None
            elif arg.get("phase") == "confirm":
                self.walk = None
            else:
                p = rv.view_location + q @ Vector((0, 0, rv.view_distance))
                p.z += arg.get("up", 0)
                rv.view_rotation = turn
                rv.view_location = p + turn @ Vector((arg.get("right", 0), 0,
                                            -rv.view_distance - arg.get("dz", 0)))
        else:
            raise ValueError("Unknown navigation")
        rv.update()
        if self.mode != "camera" and a.spaces.active.shading.type != "RENDERED":
            self.motion.navigate(arg, time.monotonic())
        else:
            self.motion.stop()
        self.invalidate("scene")

    def pose(self):
        sp = self.area("scene").spaces.active
        m = sp.region_3d.view_matrix.inverted()
        return dict(position=list(m.translation), rotation=list(m.to_euler()), lens=sp.lens / 2)
