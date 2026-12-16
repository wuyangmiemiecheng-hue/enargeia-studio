# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic relative image → working copy → snapshot + recovery → reopen check."""
import os
from pathlib import Path
import shutil
import subprocess
from PIL import Image

import live

src = live.root / '素材' / 'original.blend'
tex = src.parent / '色板.png'
src.parent.mkdir()
Image.new("RGB",(20,20),(140,70,45)).save(tex)
env = dict(os.environ, TEMP=str(live.root),TMP=str(live.root))


def blend(code,path=None):
    subprocess.run([live.exe, "-b","--factory-startup","--disable-autoexec",
                    *([str(path)] if path else []),"--python-exit-code","7",
                    "--python-expr","import bpy; from pathlib import Path;"+code],
                   check=True,env=env)


blend(f"im=bpy.data.images.load({str(tex)!r}); im.use_fake_user=True; im.filepath='//色板.png';"
      f"bpy.ops.wm.save_as_mainfile(filepath={str(src)!r},relative_remap=False)")
live.src = src
live.start(source=src)
try:
    state=live.rpc('state')
    target=next(o for o in state['objects'] if o['type']=='MESH')
    live.rpc('save')
    folder = live.root / 'isolated'
    folder.mkdir()
    shot = folder / 'snapshot.blend'
    deps = live.rpc('snapshot',dict(path=str(shot)))
    print(deps)
    assert [tex] == [Path(p) for p in deps['dependencies']]
    changed=live.rpc('move',dict(id=target['id'],version=state['version'],delta=[1,0,0]))
    for f in (live.main,shot,Path(changed['recovery'])):
        blend(f"im=bpy.data.images['色板.png'];"
              f"assert Path(bpy.path.abspath(im.filepath)).resolve()==Path({str(tex)!r});"
              "assert im.size[:]==(20,20)",f)
finally:
    live.finish()
print("PASS: relative image references reopened successfully")
