// Isolated UI tests. Native queue and Blender acceptance are tracked separately.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act, cleanup, render } from '@testing-library/react'
import { invoke } from '@tauri-apps/api/core'
import { blank, wb } from './core'
import { trialIsStale, describeJob, FramePreview, orderedFrames, testFrames, testHistory } from './Render'
import type { Job, Project, Scene, Setup } from './types'

vi.mock('@tauri-apps/api/core', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@tauri-apps/api/core')>()),
  invoke: vi.fn(),
}))
const invokeTest = vi.mocked(invoke)
function job(id: string, state: string, project = 'A', camera = 'Cam'): Job {
  return {
    id,
    state,
    project,
    name: id,
    version: 7,
    path: 'test',
    completed: 0,
    total: 4,
    settings: {
      camera,
      frames: [120, 60, 1, 43],
      start: 1,
      end: 120,
      width: 1920,
      height: 1080,
      fps: 24,
      name: id,
      samples: 1,
      engine: 'BLENDER_EEVEE',
      format: 'png',
      device: 'CPU',
      denoise: false,
      motionBlur: false,
      transparent: false,
    },
  }
}
const source: Project = { id: 'A', name: 'Same name', path: 'a', doc: blank() }
const current: Project = { id: 'B', name: 'Same name', path: 'b', doc: blank() }
beforeEach(() => {
  wb.project = current
  wb.setup = { projects: [source, current] } as Setup
  wb.doc = blank()
  wb.jobs = []
  wb.renderAlerts = []
  wb.prefs.language = 'en'
})
afterEach(() => {
  cleanup()
  wb.clearProject()
  wb.dialog()
  vi.restoreAllMocks()
  invokeTest.mockReset()
})

describe('Render notifications', () => {
  it('reports terminal transitions once and discards a removed job', () => {
    const old = job('old', 'done')
    wb.receiveJobs([old, job('a', 'rendering'), job('b', 'queued')])
    expect(wb.renderAlerts).toEqual([])
    const update = [job('b', 'error'), job('a', 'done'), old]
    wb.receiveJobs(update)
    wb.receiveJobs(update)
    expect(wb.renderAlerts).toEqual(['b', 'a'])
    wb.dismissRender('b')
    wb.receiveJobs(update)
    expect(wb.renderAlerts).toEqual(['a'])
    wb.receiveJobs([old])
    expect(wb.renderAlerts).toEqual([])
  })
  it('ignores foreground completions and only repeats a failure after another run', () => {
    wb.doc.page = 'render'
    wb.receiveJobs([job('a', 'queued'), job('b', 'rendering', 'B')])
    wb.receiveJobs([job('a', 'error'), job('b', 'done', 'B')])
    expect(wb.renderAlerts).toEqual(['a'])
    wb.receiveJobs([job('a', 'rendering')])
    expect(wb.renderAlerts).toEqual([])
    wb.receiveJobs([job('a', 'error')])
    expect(wb.renderAlerts).toEqual(['a'])
  })
  it('uses the stable project ID and waits for unsaved edits before switching', async () => {
    const done = job('shot', 'done')
    wb.jobs = [done]
    wb.renderAlerts = [done.id]
    wb.scene = { dirty: true } as Scene
    wb.chat.text = 'Draft B'
    vi.spyOn(wb, 'detect').mockResolvedValue()
    vi.spyOn(wb, 'refresh').mockResolvedValue()
    await wb.openRender(done)
    expect(wb.modal).toBe('exit')
    expect(wb.chat.text).toBe('Draft B')
    expect(wb.project).toBe(current)
    expect(wb.renderFocus).toBeUndefined()
    expect(wb.renderAlerts).toEqual([done.id])
    wb.dialog()
    expect(invokeTest).not.toHaveBeenCalled()
    await wb.openRender(done)
    invokeTest.mockImplementation(async (_, payload) =>
      (payload as { action: string }).action === 'open' ? structuredClone(source) : undefined,
    )
    await wb.proceed(true)
    expect(invokeTest).toHaveBeenCalledWith('workbench', {
      action: 'open',
      args: { id: 'A', blender: undefined },
    })
    expect(wb.project?.id).toBe('A')
    expect(wb.doc.page).toBe('render')
    expect(wb.chat.text).toBe('')
    expect(wb.renderFocus).toEqual({ project: 'A', id: 'shot' })
  })
  it('keeps the active project open if the source has moved', async () => {
    const failed = job('shot', 'error')
    wb.jobs = [failed]
    wb.setup!.projects = [{ ...source, missing: true }, current]
    vi.spyOn(wb, 'detect').mockResolvedValue()
    await wb.openRender(failed)
    expect(wb.modal).toBe('recent')
    expect(wb.project).toBe(current)
    expect(invokeTest).not.toHaveBeenCalled()
  })
})
describe('Versioned test renders', () => {
  it('sorts preview frame numbers the same way as the render worker', () => {
    const latest = job('test', 'done')
    expect(testFrames('120, 60, F001,43,60', latest.settings)).toEqual([1, 43, 60, 120])
    expect(orderedFrames(latest)).toEqual([1, 43, 60, 120])
    expect(latest.settings.frames?.[0]).toBe(120)
    expect(describeJob({ ...latest, elapsedMs: 2120 })).toBe('v7 · Cam · 1920 × 1080 · EEVEE · 2.12 s')
    expect(describeJob(latest)).toBe('v7 · Cam · 1920 × 1080 · EEVEE')
  })
  it('preserves only matching earlier tests when a newer request fails', () => {
    const old = job('old', 'done'),
      failed = job('failed', 'error')
    const movie = job('delivery', 'done')
    delete movie.settings.frames
    const jobs = [failed, movie, job('foreign', 'done', 'B'), job('other', 'done', 'A', 'Cam2'), old]
    expect(testHistory(jobs, 'A', 'Cam')).toEqual({ success: old, failed })
    const retry = job('retry', 'done')
    expect(testHistory([retry, ...jobs], 'A', 'Cam')).toEqual({ success: retry, failed: undefined })
    expect(testHistory(jobs.slice(0, -1), 'A', 'Cam').success).toBeUndefined()
  })
  it('drops out-of-order frames, clears stale pixels and reports a failed read', async () => {
    let resolve!: (v: unknown) => void
    invokeTest.mockImplementationOnce(() => new Promise((r) => (resolve = r)))
    const view = render(<FramePreview id="A" frame={1} name="A" />)
    invokeTest.mockResolvedValueOnce({ dataUrl: 'frame-60' })
    view.rerender(<FramePreview id="A" frame={60} name="A" />)
    expect((await view.findByRole('img')).getAttribute('alt')).toBe('A · F060')
    await act(async () => resolve({ dataUrl: 'late-1' }))
    expect(view.getByRole('img').getAttribute('src')).toBe('frame-60')
    invokeTest.mockRejectedValueOnce('missing')
    view.rerender(<FramePreview id="B" frame={60} name="B" />)
    expect(view.queryByRole('img')).toBeNull()
    expect((await view.findByRole('alert')).textContent).toContain('missing')
  })
})

it('marks historical test frames stale on camera, revision, projection, device or list changes',()=>{
  const j=job('trial','done')
  const list='1,43,60,120'
  expect(trialIsStale(j,7,j.settings,list)).toBe(false)
  expect(trialIsStale(j,8,j.settings,list)).toBe(true)
  expect(trialIsStale(j,7,j.settings,'1,120')).toBe(true)
  for(const delta of [{cameraId:'new'},{camera:'B'},{fps:30},{width:512},{device:'GPU' as const},{samples:64},{transparent:true}]){
    expect(trialIsStale(j,7,{...j.settings,...delta},list)).toBe(true)
  }
})
