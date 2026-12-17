import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { act, cleanup, fireEvent, render, waitFor } from '@testing-library/react'
import { requestWindowClose, WindowControls } from './WindowControls'
import { wb } from './core'

const win = vi.hoisted(() => ({
  isMaximized: vi.fn<() => Promise<boolean>>(),
  onResized: vi.fn<(callback: () => void) => Promise<() => void>>(),
  minimize: vi.fn(),
  toggleMaximize: vi.fn(),
  close: vi.fn(),
  destroy: vi.fn(),
}))
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => win }))

beforeEach(() => {
  vi.stubGlobal('matchMedia', vi.fn().mockReturnValue({ matches: false }))
  // jsdom has no GPU. Exercise the same fallback as a WebView without WebGL.
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null)
  wb.prefs = { language: 'en', permission: 'ask' }
  win.isMaximized.mockResolvedValue(false)
  win.onResized.mockResolvedValue(vi.fn())
  for (const command of [win.minimize, win.toggleMaximize, win.close]) command.mockResolvedValue(undefined)
})
afterEach(() => {
  cleanup()
  wb.modal = ''
  wb.notice = ''
  vi.useRealTimers()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  vi.resetAllMocks()
})

it.each(['approve', 'send'] as const)('clears a close warning when the %s review ends', (modal) => {
  vi.useFakeTimers()
  wb.modal = modal
  requestWindowClose()
  expect(wb.notice).toBe('Finish or cancel this review before closing.')
  wb.dialog()
  expect(wb.notice).toBe('')
  wb.dialog('exit')
  expect(wb.notice).toBe('')
})

it('keeps a newer workbench notification when the review ends', () => {
  vi.useFakeTimers()
  wb.modal = 'approve'
  requestWindowClose()
  wb.note('Saved')
  wb.dialog()
  expect(wb.notice).toBe('Saved')
  vi.advanceTimersByTime(6000)
  expect(wb.notice).toBe('')
})

it('keeps focus in the open dialog when using a caption command with the mouse', () => {
  const view = render(
    <>
      <div role="dialog"><input aria-label="Draft" /></div>
      <WindowControls />
    </>,
  )
  const minimize = view.getByRole('button', { name: 'Minimize' })
  expect(fireEvent.mouseDown(minimize)).toBe(true)
  const draft = view.getByRole('textbox')
  draft.focus()
  expect(fireEvent.mouseDown(minimize)).toBe(false)
  fireEvent.click(minimize)
  expect(win.minimize).toHaveBeenCalledOnce()
  expect(document.activeElement).toBe(draft)
})

it('leaves pending approvals and exit decisions intact and delegates normal closing', () => {
  const note = vi.spyOn(wb, 'note').mockImplementation(() => {})
  const exit = vi.spyOn(wb, 'requestExit').mockResolvedValue(undefined)
  for (const modal of ['send', 'approve', 'exit'] as const) {
    wb.modal = modal
    requestWindowClose()
    expect(wb.modal).toBe(modal)
  }
  expect(note).toHaveBeenCalledTimes(2)
  expect(exit).not.toHaveBeenCalled()
  wb.modal = ''
  requestWindowClose()
  expect(exit).toHaveBeenCalledOnce()
})

it('routes close through the native close request and keeps the save guard in charge', () => {
  const view = render(<WindowControls />)
  fireEvent.click(view.getByRole('button', { name: 'Minimize' }))
  fireEvent.click(view.getByRole('button', { name: 'Maximize' }))
  fireEvent.click(view.getByRole('button', { name: 'Close window' }))
  expect(win.minimize).toHaveBeenCalledOnce()
  expect(win.toggleMaximize).toHaveBeenCalledOnce()
  expect(win.close).toHaveBeenCalledOnce()
  expect(win.destroy).not.toHaveBeenCalled()
})

it('refreshes the maximize button even if Windows keeps the current bounds', async () => {
  const view = render(<WindowControls />)
  win.isMaximized.mockResolvedValue(true)
  fireEvent.click(view.getByRole('button', { name: 'Maximize' }))
  expect(await view.findByRole('button', { name: 'Restore' })).toBeTruthy()
  expect(document.documentElement.hasAttribute('data-maximized')).toBe(true)
  view.unmount()
  expect(document.documentElement.hasAttribute('data-maximized')).toBe(false)
})

it('tracks native size changes, ignores stale replies and releases the listener', async () => {
  wb.prefs.language = 'zh-CN'
  const off = vi.fn()
  win.onResized.mockResolvedValue(off)
  let late!: (value: boolean) => void
  win.isMaximized.mockImplementationOnce(
    () =>
      new Promise<boolean>((resolve) => {
        late = resolve
      }),
  )
  const view = render(<WindowControls />)
  const resize = win.onResized.mock.calls[0][0]
  win.isMaximized.mockResolvedValueOnce(true)
  await act(async () => {
    resize()
  })
  await act(async () => {
    late(false)
  })
  expect(document.documentElement.hasAttribute('data-maximized')).toBe(true)
  fireEvent.click(view.getByRole('button', { name: '还原' }))
  expect(win.toggleMaximize).toHaveBeenCalledOnce()
  await act(async () => {
    resize()
  })
  expect(view.getByRole('button', { name: '最大化' })).toBeTruthy()
  expect(document.documentElement.hasAttribute('data-maximized')).toBe(false)
  view.unmount()
  await waitFor(() => expect(off).toHaveBeenCalledOnce())
})
