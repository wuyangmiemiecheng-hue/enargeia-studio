# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
import bpy,gpu,ctypes,os,numpy as np,time
from pathlib import Path
D=Path(__file__).parent/'tmp'
assert Path(os.environ["TEMP"]).resolve() == D.resolve(), "Use the isolated test TEMP"
assert Path(bpy.data.filepath).parent.resolve() == D.resolve()
start=time.monotonic()
def log(*args):
    with (D/'probe.log').open('a') as f: print('%.3f'%(time.monotonic()-start),*args,file=f)
def hide():
    user32=ctypes.windll.user32
    def cb(wnd,param):
        p=ctypes.c_uint()
        user32.GetWindowThreadProcessId(wnd,ctypes.byref(p))
        if p.value==os.getpid() and user32.IsWindowVisible(wnd): log('hide',wnd,user32.ShowWindow(wnd,0))
        return True
    user32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_int,ctypes.c_void_p,ctypes.c_void_p)(cb),0)
b=bpy.context
count=0
def draw():
    global count
    count+=1
    try:
        fb=gpu.state.active_framebuffer_get()
        v=gpu.state.viewport_get()
        buf=fb.read_color(*v,4,0,'UBYTE')
        ar=np.asarray(buf)
        log('frame',count,v,ar.shape,ar.dtype,ar.mean(),ar.std(),b.region_data.view_perspective)
        if count<8: (D/('p%d.rgba'%count)).write_bytes(ar[::-1].tobytes())
    except Exception as e: log('draw failed',e)
def init():
    a=next(a for a in b.screen.areas if a.type=='VIEW_3D')
    log(bpy.app.version,a.width,a.height,gpu.platform.backend_type_get())
    with b.temp_override(area=a,region=next(r for r in a.regions if r.type=='WINDOW')):
        log('split',bpy.ops.screen.area_split(direction='VERTICAL',factor=.55))
    bpy.types.SpaceView3D.draw_handler_add(draw,(),'WINDOW','POST_PIXEL')
    bpy.app.timers.register(loop,first_interval=.2)
n=0
def loop():
    global n
    n+=1
    if n==3:hide()
    for i,a in enumerate([a for a in b.screen.areas if a.type=='VIEW_3D']):
        if i==1:
            s=a.spaces.active
            s.region_3d.view_perspective='CAMERA'
            s.region_3d.view_camera_zoom=10
            s.overlay.show_overlays=False
        a.tag_redraw()
    if n>10:
        log('done',count);bpy.ops.wm.quit_blender()
        return
    return .2
bpy.app.timers.register(init,first_interval=.8)
