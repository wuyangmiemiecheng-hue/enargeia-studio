import { describe, it, expect } from 'vitest'
import { newChat, wb } from './core'
import { context, prepare, sameFrame, verifyChanges } from './agent'
import type { Attachment, MaterialReadback, Scene } from './types'

const oak: MaterialReadback = {
  name: 'Oak',
  kind: 'ramp',
  roughness: 0.56,
  color: [0.215, 0.113, 0.064],
  grain: true,
  sources: ['TEX_NOISE'],
  stops: [
    [0.082, 0.035, 0.015],
    [0.36, 0.188, 0.089],
  ],
}
const darker = {
  ...oak,
  name: 'Oak.001',
  color: [0.14, 0.06, 0.02],
  stops: [
    [0.04, 0.02, 0.01],
    [0.24, 0.1, 0.03],
  ],
}
const scene = (material: MaterialReadback, version: number) =>
  ({
    frame: 60,
    version,
    instance: 'first',
    camera: 'Shot',
    cameraId: 'c1',
    objects: [
      { id: 'a', name: 'Tall_02', material },
      { id: 'b', name: 'Unselected', material: oak },
    ],
  }) as Scene
const proposal = [{ op: 'material', id: 'a', color: darker.color }]
const changes = [
  { op: 'material', id: 'a', verified: true, unchangedOthers: true, beforeMaterial: oak, material: darker },
]
const original = scene(oak, 1)
const ref: Attachment = {
  name: 'Tall_02',
  path: 'p',
  role: 'view',
  view: 'camera',
  frame: 60,
  instance: 'first',
  camera: 'Shot',
  cameraId: 'c1',
  version: 1,
  image: true,
  shading: 'SOLID',
  colorManagement: 'AgX',
  colorProfile: { look: 'Medium' },
  previewSize: [800, 480],
  previewQuality: { engine: 'Workbench', antiAliasing: 'FXAA' },
  pose: { position: [1, 2, 3], rotation: [1, 0, 0], lens: 35 },
}
describe('R10 conversations', () => {
  it('keeps the empty workspace distinct from a project and blocks stale references', () => {
    const chat = newChat('A')
    chat.text = '我可以怎样改善采光？'
    const task = prepare(chat, null, 'local')
    expect(task.scene).toBeNull()
    expect(context(task)).toEqual({ refs: [] })
    chat.assets = [ref]
    expect(() => prepare(chat, null, 'local')).toThrow()
  })
  it('clears comparison on chat switch', () => {
    const first = wb.doc.active
    wb.comparison = [ref, { ...ref, version: 2 }]
    wb.update({ active: 'another' })
    expect(wb.comparison).toBeUndefined()
    wb.update({ active: first })
  })
  it('requires the same camera identity, pose, frame, display, resolution and adjacent versions', () => {
    const task = prepare({ ...newChat('A'), assets: [ref] }, original, 'project')
    const next = { ...ref, version: 2 }
    expect(sameFrame(ref, next, task)).toBe(true)
    for (const difference of [
      { version: 3 },
      { instance: 'other' },
      { frame: 61 },
      { cameraId: 'c2' },
      { shading: 'MATERIAL' },
      { pose: undefined },
      { pose: { ...ref.pose!, lens: 40 } },
      { previewSize: [900, 480] },
      { previewQuality: { engine: 'Cycles' } },
      { colorProfile: { look: 'High' } },
    ]) {
      expect(sameFrame(ref, { ...next, ...difference }, task)).toBe(false)
    }
  })
  it('reports procedural grain only when both material reads support it', () => {
    const verified = verifyChanges(proposal, changes, scene(darker, 2), original)
    expect(verified.stage).toBe('verified')
    expect(verified.text).toMatch(/Tall_02/)
    expect(verified.text).toMatch(/程序纹理|procedural/)
    const plain = { ...darker, kind: 'plain' as const, grain: false, stops: undefined }
    const before = { ...plain, color: [1, 1, 1] }
    const after = verifyChanges(
      proposal,
      [{ ...changes[0], material: plain, beforeMaterial: before }],
      scene(plain, 2),
      scene(before, 1),
    )
    expect(after.text).toMatch(/纯色|solid color/)
  })
  it('rejects a changed unselected material, a missing receipt flag and incorrect roughness', () => {
    const state = scene(darker, 2)
    state.objects[1].material = darker
    expect(() => verifyChanges(proposal, changes, state, original)).toThrow()
    expect(() =>
      verifyChanges(proposal, [{ ...changes[0], verified: false }], scene(darker, 2), original),
    ).toThrow()
    const drift = { ...darker, roughness: 0.9 }
    expect(() =>
      verifyChanges(proposal, [{ ...changes[0], material: drift }], scene(drift, 2), original),
    ).toThrow()
  })
})
