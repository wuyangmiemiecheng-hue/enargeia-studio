# SPDX-FileCopyrightText: 2026 五羊咩咩成
# SPDX-License-Identifier: GPL-3.0-or-later
"""Two edits, two undos in disposable graphical Blender. Each render snapshot is optional."""
import argparse
import hashlib
import json
from pathlib import Path
import os
import live
from live import start, finish, rpc

def run(snapshots):
    samples=[]
    start()
    try:
        rpc('views', {'mode':'dual'})
        rpc('seek', {'frame':60})
        def sample(label):
            state=rpc('state')
            m=next(o for o in state['objects'] if o['name']=='Tall_03')
            samples.append(dict(label=label,version=state['version'],width=state['width'],
                                frame=state['frame'],color=m['material']['color'],id=m['id']))
            return samples[-1]
        def snapshot(name):
            if snapshots:
                rpc('snapshot', {'path':str(live.root/(name+'.blend'))})
        a=sample('initial')
        snapshot('HD')
        snapshot('UHD')
        rpc('mcp_apply',dict(version=a['version'],operations=[
            dict(op='material',id=a['id'],color=[.117,.155,.12])]))
        b=sample('recolored')
        rpc('camera',dict(version=b['version'],width=800,height=450))
        c=sample('resized')
        snapshot('contrast')
        rpc('undo', dict(version=c['version']))
        d=sample('undo1')
        rpc('undo', dict(version=d['version']))
        e=sample('undo2')
        ok=(a['color']!=b['color'] and a['width']!=800 and c['width']==800 and
            d['color']==b['color'] and d['width']==a['width'] and e['color']==a['color'] and
            e['width']==a['width'] and all(s['frame']==60 for s in samples))
        if not ok:
            rpc('undo', dict(version=e['version']))
            sample('diagnose3')
        return dict(bridge=hashlib.sha256((live.addon/'bridge.py').read_bytes()).hexdigest(),
                    snapshots=snapshots,ok=ok,samples=samples)
    finally:
        finish()

if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('--installed',action='store_true')
    ap.add_argument('--snapshots',action='store_true')
    ap.add_argument('--output',required=True,type=Path)
    args=ap.parse_args()
    if args.installed:
        live.addon=Path(os.environ['LOCALAPPDATA'])/'Enargeia'/'addon'
    result=run(args.snapshots)
    with args.output.open('x',encoding='utf-8') as f:
        json.dump(result,f,indent=2)
    print('undo matches edits',result['ok'])
    assert result['ok']
