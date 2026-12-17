import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, waitFor } from '@testing-library/react'
import { invoke } from '@tauri-apps/api/core'
import { wb } from './core'
import { Updates } from './Updates'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => ({}) }))
const call = vi.mocked(invoke)
beforeEach(() => {
  vi.stubGlobal('matchMedia', vi.fn().mockReturnValue({ matches: false }))
  wb.prefs = { language: 'en', permission: 'ask' }
  wb.release = undefined
  wb.updateError = ''
  wb.looking = false
  call.mockReset()
})
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

it('does not request metadata until asked, and never passes a URL or installer to the host', async () => {
  call.mockResolvedValueOnce({ channel: 'github', available: true, version: '1.10.0', url: 'https://example.invalid/' })
  const ui = render(<Updates />)
  expect(call).not.toHaveBeenCalled()
  fireEvent.click(ui.getByRole('button', { name: 'Check for updates' }))
  expect(await ui.findByText(/Update available · 1\.10\.0/)).toBeTruthy()
  expect(call).toHaveBeenCalledWith('check_update')
  expect(ui.queryByText('Download & install')).toBeNull()
  await wb.install()
  expect(call).toHaveBeenCalledTimes(1)
  call.mockResolvedValueOnce(null)
  fireEvent.click(ui.getByRole('button', { name: /Open release page/ }))
  expect(call).toHaveBeenLastCalledWith('workbench', { action: 'open_release', args: { version: '1.10.0' } })
})

it('offers a localized retry on failure and clears stale update status', async () => {
  wb.prefs.language = 'zh-CN'
  wb.release = { channel: 'github', available: true, version: '2.0.0' }
  call.mockRejectedValueOnce('release-network').mockResolvedValueOnce({ channel: 'github', available: false, version: '1.1.0' })
  const ui = render(<Updates />)
  fireEvent.click(ui.getByRole('button', { name: '检查更新' }))
  expect(await ui.findByText(/无法连接 GitHub/)).toBeTruthy()
  expect(ui.queryByText(/2\.0\.0/)).toBeNull()
  fireEvent.click(ui.getByRole('button', { name: '重新检查' }))
  expect(await ui.findByText(/已是最新版本/)).toBeTruthy()
  expect(call).toHaveBeenCalledTimes(2)
})

it('prevents simultaneous checks and never offers a downgrade', async () => {
  let finish: (data: unknown) => void = () => {}
  call.mockImplementationOnce(() => new Promise((resolve) => { finish = resolve }))
  const ui = render(<Updates />)
  const button = ui.getByRole('button', { name: 'Check for updates' }) as HTMLButtonElement
  fireEvent.click(button)
  expect(button.disabled).toBe(true)
  await wb.checkUpdate()
  expect(call).toHaveBeenCalledTimes(1)
  finish({ channel: 'github', available: false, ahead: true, version: '1.0.0' })
  await waitFor(() => expect(ui.getByRole('status').textContent).toContain('newer than the public release'))
  expect(ui.queryByText('Download & install')).toBeNull()
  expect(button.disabled).toBe(false)
})

it('requires an explicit action before a signed in-app installation', async () => {
  call.mockResolvedValueOnce({ channel: 'signed', available: true, version: '2.0.0', notes: 'Signed feed' })
  const ui = render(<Updates />)
  fireEvent.click(ui.getByRole('button', { name: 'Check for updates' }))
  const button = await ui.findByRole('button', { name: 'Download & install' })
  expect(call).toHaveBeenCalledTimes(1)
  expect(ui.queryByText(/Open release page/)).toBeNull()
  call.mockResolvedValueOnce([]).mockResolvedValueOnce(undefined)
  fireEvent.click(button)
  await waitFor(() => expect(call).toHaveBeenLastCalledWith('install_update', { version: '2.0.0' }))
})
