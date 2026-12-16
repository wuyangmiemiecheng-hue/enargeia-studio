import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { wb } from './core'
import { sameShot } from './assets'
import { FocusGesture, lensLock } from './Camera'
import type { Project, Scene } from './types'

vi.mock('@tauri-apps/api/core', async (load) => ({
  ...(await load<typeof import('@tauri-apps/api/core')>()),
  invoke: vi.fn(),
}))

describe('manual focus arbitration with delayed IPC (unit only)', () => {
  const rpc = vi.mocked(invoke)
  const scene = { version: 4, instance: 'i', cameraId: 'a', camera: 'A', lens: 31 } as Scene
  const gesture = () => new FocusGesture(scene, 'project')
  const actions = () => rpc.mock.calls.map(([, payload]) => (payload as { action: string }).action)
  beforeEach(() => {
    wb.project = { id: 'project' } as Project
    wb.scene = { ...scene }
    wb.prefs.permission = 'ask'
    vi.spyOn(wb, 'refresh').mockResolvedValue()
    rpc.mockReset().mockResolvedValue(scene)
  })
  afterEach(() => {
    vi.restoreAllMocks()
    wb.clearProject()
  })
  it('coalesces pending changes, verifies final lens once and never grants generic approval', async () => {
    const edit = gesture()
    let release = () => {}
    const delayed = new Promise((ok) => { release = () => ok({ ...scene, lens: 32 }) })
    rpc.mockResolvedValueOnce(scene).mockReturnValueOnce(delayed)
      .mockResolvedValueOnce({ ...scene, lens: 64, version: 5 })
    const work = edit.process()
    edit.move(32)
    await vi.waitFor(() => expect(actions()).toEqual(['lens_begin', 'lens_preview']))
    for (let i = 33; i <= 64; i++) edit.move(i)
    edit.end(true)
    expect(actions()).toHaveLength(2)
    release()
    await work
    expect(actions()).toEqual(['lens_begin', 'lens_preview', 'lens_commit'])
    const final = rpc.mock.calls[2][1] as { args: Record<string, unknown> }
    expect(final.args).toMatchObject({ lens: 64, instance: 'i', project: 'project', version: 4, cameraId: 'a' })
    expect(final.args).not.toHaveProperty('approved')
    expect(wb.approval).toBeUndefined()
    expect(wb.lensBusy).toBe(false)
  })
  it('cancels an unchanged gesture and ignores repeated release', async () => {
    const edit = gesture()
    const work = edit.process()
    edit.end(true)
    edit.end(true)
    await work
    expect(actions()).toEqual(['lens_begin', 'lens_cancel'])
  })
  it('cancels after capture loss, even while opening', async () => {
    const edit = gesture()
    const work = edit.process()
    edit.move(70)
    edit.end(false)
    edit.end(true)
    await work
    expect(actions()).toEqual(['lens_begin', 'lens_cancel'])
  })
  it('never commits to a different camera with the same name', async () => {
    const edit = gesture()
    const work = edit.process()
    await vi.waitFor(() => expect(actions()).toEqual(['lens_begin']))
    wb.scene = { ...scene, cameraId: 'b' }
    edit.move(57)
    edit.end(true)
    await work
    expect(actions()).toEqual(['lens_begin', 'lens_cancel'])
  })
  it('never starts while read-only', async () => {
    wb.prefs.permission = 'read'
    await expect(gesture().process()).rejects.toThrow()
    expect(actions()).not.toContain('lens_begin')
    expect(wb.lensBusy).toBe(false)
  })
})

it('uses stable camera IDs for renamed poses and refuses to guess old bindings', () => {
  const original = { cameraId: 'one', camera: 'A' }
  const renamed = { ...original, camera: 'B' }
  const duplicate = { ...original, cameraId: 'two' }
  expect(sameShot(original, renamed)).toBe(true)
  expect(sameShot(original, duplicate)).toBe(false)
  expect(sameShot({}, {})).toBe(false)
  for (const lock of ['LENS_KEYS', 'NLA', 'DRIVER', 'SHARED', 'AMBIGUOUS', 'LINKED', 'PROJECTION'])
    expect(lensLock({ constraints: [], lensLock: lock })).toBeTruthy()
  expect(lensLock({ constraints: ['TRACK_TO'], lensLock: '' })).toBe('')
})
