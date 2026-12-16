# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Blender -b --factory-startup --disable-autoexec --python-exit-code 7 --python
tests/compare.py -- before.blend after.blend [evidence.json].

Fail closed when the comparison is incomplete. The only permitted change is the
bound target's material. Opens files without running their Python or UI layout.
"""
from hashlib import sha256
import json
from pathlib import Path
import sys

import bpy

TARGET = '017855fb576b418fbb3f9af4da5c684e'


def digest(value):
    return sha256(json.dumps(value, separators=(",", ":"), sort_keys=True).encode()).hexdigest()


def matrix(m):
    return [x for row in m for x in row]


def socket_value(s):
    v = getattr(s, "default_value", None)
    if isinstance(v, (float, int, bool, str, type(None))):
        return v
    return getattr(v, 'name', None) if hasattr(v, 'name') else list(v)


def material(m):
    if not m:
        return None
    nt = m.node_tree
    nodes = {}
    links = []
    if nt:
        for n in nt.nodes:
            nodes[n.name] = dict(type=n.type, mute=n.mute,
                                 inputs=[socket_value(i) for i in n.inputs],
                                 outputs=[socket_value(i) for i in n.outputs],
                                 ramp=[(e.position, list(e.color)) for e in n.color_ramp.elements]
                                      if hasattr(n, "color_ramp") else None)
        links = sorted((l.from_node.name,l.from_socket.identifier,l.to_node.name,l.to_socket.identifier)
                       for l in nt.links)
    return dict(name=m.name, color=list(m.diffuse_color), roughness=m.roughness,
                metallic=m.metallic, graph=digest([nodes, links]))


def capture(filename):
    assert filename.is_file() and filename.suffix.lower() == '.blend'
    assert 'FINISHED' in bpy.ops.wm.open_mainfile(filepath=str(filename), load_ui=False,
                                                   use_scripts=False)
    ctx = bpy.context
    scene = ctx.scene
    assert (scene.frame_start, scene.frame_end, scene.render.fps, scene.render.fps_base) == (1,120,24,1)
    scene.frame_set(60)
    geometry = {}
    materials = {}
    doors = {}
    lights = {}
    cameras = {}
    meshes = [o for o in scene.objects if o.type == 'MESH']
    for o in meshes:
        key = o.get("part_id")
        assert key and key not in geometry
        mesh = o.data
        geom = dict(name=o.name, matrix=matrix(o.matrix_world), dimensions=list(o.dimensions),
                    scale=list(o.scale), vertices=[list(v.co) for v in mesh.vertices],
                    polygons=[(list(f.vertices),f.material_index) for f in mesh.polygons],
                    edges=[list(e.vertices) for e in mesh.edges],
                    flags=[o.hide_render, o.hide_viewport])
        geometry[key] = digest(geom)
        materials[key] = [material(s.material) for s in o.material_slots]
        if o.name.startswith("Tall_"):
            doors[o.name] = (o.matrix_world.translation.x, o.dimensions.x, o.dimensions.y)
    assert len(geometry) == 47 and TARGET in geometry and len(doors) == 4
    gaps = [round(b[0]-a[0]-(b[1]+a[1])/2, 8)
            for a,b in zip(sorted(doors.values()),sorted(doors.values())[1:])]
    for o in scene.objects:
        if o.type == "LIGHT":
            d = o.data
            lights[o.name] = dict(matrix=matrix(o.matrix_world), type=d.type, power=d.energy,
                                  color=list(d.color), size=getattr(d,'size',None),
                                  shape=getattr(d,'shape',None), render=not o.hide_render)
        if o.type == "CAMERA":
            cameras[o.name] = []
    assert lights and 'Shot.01' in cameras
    for f in range(1,121):
        scene.frame_set(f)
        dg = ctx.evaluated_depsgraph_get()
        for name, samples in cameras.items():
            o = scene.objects[name].evaluated_get(dg)
            r = scene.render
            projection = o.calc_matrix_camera(dg, x=r.resolution_x, y=r.resolution_y,
                                              scale_x=r.pixel_aspect_x, scale_y=r.pixel_aspect_y)
            samples.append([matrix(o.matrix_world), o.data.lens, matrix(projection),
                            r.resolution_x, r.resolution_y, scene.camera.name])
    return dict(geometry=geometry, materials=materials, gaps=gaps, doors=doors, lights=lights,
                cameras=cameras, hash=sha256(filename.read_bytes()).hexdigest())


def main():
    args = sys.argv[sys.argv.index("--")+1:]
    assert bpy.app.background and len(args) in (2,3)
    before, after = (capture(Path(f).resolve()) for f in args[:2])
    report = dict(blender=bpy.app.version_string, source=before['hash'], target=after['hash'],
                  meshes=len(before['geometry']), lights=len(before['lights']),
                  gapsMetres=after['gaps'], cameras={k:len(v) for k,v in after['cameras'].items()})
    changes = [k for k,v in before['materials'].items() if v!=after['materials'].get(k)]
    report['changedMaterials'] = changes
    report['targetBefore'] = before['materials'][TARGET]
    report['targetAfter'] = after['materials'][TARGET]
    for group in ("geometry","gaps","doors","lights","cameras"):
        report[group+"Equal"] = before[group] == after[group]
        report[group+"Hash"] = digest(after[group])
    report["passed"] = (changes == [TARGET] and report['targetBefore'][0]["color"] != report['targetAfter'][0]["color"]
                        and report['targetBefore'][0]["graph"] != report['targetAfter'][0]["graph"]
                        and all(v for k,v in report.items() if k.endswith('Equal')))
    output = json.dumps(report, indent=2)
    print(output)
    if len(args)==3:
        with Path(args[2]).open("x", encoding="utf8") as f:
            f.write(output+"\n")
    assert report["passed"], "Change exceeds permitted scope or target material unchanged"


if __name__ == "__main__":
    main()
