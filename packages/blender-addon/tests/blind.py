# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Generate a novel reference in a disposable factory scene. Never feed source geometry to the agent."""
import bpy
import sys
from pathlib import Path
from mathutils import Vector

assert bpy.app.background and not bpy.data.filepath
path = Path(sys.argv[sys.argv.index("--")+1]).resolve()
assert not path.exists() and path.suffix.lower() == ".png"
path.parent.mkdir(parents=True, exist_ok=True)
scene = bpy.context.scene
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete()
scene.render.engine = "CYCLES"
scene.cycles.samples = 10
scene.cycles.use_denoising = True
scene.render.resolution_x, scene.render.resolution_y = 1024, 672
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.render.filepath = str(path)
scene.world.color = (.22, .22, .22)


def paint(name, color):
    m = bpy.data.materials.new(name)
    m.diffuse_color = (*color, 1)
    m.node_tree.nodes.get('Principled BSDF').inputs['Base Color'].default_value = m.diffuse_color
    return m


plaster = paint("Plaster", (.8,.72,.61))
sand = paint("Sandstone", (.55,.45,.35))
cream = paint("Cream", (.94,.88,.77))
clay = paint("Clay", (.47,.12,.065))
blue = paint("Midnight", (.05,.12,.18))
oak = paint("Oak", (.43,.22,.12))
iron = paint("Iron", (.019,.021,.023))
brass = paint("Brass", (.55,.35,.14))


def form(name, xyz, size, mat, shape='box', bevel=.008):
    if shape=="cylinder":
        bpy.ops.mesh.primitive_cylinder_add(vertices=48, location=xyz)
    elif shape=="sphere":
        bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16, location=xyz)
    else:
        bpy.ops.mesh.primitive_cube_add(location=xyz)
    o = bpy.context.object
    o.name = name
    o.dimensions = size
    o.data.materials.append(mat)
    if bevel > 0 and shape != "sphere":
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        mod = o.modifiers.new("Edges", "BEVEL")
        mod.width, mod.segments = bevel, 3
    return o


form("Floor", (0,-1,-.05), (9,9,.10),sand)
form("Rear wall", (0,2.5,1.7), (8,.2,3.4),plaster)
form("Side wall", (-3,0,1.7), (.2,5,3.4),plaster)
form("Toe", (-.1,2,.06), (5.4,.56,.12),iron)
form("Cabinet", (-.1,2,.49), (5.6,.73,.79),blue)
form("Surface", (-.1,2,.91), (5.6,.8,.06),cream)
for i in range(8):
    x = -2.55+.7*i
    form("Front", (x,1.61,.49),(.69,.05,.78),blue)
    form("Handle", (x,1.575,.80),(.24,.027,.019),brass)
form("Return", (-2.53,.45,.44),(.74,2.42,.88),blue)
form("Side top", (-2.5,.45,.91),(.80,2.42,.06),cream)
for i in range(3):
    form("Side handle", (-2.141,-.37+i*.80,.80),(.022,.24,.019),brass)
for i in range(5):
    x = -2.58+.64*i
    form("Upper", (x,2.16,2.24),(.63,.46,1.06),oak)
form("Shelf", (1.55,2.22,1.73),(1.92,.36,.065),oak)
for i,h in enumerate((.23,.29,.17)):
    form("Pot", (.94+.33*i,2.14,1.76+h/2),(.21,.21,h),[cream,clay,cream][i],"cylinder")
form("Oven", (-.45,1.57,.48), (.68,.06,.59),iron)
form("Grip", (-.45,1.517,.64), (.5,.04,.03),brass)
form("Cooktop", (-.45,1.94,.95), (.78,.51,.02),iron)
form("Basin", (1.44,1.97,.95),(.78,.48,.02),iron)
form("Spout", (1.44,2.26,1.15),(.044,.044,.42),brass,"cylinder")
form("Faucet", (1.44,2.14,1.34),(.044,.29,.044),brass)
form("Table", (.15,-.11,.44), (1.75,.73,.88),clay)
form("Island countertop", (.15,-.15,.91), (2,.96,.06),cream)
for i in range(2):
    x = -.30+.9*i
    form("Stem", (x,-.87,.31),(.065,.065,.61),iron,"cylinder")
    form("Foot", (x,-.87,.02),(.42,.42,.04),iron,"cylinder")
    form("Seat", (x,-.87,.65),(.44,.44,.085),oak,"cylinder")
    form("Cord", (x,-.15,2.81),(.014,.014,1.18),iron,"cylinder")
    form("Pendant", (x,-.15,2.23),(.33,.33,.33),cream,"sphere")


def face(o, target):
    o.rotation_euler = (Vector(target)-o.location).to_track_quat('-Z','Y').to_euler()


for xyz, power, size in [((3,-1,3),340,3),((-1,-3,2.7),240,3),((-.6,1,3.1),80,1.8)]:
    bpy.ops.object.light_add(type='AREA',location=xyz)
    lamp = bpy.context.object
    lamp.data.energy, lamp.data.size = power, size
    face(lamp, (0,.8,.8))

bpy.ops.object.camera_add(location=(2.5,-4.9,1.73))
scene.camera = bpy.context.object
scene.camera.data.lens = 31
face(scene.camera, (-.14,.56,1.25))
bpy.ops.render.render(write_still=True)
