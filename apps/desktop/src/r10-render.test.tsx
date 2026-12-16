import { cleanup, fireEvent, render } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { wb, blank } from './core'
import { Render, activeTest, initial, job, loadJobs } from './Render'
import type { Job, Scene } from './types'

vi.mock('@tauri-apps/api/core', async (base) => ({
  ...(await base<typeof import('@tauri-apps/api/core')>()),
  invoke: vi.fn(),
}))
vi.mock('./Viewport', () => ({ Viewport: () => null }))
const api = vi.mocked(invoke)
const a = {
  instance: 'i',
  camera: 'A',
  cameraId: 'alpha',
  width: 384,
  height: 216,
  fps: 24,
  start: 57,
  end: 64,
  frame: 60,
  cameras: ['A', 'B'],
  version: 1,
} as Scene
const b = {
  ...a,
  camera: 'B',
  cameraId: 'beta',
  width: 216,
  height: 384,
  fps: 30,
  start: 73,
  end: 78,
  frame: 73,
}
function queued(id: string): Job {
  return {
    id,
    project: 'p',
    name: 'Test',
    state: 'queued',
    completed: 0,
    total: 2,
    version: 1,
    path: 'preview',
    settings: { ...initial(a, {}), format: 'png', frames: [57, 64] },
  }
}
beforeEach(() => {
  wb.prefs.language = 'en'
  wb.project = { id: 'p', name: 'Sample', path: '', doc: blank() }
  wb.doc = blank()
  wb.jobs = []
  wb.scene = a
})
afterEach(() => {
  cleanup()
  wb.clearProject()
  wb.jobs = []
  api.mockReset()
})
it('binds presets to camera identity and rebases geometry, range and test list after shot edits', () => {
  const saved = { ...initial(a, {}), width: 1920, height: 1080, samples: 32, testList: '57,64' }
  const presets = { 'camera:alpha': saved, A: saved }
  expect(initial({ ...a, camera: 'Renamed' }, presets)).toMatchObject({
    camera: 'Renamed',
    width: 1920,
    height: 1080,
    samples: 32,
  })
  expect(initial(b, presets)).toMatchObject({
    camera: 'B',
    width: 216,
    height: 384,
    fps: 30,
    start: 73,
    end: 78,
    samples: 8,
  })
  expect(initial({ ...b, camera: 'A' }, presets)).toMatchObject({ samples: 8, width: 216, height: 384 })
  expect(initial({ ...a, start: 77, end: 79 }, presets)).toMatchObject({
    width: 384,
    height: 216,
    start: 77,
    end: 79,
    samples: 32,
    testList: undefined,
  })
})
it('never hides the last remaining duplicate or restores a removed receipt from an old poll', async () => {
  const stale = [queued('a'), queued('b')]
  wb.jobs = stale
  let release!: (jobs: Job[]) => void
  api
    .mockImplementationOnce(
      () =>
        new Promise<Job[]>((resolve) => {
          release = resolve
        }),
    )
    .mockResolvedValueOnce({})
    .mockResolvedValueOnce([stale[1]])
  const old = loadJobs()
  await job('a', 'remove')
  expect(wb.jobs.map((j) => j.id)).toEqual(['b'])
  release(stale)
  await old
  expect(wb.jobs.map((j) => j.id)).toEqual(['b'])
  expect(activeTest(wb.jobs, 'p', 1, initial(a, {}), '64,57')?.id).toEqual('b')
  api.mockRejectedValueOnce('Stop the job first')
  await expect(job('b', 'remove')).rejects.toEqual('Stop the job first')
  expect(wb.jobs[0].id).toEqual('b')
  api.mockResolvedValueOnce({}).mockResolvedValueOnce([])
  await job('b', 'remove')
  expect(activeTest(wb.jobs, 'p', 1, initial(a, {}), '64,57')).toBeUndefined()
})
it('keeps a test independent from the full output and a same-name replacement', () => {
  const test = queued('a')
  const output = { ...test, id: 'movie', settings: { ...test.settings, frames: undefined } }
  expect(activeTest([output], 'p', 1, initial(a, {}), '57,64')).toBeUndefined()
  expect(activeTest([test], 'p', 1, initial({ ...a, cameraId: 'replacement' }, {}), '57,64')).toBeUndefined()
  expect(activeTest([output, test], 'p', 1, initial(a, {}), 'F064,57,57')?.id).toEqual('a')
})
it('requires explicit acknowledgement on both buttons and rechecks changed risks', () => {
  wb.scene = { ...a, renderRisks: ['compositor', 'markers', 'high-bit-depth'] }
  const ui = render(<Render />)
  const controls = () =>
    ['Render test frames', 'Add to queue'].map(
      (name) => (ui.getByRole('button', { name }) as HTMLButtonElement).disabled,
    )
  expect(controls()).toEqual([true, true])
  expect(ui.getByRole('alert').textContent).toContain('High bit depth')
  fireEvent.click(ui.getByText('Accept these output limits'))
  expect(controls()).toEqual([false, false])
  wb.scene = { ...a, renderRisks: ['multiview'] }
  ui.rerender(<Render />)
  expect(controls()).toEqual([true, true])
  expect(api).not.toHaveBeenCalled()
})
