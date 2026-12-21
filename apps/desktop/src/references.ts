import { open } from '@tauri-apps/plugin-dialog'
import { id, render, rpc, run, t, wb } from './core'
import type { Attachment, Chat, ManagedReference } from './types'

export type Member = {
  id: string
  name: string
  size: number
  format: string
  sensitive: boolean
  excluded: boolean
}
type Manifest = Pick<
  ManagedReference,
  'refId' | 'kind' | 'format' | 'count' | 'size' | 'sensitive' | 'excluded' | 'warning'
> & {
  name: string
}
export type Contents = Manifest & { total: number; items: Member[] }
type Source = string | File
type Destination = { project: string; chat: Chat }

// Source paths and clipboard bytes are ephemeral. Only a scoped ID and a small
// display record belong in persistent drafts, history or the task queue.
const sources = new WeakMap<Attachment, Source>()
const progress = new WeakMap<ManagedReference, { bytes: number; count: number }>()
export const progressOf = (ref: ManagedReference) => progress.get(ref)
export const scope = ({ project, session, refId }: ManagedReference) => ({ project, session, refId })
export const identity = (file: Attachment) => file.reference?.refId || file.path

export function ready(ref: ManagedReference) {
  return ref.state === 'ready' && ref.count !== undefined && ref.excluded.length < ref.count
}

// A history switch may schedule several thumbnails at once. Bound concurrent
// decodes independently of imports, and verify the active chat after waiting.
let readers = 0
const readQueue: (() => void)[] = []
export async function inspect<T>(
  ref: ManagedReference,
  action: 'ref_list' | 'ref_read',
  args: Record<string, unknown>,
) {
  if (readers >= 2) await new Promise<void>((resolve) => readQueue.push(resolve))
  else readers++
  try {
    await wb.persisted
    if (ref.session !== wb.chat.id || ref.project !== wb.chatProject || ref.state !== 'ready')
      throw t('附件不可用，请核对会话或重试', 'Attachment unavailable. Check the chat or retry.')
    return await rpc<T>(action, { ...args, ...scope(ref) })
  } finally {
    const next = readQueue.shift()
    if (next) next()
    else readers--
  }
}

function destination(): Destination {
  const project = wb.chatProject
  if (!project || wb.pending || wb.migration !== 'idle' || !wb.chat)
    throw t('请等待工作区就绪', 'Wait for the workspace')
  return { project, chat: wb.chat }
}

function check({ project, chat }: Destination) {
  if (project !== wb.chatProject || !wb.doc.sessions.includes(chat) || wb.pending || wb.migration !== 'idle')
    throw t('工作区已切换，请重新添加', 'Workspace changed. Attach the files again.')
}

function placeholder(input: Source, { project, chat }: Destination): Attachment {
  const disk = typeof input === 'string'
  const file: Attachment = {
    path: '',
    role: 'reference',
    name: disk ? input.split(/[\\/]/).filter(Boolean).pop() || t('文件夹', 'Folder') : input.name,
    reference: {
      project,
      session: chat.id,
      refId: id(),
      state: 'queued',
      excluded: [],
      size: disk ? undefined : input.size,
    },
  }
  sources.set(file, input)
  return file
}

function publish(file: Attachment, manifest: Manifest) {
  const { kind, count, format, size, refId, warning, sensitive, excluded, name } = manifest
  file.name = name
  file.reference = {
    ...scope(file.reference!),
    refId,
    state: 'ready',
    kind,
    count,
    format,
    size,
    warning,
    sensitive,
    excluded,
  }
  file.image =
    kind === 'file' && /^(png|jpe?g|webp|gif|bmp|tiff)$/i.test(format || '') && ready(file.reference)
  sources.delete(file)
}

function readPaste(file: File) {
  if (file.size > 32 * 1024 * 1024)
    throw t(
      '粘贴内容超过 32 MiB，请从加号选择原件。',
      'Pasted data exceeds 32 MiB. Choose the original with +.',
    )
  return new Promise<string>((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(String(reader.result))
    reader.onerror = () => reject(reader.error)
    reader.readAsDataURL(file)
  })
}

// Throttle reads in the renderer too. A hundred pasted images must not create
// a hundred FileReaders, invoke buffers or status timers at once.
const waiting: (() => void)[] = []
let active = 0
async function importOne(file: Attachment, saved: Promise<void>) {
  const ref = file.reference!
  wb.referenceWrites++
  let started = false
  let timer: number | undefined
  const current = () => file.reference === ref && ref.state !== 'cancelled'
  try {
    await saved
    if (active >= 2) await new Promise<void>((resolve) => waiting.push(resolve))
    else active++
    started = true
    if (!current()) return
    ref.state = 'importing'
    render()
    const key = scope(ref)
    const input = sources.get(file)
    if (!input) throw t('请重新定位原件', 'Locate the source again')
    const source =
      typeof input === 'string' ? { path: input } : { name: file.name, dataUrl: await readPaste(input) }
    if (!current()) return
    let polling = false
    timer = window.setInterval(async () => {
      if (polling || !current()) return
      polling = true
      try {
        const value = await rpc<{ bytes: number; count: number }>('ref_status', key)
        if (current()) {
          progress.set(ref, value)
          render()
        }
      } catch {
        // Progress is optional. The original invocation is authoritative.
      } finally {
        polling = false
      }
    }, 400)
    const result = await rpc<Manifest>('ref_import', { ...key, ...source })
    if (current()) publish(file, result)
    else await rpc('ref_revoke', key)
  } catch (e) {
    if (current()) {
      ref.state = 'failed'
      ref.error = String(e)
    }
  } finally {
    window.clearInterval(timer)
    if (started) {
      const next = waiting.shift()
      if (next) next()
      else active--
    }
    wb.referenceWrites--
    wb.update()
  }
}

function add(inputs: Source[], target: Destination) {
  if (!inputs.length) return Promise.resolve()
  check(target)
  const cards = inputs.map((input) => placeholder(input, target))
  target.chat.assets.push(...cards)
  wb.update({ hide: false })
  // Persist the session first, including a new scratch session. Await the
  // same snapshot for every item without serializing full chat history N times.
  const saved = wb.flush()
  return Promise.all(cards.map((card) => importOne(card, saved))).then(() => {})
}

export async function files(paths?: string[], directory = false) {
  const target = destination()
  const inputs = paths ?? (await open({ directory, multiple: true })) ?? []
  await add(inputs, target)
}

export async function paste(fallback: File[] = [], chat = wb.chat) {
  const target = { ...destination(), chat }
  // Explorer's CF_HDROP preserves folders, long paths and original encodings.
  // A clipboard screenshot normally has no CF_HDROP, just a File on paste.
  const paths = await rpc<string[]>('ref_clipboard').catch((e) => {
    if (!fallback.length) throw e
    return []
  })
  await add(paths.length ? paths : fallback, target)
}

export async function attachImage(name: string, url: string) {
  const target = destination()
  const header = /^data:(image\/(?:png|jpeg|webp));base64,/.exec(url)
  if (!header) throw t('无可用图像', 'No image available')
  const bytes = Uint8Array.from(atob(url.slice(header[0].length)), (c) => c.charCodeAt(0))
  await add([new File([bytes], name, { type: header[1] })], target)
}

export function cancelImport(file: Attachment) {
  const ref = file.reference
  if (!ref || (ref.state !== 'queued' && ref.state !== 'importing')) return
  if (ref.state === 'importing') run(rpc('ref_cancel', scope(ref)))
  ref.state = 'cancelled'
  wb.update()
}

export async function retry(file: Attachment, relocate = false, directory = false) {
  const target = destination()
  const old = file.reference!
  if (!relocate && !sources.has(file) && old.state === 'failed') {
    // The process could have exited after publication and before draft save.
    const manifest = await rpc<Contents>('ref_list', { ...scope(old), limit: 1 }).catch(() => null)
    check(target)
    if (manifest && target.chat.assets.includes(file) && old === file.reference && old.state === 'failed') {
      publish(file, manifest)
      wb.update()
      return
    }
  }
  const source = (!relocate && sources.get(file)) || (await open({ directory }))
  if (!source) return
  check(target)
  const i = target.chat.assets.indexOf(file)
  if (
    i === -1 ||
    old !== file.reference ||
    (old.state === 'ready' ? !relocate : !['cancelled', 'failed', 'revoked'].includes(old.state))
  )
    return
  const next = placeholder(source, target)
  next.role = file.role
  // Keep a previously usable grant until replacement has succeeded.
  const replacing = old.state === 'ready'
  if (replacing) target.chat.assets.splice(i + 1, 0, next)
  else target.chat.assets[i] = next
  wb.update()
  await importOne(next, wb.flush())
  if (replacing && next.reference?.state === 'ready' && target.chat.assets.includes(next)) {
    const oldIndex = target.chat.assets.indexOf(file)
    if (oldIndex !== -1 && file.reference === old) {
      target.chat.assets.splice(oldIndex, 1)
      discard([file])
      wb.update()
    }
  }
}

function shared(ref: ManagedReference) {
  const has = (a: Attachment) => a.reference?.refId === ref.refId
  return (
    wb.doc.sessions.some((s) => s.history.some((m) => m.task.assets.some(has))) ||
    wb.doc.queue.some((q) => q.assets.some(has))
  )
}

// History is immutable. Change the draft's selection on a separate grant if
// this reference also belongs to a prior message or a frozen queue item.
export async function selectMembers(file: Attachment, excluded: string[]) {
  const target = destination()
  const ref = file.reference!
  if (!target.chat.assets.includes(file) || ref.state !== 'ready') return
  const clone = shared(ref)
  ref.state = 'changing'
  wb.referenceWrites++
  wb.update()
  try {
    await wb.persisted
    const result = await rpc<Manifest>(clone ? 'ref_clone' : 'ref_select', {
      ...scope(ref),
      excluded,
      ...(clone ? { newId: id() } : {}),
    })
    publish(file, result)
    wb.update()
    await wb.flush()
  } finally {
    if (file.reference === ref) ref.state = 'ready'
    wb.referenceWrites--
    wb.update()
  }
}

export function discard(files: Attachment[]) {
  for (const file of files) {
    const ref = file.reference
    if (!ref) continue
    cancelImport(file)
    if (ref.state === 'ready' && !shared(ref)) run(revoke(file))
  }
}

export function remove(files: Attachment[]) {
  if (files.some((f) => f.reference?.state === 'changing')) return
  wb.chat.assets = wb.chat.assets.filter((a) => !files.includes(a))
  discard(files)
  wb.update()
}

export async function revoke(file: Attachment) {
  const ref = file.reference!
  wb.referenceWrites++
  try {
    await rpc('ref_revoke', scope(ref))
    const mark = (a: Attachment) => {
      if (a.reference?.refId === ref.refId) {
        a.reference.state = 'revoked'
        a.image = false
      }
    }
    for (const s of wb.doc.sessions) {
      s.assets.forEach(mark)
      for (const m of s.history) m.task.assets.forEach(mark)
    }
    for (const q of wb.doc.queue) q.assets.forEach(mark)
    wb.update()
  } finally {
    wb.referenceWrites--
  }
}

export function previous(chat: Chat) {
  for (let i = chat.history.length - 1; i >= 0; i--) {
    const task = chat.history[i].task
    if (task.session !== chat.id || task.project !== wb.chatProject) continue
    const refs = task.assets.filter((a) => a.reference && ready(a.reference))
    if (refs.length) return refs
  }
  return []
}
