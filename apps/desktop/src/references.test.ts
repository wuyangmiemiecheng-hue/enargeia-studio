import { beforeEach, afterEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { blank, id, newChat, wb } from './core'
import { files, cancelImport, retry, paste, remove, revoke, selectMembers, previous } from './references'
import { context, prepare, requestsPrevious, resume, requireScope } from './agent'
import type { Scene, Status } from './types'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
const call = vi.mocked(invoke)
type RPC = { action: string; args: Record<string, string> }
function calls(action: string) {
  return call.mock.calls.flatMap(([, request]) => {
    const cmd = request as RPC
    return cmd.action === action ? [cmd.args] : []
  })
}
const project = id()
beforeEach(() => {
  wb.doc = blank()
  wb.project = { name: 'Fixture', path: '', id: project, doc: wb.doc }
  wb.prefs = { language: 'en', permission: 'ask' }
  call.mockReset().mockImplementation(async (_cmd, request) => {
    const { action, args } = request as RPC
    if (action === 'ref_import') {
      if (args.path === 'missing') throw Error('Access denied')
      const name = args.name || args.path.split('/').pop()!
      return {
        refId: args.refId,
        name,
        kind: 'file',
        count: 1,
        size: 9,
        format: name.endsWith('.png') ? 'png' : 'binary',
        excluded: name === '.env' ? ['1'] : [],
      }
    }
    if (action === 'ref_clone' || action === 'ref_select')
      return { refId: args.newId || args.refId, count: 1, excluded: args.excluded, name: '.env' }
    if (action === 'ref_clipboard') return ['D:/甲/notes', 'D:/乙/notes']
    if (action === 'agent_poll') return { text: 'ok', state: 'done', operations: [] }
    return null
  })
})
afterEach(async () => {
  await wb.flush()
  wb.project = undefined
  wb.agent = undefined
  wb.modal = ''
  vi.restoreAllMocks()
})

describe('draft lifecycle at the workbench RPC boundary', () => {
  it('persists the old session once and imports in order even when the active chat changes', async () => {
    const original = wb.chat
    const batch = files(['C:/local/one', 'missing', 'two.zip', 'three'])
    expect(original.assets).toHaveLength(4)
    expect(() => prepare(original, null, project)).toThrow(/Wait for/)
    cancelImport(original.assets[3])
    const other = newChat('second')
    wb.doc.sessions.push(other)
    wb.update({ active: other.id })
    await batch
    expect(calls('persist')).toHaveLength(2)
    expect(JSON.stringify(calls('persist'))).not.toContain('C:/local')
    expect(calls('ref_import').map((a) => a.session)).toEqual(Array(3).fill(original.id))
    expect(original.assets.map((a) => a.reference?.state)).toEqual(['ready', 'failed', 'ready', 'cancelled'])
    expect(original.assets[1].reference?.error).toContain('Access denied')
    expect(other.assets).toHaveLength(0)
    wb.update({ active: original.id })
    await retry(original.assets[3])
    expect(original.assets[3].reference?.state).toBe('ready')
    expect(() => prepare(original, null, project)).toThrow(/Retry/)
    remove([original.assets[1]])
    expect(prepare(original, null, project).assets).toHaveLength(3)
    expect(wb.referenceWrites).toBe(0)
  })

  it('prefers Explorer paths over WebView duplicates and retains repeated names with distinct IDs', async () => {
    await paste([new File([], 'notes')])
    expect(calls('ref_import')).toHaveLength(2)
    const task = prepare(wb.chat, null, project)
    const refs = context(task).refs
    expect(refs).toEqual(task.assets.map((a) => ({ name: 'notes', refId: a.reference!.refId })))
    expect(new Set(task.assets.map((a) => a.reference!.refId)).size).toBe(2)
    expect(JSON.stringify(task)).not.toContain('D:/')
    expect(() => prepare(wb.chat, null, id())).toThrow(/another session/)
    expect(() => prepare({ ...wb.chat, id: id() }, null, project)).toThrow(/another session/)
    remove(wb.chat.assets)
    expect(calls('ref_revoke')).toHaveLength(2)
  })

  it('excludes sensitive files and gives changed draft permissions their own grant', async () => {
    await files(['.env'])
    expect(() => prepare(wb.chat, null, project)).toThrow(/Choose items/)
    await selectMembers(wb.chat.assets[0], [])
    const task = prepare(wb.chat, null, project)
    wb.chat.history.push({ task })
    expect(requestsPrevious('用刚才第二个文件夹里那张图继续')).toBe(true)
    expect(previous(wb.chat)).toEqual(task.assets)
    await selectMembers(wb.chat.assets[0], ['1'])
    expect(calls('ref_clone')).toHaveLength(1)
    expect(task.assets[0].reference?.excluded).toEqual([])
    expect(wb.chat.assets[0].reference!.refId).not.toBe(task.assets[0].reference!.refId)
    await revoke(task.assets[0])
    expect(previous(wb.chat)).toHaveLength(0)
  })

  it.each(['codex', 'claude'] as const)(
    'sends scoped IDs to %s independently of legacy image paths',
    async (agent) => {
      const c = wb.chat
      c.agent = agent
      await files(['photo.png', 'empty', 'unknown.blob'])
      const scene = { objects: [], cameras: [] } as unknown as Scene
      const question = prepare(c, scene, project)
      expect(question.discussion).toBe(true)
      expect(() => requireScope(question, [{ op: 'create' }])).toThrow()
      c.assets.push({ name: 'legacy', path: 'legacy.png', image: true, role: 'reference' })
      const task = prepare(c, null, project)
      wb.agent = { accountKey: 'local', auth: 'chatgpt', loggedIn: true, claudeLoggedIn: true } as Status
      wb.doc.queue.push({ ...task, accountKey: 'local', billingAccepted: true })
      resume()
      await vi.waitFor(() => expect(c.history.at(-1)?.stage).toBe('answered'))
      expect(calls('agent_start')).toMatchObject([
        {
          project,
          session: c.id,
          agent,
          images: ['legacy.png'],
          references: c.assets.slice(0, 3).map((a) => ({ refId: a.reference!.refId, excluded: [] })),
        },
      ])
    },
  )
})
