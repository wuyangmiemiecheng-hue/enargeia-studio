import { describe, it, expect } from 'vitest'
import { confirmation, context, prepare, validate, selectionIds, requireScope } from './agent'
import { newChat } from './core'
import type { Scene } from './types'

const makeScene = (n = 2) => {
  const objects = Array.from({ length: n }, (_, i) => ({
    id: String(i).padStart(32, '0'),
    name: '独立柜体.' + i,
    type: 'MESH',
    position: [i, 0, 0],
    dimensions: [1, 1, 1],
    material: { name: '色卡', color: [0.4, 0.5, 0.6], roughness: 0.6, kind: 'plain' as const },
  }))
  return {
    instance: '123', frame: 2, version: 1, camera: 'Shot', cameraId: 'c', objects, cameras: ['Shot'],
    selected: objects[n-1],
  } as unknown as Scene
}
const draft = () => ({...newChat('A'), text: '只改这个'})
describe('R11 project discussion', () => {
  it('blocks a missing or duplicated bare selection, permits reselection without changing targets', () => {
    const s = makeScene()
    const t = prepare(draft(),s,'a')
    s.selected = s.objects[0]
    validate(t,s)
    expect(t.scene.selected?.id).toEqual(s.objects[1].id)
    expect(() => validate(t,{...s,objects:[s.objects[0]]})).toThrow()
    expect(() => validate(t,{...s,objects:[...s.objects,s.objects[1]]})).toThrow()
  })
  it('bounds large scene context and retains selected details outside the preview window', () => {
    const s = makeScene(12000)
    const t = prepare(draft(),s,'a')
    const ctx = context(t)
    const bytes = new TextEncoder().encode(JSON.stringify(ctx)).length
    console.log('UTF-8 scene bytes', bytes)
    expect(bytes).toBeLessThan(160 * 1024)
    expect(ctx.selected).toEqual(s.selected)
    expect(JSON.stringify(t).length).toBeLessThan(200000)
  })
  it('blocks idless camera or create edits and honours explicit expansion', () => {
    const s = makeScene()
    const t = prepare(draft(), s, 'a')
    const allowed = s.objects[1].id
    const outside = s.objects[0].id
    expect(selectionIds(t)).toEqual([allowed])
    expect(() => requireScope(t, [{op:'material', id:allowed}])).not.toThrow()
    for (const op of [{op:'create'}, {op:'camera',id:allowed}, {op:'move',id:outside}])
      expect(() => requireScope(t, [op])).toThrow()
    expect(() => requireScope({...t,expandSelection:true}, [{op:'move',id:outside}])).not.toThrow()
    const view = {name:'view',path:'abc',role:'view',frame:2,camera:'Shot',cameraId:'c',instance:'123',version:1,image:true,selected:s.objects[1]}
    const attached = prepare({...draft(),assets:[view]}, s,'a')
    expect(() => requireScope({...attached,expandSelection:true}, [{op:'move',id:outside}])).toThrow()
  })
  it('blocks edits during read-only discussion and warns about oversized text before opening a thread', () => {
    const t = prepare({...draft(),text:'请只回答物体数量'},makeScene(),'a')
    expect(t.discussion).toBe(true)
    expect(() => requireScope(t,[{op:'material', id:t.scene.selected!.id}])).toThrow()
    expect(confirmation(t).overLimit).toBe(false)
    expect(confirmation({...t,text:'图'.repeat(720000)}).overLimit).toBe(true)
  })
  it('keeps a text-named target in the summary and catches changed material', () => {
    const s = makeScene(300)
    const t = prepare({...draft(),text:'独立柜体.233 在哪里？'},s,'a')
    expect(t.scene.objects.some(o=>o.name==='独立柜体.233')).toBe(true)
    expect(context(t).objectListPartial).toBe(true)
    s.objects[299].material!.roughness = 0.7
    expect(() => validate(t,s)).toThrow()
  })
})
