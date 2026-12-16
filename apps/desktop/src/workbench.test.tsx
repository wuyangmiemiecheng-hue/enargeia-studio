// Unit tests only. End-to-end acceptance requires a native session and real services.
import { describe, it, expect } from 'vitest'
import { render } from '@testing-library/react'
import { blank, newChat, wb } from './core'
import { prepare, context, validate, summarizeMotion } from './agent'
import { sendKey } from './Chat'
import { pixels } from './Viewport'
import { testFrames } from './Render'
import { Advanced, dimensions, lensForAngle } from './Camera'
import { F } from './ui'
import { Thumb } from './assets'
import type { Attachment, Scene, RenderSettings } from './types'
const door = {
  id: '017855fb576b418fbb3f9af4da5c684e',
  name: 'Tall_03',
  type: 'MESH',
  position: [1, 2, 3],
  dimensions: [0.1, 2, 1],
}
function sample() {
  const s = {
    frame: 61,
    start: 1,
    end: 120,
    camera: 'Shot.01',
    version: 1,
    instance: 'test',
    selected: null,
    objects: [door],
  } as unknown as Scene
  const a: Attachment = {
    role: 'view',
    frame: 60,
    camera: s.camera,
    view: 'camera',
    instance: s.instance,
    version: s.version,
    path: 'private',
    name: door.name,
    image: true,
    selected: door,
    box: [0.2, 0.3, 0.6, 0.7],
  }
  const c = newChat('test')
  c.assets.push(a)
  const task = prepare(c, s, 'project')
  return { task, s, a }
}
describe('Message preparation', () => {
  it('holds the original frame, identity, and box across a selection change', () => {
    const { task, s, a } = sample()
    a.box![0] = 1
    s.frame = 1
    expect(task.scene.frame).toBe(60)
    expect(task.scene.selected?.id).toBe(door.id)
    expect(task.assets[0].box?.[0]).toBe(0.2)
    expect(JSON.stringify(context(task))).not.toContain('private')
  })
  it('freezes a bounded camera path including both endpoints', () => {
    const poses = Array.from({ length: 10000 }, (_, i) => ({
      frame: i + 1, position: [0, 0, i], rotation: [1, 2, 3], lens: 35,
    }))
    const path = summarizeMotion(poses)
    poses[0].position[2] = -1
    expect(path).toHaveLength(17)
    expect(path[0].position[2]).toEqual(0)
    expect(path[16].frame).toEqual(10000)
    expect(summarizeMotion([])).toEqual([])
    expect(summarizeMotion([poses[0]])).toEqual([poses[0]])
  })
  it('accepts a rename with one matching ID', () => {
    const { task, s } = sample()
    s.objects = [{ ...door, name: 'renamed' }]
    expect(() => validate(task, s)).not.toThrow()
  })
  it('rejects duplicate and replaced objects', () => {
    const { task, s } = sample()
    s.objects = [door, door]
    expect(() => validate(task, s)).toThrow()
    s.objects = [{ ...door, id: 'replacement' }]
    expect(() => validate(task, s)).toThrow()
  })
  it.each(['instance', 'version', 'camera'])('rejects mismatched %s', (k) => {
    const { task, s } = sample()
    expect(() => validate(task, { ...s, [k]: 'changed' })).toThrow()
  })
  it('rejects unreadable attachments and blank messages', () => {
    const { s } = sample()
    const c = newChat('test')
    expect(() => prepare(c, s, 'project')).toThrow()
    c.assets.push({ name: 'model.blend', role: 'file', path: 'private' })
    expect(() => prepare(c, s, 'project')).toThrow()
  })
  it('does not share drafts between projects', () => {
    const a = blank(),
      b = blank()
    a.sessions[0].text = 'draft'
    expect(a.active).not.toBe(b.active)
    expect(b.sessions[0].text).toBe('')
  })
  it('excludes IME composition, keyCode 229 and Shift+Enter', () => {
    const input = { key: 'Enter', shiftKey: false, keyCode: 13, isComposing: false }
    expect(sendKey(input)).toBe(true)
    for (const mode of [{ shiftKey: true }, { isComposing: true }, { keyCode: 229 }, { key: 'Delete' }])
      expect(sendKey({ ...input, ...mode })).toBe(false)
  })
  it('never injects a file label as markup', () => {
    const { a } = sample()
    const view = render(<Thumb file={{ ...a, image: false, name: '<script>' }} />)
    expect(view.getByText('FILE')).toBeTruthy()
    expect(view.container.querySelector('script')).toBeNull()
  })
})
describe('Frame transport and rendering', () => {
  it('validates little endian RGBA payload and signed frame', () => {
    const data = new ArrayBuffer(24)
    new Int32Array(data).set([3, 2, 1, -42])
    const frame = pixels(data)!
    expect(frame.data.length).toBe(8)
    expect(frame.frame).toBe(-42)
    expect(frame.gen).toBe(3)
    expect(() => pixels(data.slice(0, -1))).toThrow()
    expect(pixels(new ArrayBuffer(0))).toBeUndefined()
  })
  it('handles nonstandard frame ranges', () => {
    const settings = { start: 53, end: 907 } as RenderSettings
    expect(testFrames('F053，150 907,150', settings)).toEqual([53, 150, 907])
    expect(() => testFrames('52', settings)).toThrow()
    expect(() => testFrames('66.5', settings)).toThrow()
    expect(F(1205)).toBe('F1205')
  })
  it('derives focal length from the same camera projection', () => {
    expect(lensForAngle(31, 60, 60)).toBeCloseTo(31)
    expect(lensForAngle(50, 90, 60)).toBeCloseTo(86.60254)
    expect(() => lensForAngle(50, 90, 180)).toThrow()
  })
  it('keeps the long edge when switching aspect ratio', () => {
    expect(dimensions(3840, 2160, '9:16')).toEqual({ width: 2160, height: 3840 })
    expect(dimensions(900, 1600, '1:1')).toEqual({ width: 1600, height: 1600 })
  })
  it('permits only the approved agent callback during an active turn', async () => {
    const { s } = sample()
    wb.scene = s
    wb.streaming = true
    let count = 0
    try {
      await expect(wb.write('undo')).rejects.toBeTruthy()
      await wb.write('apply', { operations: [] }, null, s.version, async () => {
        count++
      })
      expect(count).toBe(0)
      expect(wb.modal).toBe('approve')
      await wb.approval!.perform()
      expect(count).toBe(1)
    } finally {
      wb.approval = undefined
      wb.dialog()
      wb.streaming = false
      wb.scene = undefined
    }
  })
  it('blocks read-only changes before invoking IPC', async () => {
    const prior = wb.prefs.permission
    wb.prefs.permission = 'read'
    try {
      await expect(wb.write('delete', { id: door.id }, null, 1)).rejects.toBeTruthy()
    } finally {
      wb.prefs.permission = prior
    }
  })
})

describe('Advanced camera controls', () => {
  it.each([['LENS_KEYS',true],['DRIVER',true],['TRACK_TO',false]] as const)(
    'honors camera constraint %s for the lens field',
    (constraint,locked) => {
      const {s}=sample()
      const saved=wb.scene
      Object.assign(s,{constraints:[constraint],position:[0,0,0],rotation:[0,0,0],lens:31,
        sensor:36,shiftX:0,shiftY:0,clipStart:.1,clipEnd:100,aperture:2.8,focusDistance:2,
        width:960,height:540,fps:24,projection:'PERSP',dof:false})
      wb.scene=s
      try{
        const view=render(<Advanced s={s}/>)
        const input=view.container.querySelector('input.w-24') as HTMLInputElement
        expect(input.disabled).toEqual(locked)
        expect(!!input.title).toEqual(locked)
        view.unmount()
      }finally{wb.scene=saved}
    },
  )
})
