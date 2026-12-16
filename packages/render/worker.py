# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run inside a disposable background Blender process. Only emit completed PNGs."""
import bpy
import json
import sys
from pathlib import Path

def render(stage):
    root = stage.parent
    # Blender embeds a Windows runtime with MAX_PATH limits. Keep the
    # approved UUID directory and use its absolute extended path form.
    if (sys.platform == "win32" and stage.is_absolute() and len(stage.drive) == 2
            and len(str(stage).encode("utf-16-le")) > 464):
        stage = Path("\\\\?\\" + str(stage))
    config = json.loads((stage / "plan.json").read_text(encoding="utf8"))
    settings = config["settings"]
    scene = bpy.context.scene
    # R09 manifests predate explicit acknowledgement. Never silently resume an
    # old complex project through a single-camera 8-bit export.
    if "acceptedRisks" not in settings:
        r = scene.render
        if (getattr(scene, "compositing_node_group", None) or getattr(scene, "node_tree", None)
            or scene.sequence_editor or any(m.camera for m in scene.timeline_markers)
            or r.use_multiview or r.use_border or r.image_settings.color_depth != '8'):
            raise ValueError("Review native output settings in Blender or submit a new job")
    scene.camera = scene.objects[settings["camera"]]
    if scene.camera.type != 'CAMERA':
        raise ValueError('Active camera missing')
    for marker in scene.timeline_markers:
        if marker.camera:
            marker.camera = None
    r = scene.render
    r.engine = settings["engine"]
    r.use_border = False
    r.use_sequencer = False
    r.use_compositing = False
    r.use_stamp = False
    r.use_multiview = False
    r.resolution_x, r.resolution_y = settings["width"], settings["height"]
    r.resolution_percentage = 100
    r.image_settings.file_format = 'PNG'
    r.image_settings.color_depth = '8'
    r.image_settings.compression = 15
    r.fps = round(settings["fps"])
    r.fps_base = r.fps / settings["fps"]
    r.film_transparent = bool(settings.get("transparent"))
    r.image_settings.color_mode = 'RGBA' if r.film_transparent else 'RGB'
    if "motionBlur" in settings:
        r.use_motion_blur = settings["motionBlur"]
    if r.engine == "CYCLES":
        scene.cycles.samples = settings["samples"]
        scene.cycles.use_denoising = settings["denoise"]
        if settings.get("device") == "GPU":
            prefs = bpy.context.preferences.addons['cycles'].preferences
            prefs.compute_device_type = 'OPTIX'
            prefs.refresh_devices()
            for device in prefs.devices:
                device.use = device.type == 'OPTIX'
            if not any(device.use for device in prefs.devices):
                raise RuntimeError('No compatible OptiX device')
            scene.cycles.device = 'GPU'
        else:
            scene.cycles.device = 'CPU'
    elif r.engine == 'BLENDER_WORKBENCH':
        aa = str(settings.get("samples", 1))
        scene.display.render_aa = aa if aa in {'5','8','11','16','32'} else 'OFF'
    elif hasattr(scene, 'eevee') and hasattr(scene.eevee, 'taa_render_samples'):
        scene.eevee.taa_render_samples = settings['samples']
    for frame in config["pending"]:
        if (root/"stop").exists():
            break
        scene.frame_set(frame)
        out = stage/f"{frame:06}.png"
        temp = out.with_suffix(".active.png")
        r.filepath = str(temp)
        if "FINISHED" not in bpy.ops.render.render(write_still=True):
            raise RuntimeError(f"Render failed on frame {frame}")
        temp.replace(out)
        print("WB_FRAME", frame, flush=True)

if __name__ == "__main__":
    render(Path(sys.argv[-1]))
