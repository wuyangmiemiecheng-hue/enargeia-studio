import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { acceptsFrame, pixels } from './Viewport'

const target = { instance: 'local', camera: 'Shot.01', version: 2, frame: 60 }

describe('Viewport frame ordering', () => {
  it('rejects unbound legacy data and unknown headers on a live surface', () => {
    const legacy = new ArrayBuffer(20)
    new Int32Array(legacy).set([7, 1, 1, 60])
    expect(acceptsFrame(pixels(legacy), target, 'camera', 1)).toBe(false)
    const unknown = new ArrayBuffer(340)
    new Int32Array(unknown).set([7, 1, 1, 60])
    expect(() => pixels(unknown)).toThrow(/protocol/)
  })

  it('rejects delayed, foreign and duplicate frames even during playback', () => {
    const source = { ...target, view: 'camera' }
    const value = { source, gen: 100, frame: 60, width: 1, height: 1, data: new Uint8ClampedArray(4) }
    expect(acceptsFrame(value, target, 'camera', 99)).toBe(true)
    expect(acceptsFrame(value, target, 'camera', 100)).toBe(false)
    expect(acceptsFrame(value, target, 'camera', 101, 60, true)).toBe(false)
    expect(acceptsFrame(value, target, 'camera', 99, 61)).toBe(false)
    expect(acceptsFrame(value, target, 'scene', 99)).toBe(false)
    for (const invalid of [{ camera: 'Shot.02' }, { version: 3 }, { instance: 'other' }, { frame: 1 }]) {
      expect(acceptsFrame(value, { ...target, ...invalid }, 'camera', 90, 2, true)).toBe(false)
    }
  })

  const folder = process.env.WB_T25_FRAMES
  if (folder) {
    it('injects reordered real camera surfaces after 20 seeks, camera switch and undo', () => {
      function read(name) {
        const raw = readFileSync(join(folder, name + '.rgba'))
        return pixels(Uint8Array.from(raw).buffer)
      }
      const old = read('old'), late = read('late'), current = read('current'), scene = read('scene'),
        other = read('other'), undo = read('undo')
      const now = { ...current.source, frame: current.frame }
      const switched = { ...other.source, frame: other.frame }
      const restored = { ...undo.source, frame: undo.frame }
      expect(switched.camera).toBe('镜头.02')
      expect(now.camera).toBe(restored.camera)
      expect(old.gen).toBeLessThan(current.gen)
      expect(acceptsFrame(current, now, 'camera', old.gen)).toBe(true)
      expect(acceptsFrame(scene, now, 'scene', 0)).toBe(true)
      expect(acceptsFrame(scene, now, 'camera', 0)).toBe(false)
      expect(acceptsFrame(old, now, 'camera', current.gen)).toBe(false)
      expect(acceptsFrame(late, now, 'camera', old.gen)).toBe(false)
      expect(acceptsFrame(other, switched, 'camera', current.gen)).toBe(true)
      expect(acceptsFrame(current, switched, 'camera', 0)).toBe(false)
      expect(acceptsFrame(other, restored, 'camera', 0)).toBe(false)
      expect(acceptsFrame(current, restored, 'camera', 0)).toBe(false)
      expect(acceptsFrame(undo, restored, 'camera', other.gen)).toBe(true)
    })
  }
})
