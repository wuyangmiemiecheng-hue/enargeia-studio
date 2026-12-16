import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, act } from '@testing-library/react'
import Timeline from './Timeline'
import { blank, useWorkbench, wb } from './core'
import type { Scene } from './types'

// Keep the R10 seek pump. Hold the first native packet until every input is dispatched.
const transport = vi.hoisted(() => ({ resume: undefined as (() => void) | undefined, sent: [] as number[] }))
vi.mock('./playback', () => ({
  transfer: async (_ticket: unknown, frame: number) => {
    transport.sent.push(frame)
    if (transport.sent.length === 1) await new Promise<void>((resolve) => { transport.resume = resolve })
    return { raw: {}, shared: false, release() {} }
  },
  prepare: () => ({ data: { pose: {} }, paint() {} }),
}))
vi.mock('@tauri-apps/api/core', async (original) => ({
  ...(await original<typeof import('@tauri-apps/api/core')>()), invoke: vi.fn(async () => ({})),
}))
function Panel() {
  useWorkbench()
  return <Timeline frame={wb.scene!.frame} playing={wb.playing} looping onLoop={() => {}} onPlay={() => {}}
    onSeek={(f) => wb.seek(f)} />
}
beforeEach(() => {
  transport.sent = []
  transport.resume = undefined
  wb.prefs.language = 'en'
  wb.doc = blank()
  wb.doc.page = 'animation'
  wb.mode = wb.viewMode
  wb.project = { id: '111', doc: wb.doc, path: 'fixture', name: '111' }
  wb.scene = { instance: 'i', version: 1, cameraId: 'c', camera: 'C', frame: 64, start: 1, end: 120, fps: 24 } as Scene
  vi.spyOn(wb, 'refresh').mockResolvedValue()
})
async function settle() {
  await act(async () => { transport.resume?.(); await wb.align() })
}
afterEach(async () => {
  cleanup()
  wb.clearProject()
  await settle()
  vi.restoreAllMocks()
})
function panel() {
  const ui = render(<Panel />)
  const slider = ui.getByRole('slider')
  const key = (key: string) => fireEvent.keyDown(slider, { key })
  const click = (name: string) => fireEvent.click(ui.getByRole('button', { name }))
  return { slider, key, click }
}
it('adds three rapid key steps while the displayed frame and readout stay at 64', async () => {
  const { key, slider } = panel()
  for (let i = 0; i < 3; i++) key('ArrowRight')
  expect(slider.getAttribute('aria-valuenow')).toBe('64')
  expect(wb.seekFrame).toBe(67)
  await settle()
  expect(transport.sent).toEqual([65, 67])
  expect(slider.getAttribute('aria-valuenow')).toBe('67')
})
it('accumulates button presses and a reversal without waiting for a paint', async () => {
  const { click } = panel()
  click('Next frame')
  click('Next frame')
  click('Previous frame')
  await settle()
  expect(wb.scene?.frame).toBe(65)
})
it('allows returning to frame one before the first move has painted', async () => {
  wb.scene!.frame = 1
  const { click } = panel()
  click('Next frame')
  click('Previous frame')
  await settle()
  expect(wb.scene?.frame).toBe(1)
})
it('clamps repeated presses and reverses at the last frame', async () => {
  wb.scene!.frame = 119
  const { key, click } = panel()
  key('ArrowRight')
  key('ArrowRight')
  click('Previous frame')
  await settle()
  expect(wb.scene?.frame).toBe(119)
})
it('uses an explicit target for page steps and direction changes', async () => {
  const { key } = panel()
  key('Home')
  key('PageUp')
  key('ArrowLeft')
  await settle()
  expect(wb.scene?.frame).toBe(24)
})
it.each(['playback', 'failure'])('ignores a speculative %s target', async (state) => {
  wb.playing = state === 'playback'
  wb.stall = wb.playing ? '' : 'failed packet'
  wb.seekFrame = 97
  const { key } = panel()
  key('ArrowRight')
  await settle()
  expect(wb.scene?.frame).toBe(65)
})
