// Unit checks for edge cases only. Installation tests exercise the real Rust commands.
import { beforeEach, afterEach, vi, expect, it } from 'vitest'
import { cleanup, fireEvent, render, waitFor } from '@testing-library/react'
import { invoke } from '@tauri-apps/api/core'
import { wb, useWorkbench, blank } from './core'
import { useLayoutEffect } from 'react'
import type { Scene } from './types'
import { applyAppearance, resolvedTheme } from './theme'
import { NewProject, size } from './Storage'
import { startWindow } from './startup'
import { Settings } from './Settings'

vi.mock('@tauri-apps/api/app', () => ({ getVersion: async () => '1.1.0' }))

const { show } = vi.hoisted(() => ({ show: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => ({ show }) }))

const call = vi.mocked(invoke)
beforeEach(() => {
  vi.stubGlobal('matchMedia', vi.fn().mockReturnValue({ matches: false }))
  wb.prefs = { language: 'en', permission: 'ask' }
  call.mockReset()
  show.mockReset()
})
afterEach(() => {
  cleanup()
  document.querySelector('#bw-intro')?.remove()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  vi.useRealTimers()
})

it('applies interface tokens without changing the scene or media styles', () => {
  const img = document.createElement('img')
  document.body.appendChild(img)
  const before = wb.doc
  applyAppearance({ ...wb.prefs, theme: 'light', accent: 'green', glass: false })
  expect(document.documentElement.dataset.theme).toBe('light')
  expect(document.documentElement.dataset.glass).toBe('solid')
  expect(document.documentElement.style.getPropertyValue('--wb-color')).toBe('#008269')
  expect(img.style.filter).toBe('')
  expect(wb.doc).toBe(before)
  expect(resolvedTheme({ ...wb.prefs, theme: 'system' })).toBe('light')
  expect(resolvedTheme(wb.prefs)).toBe('dark')
  img.remove()
})

it('serializes rapid preference edits without erasing earlier keys', async () => {
  let release: () => void = () => {}
  call
    .mockImplementationOnce(
      () =>
        new Promise<void>((done) => {
          release = done
        }),
    )
    .mockResolvedValue(undefined)
  wb.preference({ theme: 'light' })
  wb.preference({ accent: 'rose' })
  await Promise.resolve()
  expect(call).toHaveBeenCalledTimes(1)
  release()
  await waitFor(() => expect(wb.prefs.accent).toBe('rose'))
  expect(wb.prefs.theme).toBe('light')
  expect(call).toHaveBeenLastCalledWith('workbench', { action: 'prefs', args: { prefs: wb.prefs } })
})

it('uses the native window show fallback when the preference lookup hangs', async () => {
  vi.useFakeTimers()
  call.mockImplementation(() => new Promise(() => {}))
  const intro = document.createElement('div')
  intro.id = 'bw-intro'
  document.body.appendChild(intro)
  const done = vi.fn()
  const stop = startWindow(done)
  await vi.advanceTimersByTimeAsync(1201)
  expect(show).toHaveBeenCalledOnce()
  expect(done).not.toHaveBeenCalled()
  await vi.advanceTimersByTimeAsync(3201)
  expect(done).toHaveBeenCalledOnce()
  stop()
})

it('respects startup disabled before showing the window', async () => {
  call.mockResolvedValue({ prefs: { ...wb.prefs, intro: false, theme: 'light' } })
  const intro = document.createElement('div')
  intro.id = 'bw-intro'
  document.body.appendChild(intro)
  const done = vi.fn()
  const stop = startWindow(done)
  await waitFor(() => expect(done).toHaveBeenCalledOnce())
  expect(intro.isConnected).toBe(false)
  expect(show).toHaveBeenCalledOnce()
  expect(document.documentElement.dataset.theme).toBe('light')
  stop()
})

it('discards stale location checks and never allows a failed preview to create a project', async () => {
  let complete: (data: unknown) => void = () => {}
  call
    .mockImplementationOnce(
      () =>
        new Promise((done) => {
          complete = done
        }),
    )
    .mockRejectedValue('Invalid path')
  const ui = render(<NewProject />)
  await waitFor(() => expect(call).toHaveBeenCalledOnce())
  fireEvent.change(ui.getByLabelText('Project name'), { target: { value: 'NUL' } })
  await ui.findByText('Invalid path')
  complete({ path: 'old', free: 10, parent: 'old' })
  await Promise.resolve()
  expect(ui.queryByText('old')).toBeNull()
  expect((ui.getByRole('button', { name: 'Create empty project' }) as HTMLButtonElement).disabled).toBe(true)
})
it('shows binary units for disk space and preserves unknown measurements', () => {
  expect(size(0)).toBe('0 B')
  expect(size(2 ** 30)).toBe('1 GiB')
  expect(size(NaN)).toBe('—')
})

it('unmounts all scene subscribers before waiting for a storage move or reconnect', () => {
  wb.project = { id: 'p', path: '', name: 'p', doc: blank() }
  wb.scene = { instance: 'old' } as Scene
  const release = vi.fn()
  function Live() {
    useLayoutEffect(
      () => () => {
        release()
      },
      [],
    )
    return <span>{wb.scene!.instance}</span>
  }
  function Shell() {
    useWorkbench()
    return wb.scene && wb.project ? <Live /> : <span>closed</span>
  }
  const ui = render(<Shell />)
  expect(ui.getByText('old')).toBeTruthy()
  wb.clearProject()
  expect(release).toHaveBeenCalledOnce()
  expect(ui.getByText('closed')).toBeTruthy()
})

it('allows the new project to poll during an old state reply and discards that reply', async () => {
  wb.project = { id: 'p', path: '', name: 'p', doc: blank() }
  let reply: (scene: unknown) => void = () => {}
  call
    .mockImplementationOnce(
      () =>
        new Promise((done) => {
          reply = done
        }),
    )
    .mockResolvedValueOnce({ instance: 'new', frame: 1 })
    .mockResolvedValueOnce(undefined)
  const old = wb.refresh()
  wb.clearProject()
  // The same project id can refer to an entirely new Blender instance.
  wb.project = { id: 'p', path: '', name: 'p', doc: blank() }
  await wb.refresh()
  expect(wb.scene?.instance).toBe('new')
  reply({ instance: 'old', frame: 2 })
  await old
  expect(wb.scene?.instance).toBe('new')
  wb.clearProject()
})

it.each(['en', 'zh-CN'] as const)('shows the approved brand and only a configured repository in %s', async (language) => {
  wb.prefs.language = language
  const zh = language === 'zh-CN'
  const url = 'https://github.com/test-owner/enargeia-studio'
  call.mockResolvedValue(zh ? url : null)
  const ui = render(<Settings language={null} storage={null} updates={null}/>)
  fireEvent.click(ui.getByRole('button', { name: zh ? '关于' : 'About' }))
  expect(await ui.findByText(zh ? '版本 1.1.0' : 'Version 1.1.0')).toBeTruthy()
  expect(ui.getByRole('heading', { name: zh ? 'Enargeia · 显境' : 'Enargeia' })).toBeTruthy()
  expect(ui.getByText('Let words become visible.')).toBeTruthy()
  expect(ui.getByText('五羊咩咩成')).toBeTruthy()
  if (zh) {
    fireEvent.click(ui.getByTitle(url))
    expect(call).toHaveBeenLastCalledWith('workbench', { action: 'open_repository', args: {} })
  } else {
    expect(ui.queryByText('GitHub project')).toBeNull()
  }
})
