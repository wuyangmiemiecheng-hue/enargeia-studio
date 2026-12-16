import { afterEach, expect, it, vi } from 'vitest'
import { cleanup, render, fireEvent } from '@testing-library/react'
import { activeTest, TestButton } from './Render'
import { Receipt } from './Chat'
import { replayIntro, watchIntro } from './intro'
import { comparisonLabel } from './assets'
import type { Job } from './types'

afterEach(cleanup)
const sample: Job = {
  id: 'j1', name: 'test', state: 'queued', version: 7, project: 'A',
  completed: 0, total: 3, path: 'out',
  settings: {
    name: 'test', camera: 'Shot.01', frames: [1, 60, 120], start: 1, end: 120, width: 1920,
    height: 1080, fps: 24, samples: 1, engine: 'BLENDER_WORKBENCH', device: 'CPU',
    motionBlur: false, denoise: false, transparent: false, format: 'png',
  },
}
const find = (jobs: Job[]) =>
  activeTest(jobs, 'A', 7, { ...sample.settings, format: 'mp4', frames: undefined }, 'F060, 120, 1, 1')

it('the visible test button can submit again immediately after the last job is removed', () => {
  const submit = vi.fn()
  const btn = (jobs: Job[]) => <TestButton ticket={find(jobs)} busy={false} submit={submit} />
  const ui = render(btn([]))
  const idle = () => ui.getByRole('button', {name: /^(渲染试片|Render test frames)$/})
  fireEvent.click(idle())
  ui.rerender(btn([sample]))
  expect(ui.getByRole('button', {name: /试片 · 等待|Test · queued/})).toBeTruthy()
  fireEvent.click(ui.getByRole('button'))
  expect(submit).toHaveBeenCalledTimes(1)
  ui.rerender(btn([]))
  fireEvent.click(idle())
  expect(submit).toHaveBeenCalledTimes(2)
})
it('keeps a second matching test and releases all terminal jobs', () => {
  expect(find([{ ...sample, state: 'done' }, { ...sample, id: 'j2', state: 'paused' }])?.id).toBe('j2')
  for (const state of ['done', 'error', 'cancelled']) expect(find([{ ...sample, state }])).toBeUndefined()
})
it('ignores another project, camera, version, movie, test set and resolution', () => {
  expect(find([{ ...sample, project: 'B' }, { ...sample, version: 8 }])).toBeUndefined()
  for (const diff of [{ camera: 'Shot.02' }, { width: 3840 }, { frames: [1] }, { frames: undefined }])
    expect(find([{ ...sample, settings: { ...sample.settings, ...diff } }])).toBeUndefined()
})
it('collapses only valid receipt data while keeping later problems visible', () => {
  const ui = render(<Receipt text={'写入回执 · v8\n[\n  {"id":1}\n]\n缺少对比图'} />)
  expect(ui.container.querySelector('details')?.open).toBe(false)
  expect(ui.getByRole('alert').textContent).toBe('缺少对比图')
  expect(ui.getByRole('alert').closest('details')).toBeNull()
})
it('never hides unrecognized receipts or plain errors', () => {
  for (const message of ['Write receipt · v8\n[\nbad\n]', 'Connection lost']) {
    const ui = render(<Receipt text={message} />)
    expect(ui.container.querySelector('details')).toBeNull()
    expect(ui.container.textContent).toBe(message)
    ui.unmount()
  }
})

it('uses the frozen target for both captions even when the active object changes', () => {
  const a = { frame: 60, role: 'camera', name: 'Tall_03', path: 'a.png' }
  const b = { ...a, path: 'b.png', name: 'Tall_01' }
  expect(comparisonLabel(a,b)).toBe('Tall_03 · F060')
  expect(b.name).toBe('Tall_01')
})
it('skips the intro without dismissing an underlying modal on pointer down', () => {
  const el = document.createElement('div')
  el.id = 'bw-intro'
  document.body.append(el)
  const outside = vi.fn()
  document.addEventListener('pointerdown',outside,true)
  const onExit = vi.fn()
  const cleanup = watchIntro(onExit)
  try {
    fireEvent.pointerDown(el)
    fireEvent.click(el)
    expect(el.isConnected).toBe(false)
    expect(onExit).toHaveBeenCalledOnce()
    expect(outside).not.toHaveBeenCalled()
    fireEvent.pointerDown(document.body)
    expect(outside).toHaveBeenCalledOnce()
  } finally {
    cleanup?.()
    el.remove()
    document.removeEventListener('pointerdown',outside,true)
  }
})

it('waits for the outer reveal and only releases a queued modal once', () => {
  const layer = document.createElement('div')
  layer.id = 'bw-intro'
  const child = document.createElement('span')
  layer.append(child)
  document.body.append(layer)
  const release = vi.fn()
  const stop = watchIntro(release)
  const finish = () => Object.assign(new Event('animationend', { bubbles: true }), { animationName: 'bw-reveal' })
  try {
    child.dispatchEvent(finish())
    expect(release).not.toHaveBeenCalled()
    layer.dispatchEvent(finish())
    layer.dispatchEvent(finish())
    expect(release).toHaveBeenCalledOnce()
    expect(layer.isConnected).toBe(false)
  } finally { stop?.(); layer.remove() }
})
it('continues synchronously when the intro is absent', () => {
  const release = vi.fn()
  watchIntro(release)
  expect(release).toHaveBeenCalledOnce()
})

it('keeps About replays separate from startup and replaces the previous replay', () => {
  const slot = document.createElement('div')
  const template = document.createElement('div')
  template.id = 'bw-intro'
  template.innerHTML = '<span>Enargeia</span>'
  replayIntro(slot, template)
  expect(slot.querySelector('#bw-intro')).toBeNull()
  const first = slot.querySelector('.en-intro-replay')!
  expect(first.textContent).toBe('Enargeia')
  replayIntro(slot, template)
  expect(slot.children.length).toBe(1)
  expect(slot.firstElementChild).not.toBe(first)
  const completion = Object.assign(new Event('animationend'), {animationName:'bw-reveal'})
  slot.firstElementChild!.dispatchEvent(completion)
  expect(slot.children.length).toBe(0)
  expect(template.id).toBe('bw-intro')
})
