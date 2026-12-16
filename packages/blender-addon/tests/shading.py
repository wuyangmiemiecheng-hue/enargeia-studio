# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exercise all Blender shading modes. Do not count a read-back alone as a valid image."""
import time
from pathlib import Path
from PIL import Image
from live import start, rpc, root, finish
import shutil

if __name__ == '__main__':
    start()
    try:
        print(rpc("state")["viewErrors"])
        rpc("views",dict(mode="scene"))
        rpc("seek",dict(frame=60))
        for mode in ("SOLID","WIREFRAME","MATERIAL","RENDERED","SOLID"):
            rpc("shade",dict(view="scene", shading=mode))
            time.sleep(2.5 if mode in ("MATERIAL","RENDERED") else .25)
            s = rpc("state")
            print(mode, s['shading'],s['viewErrors'])
            cap = rpc("capture",dict(view="scene", frame=60))
            img = Image.open(cap['path'])
            print(img.getextrema())
            shutil.copyfile(cap['path'],root/(mode+".png"))
    finally:
        finish()
