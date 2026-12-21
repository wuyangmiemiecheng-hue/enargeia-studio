import { beforeEach, afterEach, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, waitFor } from '@testing-library/react'
import { invoke } from '@tauri-apps/api/core'
import { blank, id, useWorkbench, wb } from './core'
import { Chat, ChatDialog } from './Chat'
import { ReferenceInspector } from './ReferenceInspector'
import { AttachmentList, Sources } from './ReferenceCards'
import type { Attachment, Reply } from './types'
import { prepare } from './agent'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
const call = vi.mocked(invoke)
const project = id()
type Input = { action: string; args: Record<string, unknown> }
const calls = (action: string) =>
  call.mock.calls.flatMap(([, r]) => ((r as Input).action === action ? [(r as Input).args] : []))
function fixture(name = 'pack.zip'): Attachment {
  return {
    name,
    role: 'reference',
    path: '',
    reference: {
      state: 'ready',
      kind: 'archive',
      format: 'zip',
      size: 80,
      count: 3,
      refId: id(),
      project,
      session: wb.chat.id,
      excluded: ['3'],
      sensitive: true,
    },
  }
}
function Composer() {
  useWorkbench()
  return (
    <>
      <Chat />
      {wb.modal === 'send' && <ChatDialog />}
    </>
  )
}
function Inspector({ file }: { file: Attachment }) {
  useWorkbench()
  return <ReferenceInspector file={file} />
}

beforeEach(() => {
  vi.stubGlobal('matchMedia', vi.fn().mockReturnValue({ matches: false }))
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null)
  wb.doc = blank()
  wb.project = { name: 'test', path: '', doc: wb.doc, id: project }
  wb.prefs = { language: 'en', permission: 'ask' }
  call.mockReset().mockImplementation(async (_cmd, request) => {
    const { action, args } = request as Input
    switch (action) {
      case 'ref_list':
        return {
          items: ['甲/notes.txt', '乙/notes.txt', '.env'].map((name, i) => ({
            id: String(i + 1),
            name,
            format: 'text',
            size: 6,
            sensitive: i === 2,
            excluded: i === 2,
          })),
        }
      case 'ref_read':
        return args.mode === 'bytes'
          ? { hex: 'CAFE', total: 6 }
          : { text: 'Body #' + args.member, format: 'text' }
      case 'ref_select':
        return { ...fixture().reference, ...args, name: 'pack.zip' }
      case 'ref_clipboard':
        return ['D:/path/drop.zip']
      case 'ref_import':
        return { ...fixture().reference, refId: args.refId, name: 'drop.zip' }
      default:
        return null
    }
  })
})
afterEach(async () => {
  cleanup()
  await wb.flush()
  wb.project = undefined
  wb.modal = ''
  wb.attachment = undefined
  wb.refMember = undefined
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

it('allows plain text and coalesces Ctrl+V and the DOM paste into one Explorer import', async () => {
  const ui = render(<Composer />)
  const box = ui.getByRole('textbox', { name: 'Message' })
  const key = () => fireEvent.keyDown(box, { key: 'v', ctrlKey: true })
  key()
  expect(fireEvent.paste(box, { clipboardData: { files: [], getData: () => 'typed text' } })).toBe(true)
  expect(calls('ref_clipboard')).toHaveLength(0)
  key()
  expect(fireEvent.paste(box, { clipboardData: { files: [new File([], 'drop.zip')] } })).toBe(false)
  await ui.findByText('drop.zip')
  await new Promise((r) => setTimeout(r, 140))
  expect(calls('ref_clipboard')).toHaveLength(1)
  expect(calls('ref_import')).toHaveLength(1)
  expect(wb.chat.assets).toHaveLength(1)
  fireEvent.keyDown(box, { key: 'Enter', isComposing: true })
  expect(wb.modal).toBe('')
})

it('supports an Explorer folder paste when WebView2 delivers only the keyboard event', async () => {
  const ui = render(<Composer />)
  fireEvent.keyDown(ui.getByRole('textbox', { name: 'Message' }), { key: 'v', ctrlKey: true })
  await waitFor(() => expect(calls('ref_import')).toHaveLength(1))
  expect(wb.chat.assets[0].reference?.state).toBe('ready')
})

it('shows one scoped archive, filters repeated names, inspects bytes and excludes sensitive files', async () => {
  const file = fixture()
  wb.chat.assets.push(file)
  const ui = render(<Inspector file={file} />)
  expect(await ui.findByText('Body #1')).toBeTruthy()
  expect(ui.getAllByText('notes.txt')).toHaveLength(2)
  const sensitive = ui.getByRole('checkbox', { name: 'Allow .env' }) as HTMLInputElement
  expect(sensitive.checked).toBe(false)
  fireEvent.change(ui.getByRole('searchbox', { name: 'Search file paths' }), { target: { value: '乙' } })
  expect(await ui.findByText('Body #2')).toBeTruthy()
  fireEvent.change(ui.getByRole('spinbutton', { name: 'Offset' }), { target: { value: 2 } })
  fireEvent.change(ui.getByRole('spinbutton', { name: 'Bytes' }), { target: { value: 2 } })
  fireEvent.click(ui.getByRole('button', { name: 'Read bytes' }))
  expect(await ui.findByText('CAFE')).toBeTruthy()
  expect(calls('ref_read').at(-1)).toMatchObject({ member: '2', offset: 2, limit: 2 })
  fireEvent.click(ui.getByRole('button', { name: 'Exclude matches' }))
  await waitFor(() => expect(file.reference?.excluded).toEqual(['3', '2']))
  expect(calls('ref_read').every((r) => r.member !== '3')).toBe(true)
  expect(calls('ref_select')).toHaveLength(1)
})

it('makes follow-up access reversible in the send confirmation', () => {
  wb.chat.assets = [fixture()]
  wb.chat.history.push({ task: prepare(wb.chat, null, project), stage: 'answered' })
  wb.chat.assets = []
  wb.chat.text = 'Continue with the previous folder'
  const ui = render(<Composer />)
  fireEvent.click(ui.getByRole('button', { name: 'Send' }))
  const reuse = ui.getByRole('checkbox', { name: /previous attachments/ }) as HTMLInputElement
  expect(reuse.checked).toBe(true)
  expect(ui.getByText(/Sensitive items detected/)).toBeTruthy()
  fireEvent.click(reuse)
  expect(ui.queryByText(/Sensitive items detected/)).toBeNull()
  expect(wb.chat.assets).toHaveLength(0)
})

it('collapses large batches and removes multiple checked cards without losing the text', async () => {
  const files = Array.from({ length: 100 }, (_, i) => fixture(i + '.zip'))
  wb.chat.text = 'retain this'
  wb.chat.assets = files
  const ui = render(<AttachmentList assets={files} edit />)
  expect(ui.container.querySelectorAll('.ref-card')).toHaveLength(1)
  fireEvent.click(ui.getByRole('checkbox', { name: 'Select all attachments' }))
  fireEvent.click(ui.getByRole('button', { name: /Remove · 100/ }))
  expect(wb.chat.assets).toHaveLength(0)
  expect(wb.chat.text).toBe('retain this')
})

it.each(['en', 'zh-CN'] as const)(
  'opens a specific member only when an actual read record exists in %s',
  (language) => {
    wb.prefs.language = language
    const file = fixture()
    const reply: Reply = {
      state: 'done',
      events: [],
      text: '',
      operations: [],
      reads: [
        {
          refId: file.reference!.refId,
          member: '2',
          file: 2,
          name: '乙/notes.txt',
          status: 'partial',
          detail: 'p. 4',
        },
      ],
    }
    const ui = render(<Sources assets={[file]} reply={reply} />)
    expect(ui.container.querySelectorAll('[data-read-status]')).toHaveLength(1)
    fireEvent.click(ui.getByRole('button', { name: /乙\/notes.txt/ }))
    expect(wb.attachment).toBe(file)
    expect(wb.refMember).toBe('2')
    expect(wb.modal).toBe('ref')
  },
)

it('requests original encoding only when explicitly selected', async () => {
  const file = fixture('board.png')
  wb.chat.assets = [file]
  call.mockImplementation(async (_cmd, request) => {
    const { action } = request as Input
    if (action === 'ref_list') return { items: [{ id: '1', name: 'board.png', format: 'png', size: 4 }] }
    if (action === 'ref_read')
      return { format: 'png', dataUrl: 'data:image/png;base64,AA==', originalAvailable: true, original: true }
    return null
  })
  const ui = render(<Inspector file={file} />)
  const original = await ui.findByRole('button', { name: 'Original' })
  await waitFor(() => expect((original as HTMLButtonElement).disabled).toBe(false))
  expect(calls('ref_read').map((a) => a.mode)).toEqual(['preview'])
  fireEvent.click(original)
  expect(await ui.findByLabelText('Original image')).toBeTruthy()
  expect(calls('ref_read').map((a) => a.mode)).toEqual(['preview', 'original'])
})
