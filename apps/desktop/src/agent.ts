import { rpc, wb, render, t, id, run } from './core'
import type { Attachment, Task, Message, Chat, Reply, Scene, Sample, MaterialReadback } from './types'
import { previous, ready } from './references'
export function safeReference(a: Attachment) {
  if (a.reference) return { name: a.name, refId: a.reference.refId }
  const { path, original, image, ...info } = a
  return info
}
// A frozen view always takes priority over a later viewport selection.
// Multiple object references are an explicit list. Bare selection can be
// widened only from the send dialog and is checked again at approval.
export function selectionIds(task: Task): string[] {
  const refs = task.assets.flatMap(a => a.selected ? [a.selected.id] : [])
  return [...new Set(refs.length ? refs : task.scene?.selected ? [task.scene.selected.id] : [])]
}
export function canExpand(task: Task) {
  return !!task.scene?.selected && task.assets.every(a => !a.selected)
}
export function requireScope(task: Task, operations: Reply['operations']) {
  if (!task.scene || task.discussion) throw t('问答不能写入工程', 'Discussion cannot modify the scene')
  const ids = selectionIds(task)
  if (!ids.length || (task.expandSelection && canExpand(task))) return
  if (operations.some(o => !['material','move','delete'].includes(String(o.op)) ||
      typeof o.id !== 'string' || !ids.includes(o.id)))
    throw t('提案超出冻结目标，已拦截。请核对目标或添加所需引用。',
      'Proposal exceeds the frozen targets. Review the selection or add references.')
}
function compactScene(s: Scene, assets: Attachment[], text: string) {
  // Object IDs for every explicit reference are retained. The other entries
  // are a small, deterministic sample, prioritising names typed by the user.
  const ids = new Set(assets.flatMap(a => a.selected ? [a.selected.id] : []))
  if (s.selected && !assets.some(a => a.frame != null)) ids.add(s.selected.id)
  const objects = s.objects ?? []
  const seen = new Set<string>()
  const keep: Scene['objects'] = []
  const encoder = new TextEncoder()
  let bytes = 0
  const include = (o: Scene['objects'][number], required = false) => {
    if (seen.has(o.id) || (!required && (keep.length >= 128 || bytes >= 96 * 1024))) return
    const cost = encoder.encode(JSON.stringify(o)).length + 1
    if (!required && bytes + cost > 96 * 1024) return
    bytes += cost
    keep.push(o)
    seen.add(o.id)
  }
  for (const o of objects) if (ids.has(o.id)) include(o, true)
  if (objects.length > 128) {
    const names = text.slice(0,8192).toLowerCase()
    for (const o of objects) if (o.name && names.includes(o.name.toLowerCase())) include(o)
  }
  for (const o of objects) {
    if (keep.length >= 128) break
    include(o)
  }
  return structuredClone({ ...s, objects: keep, cameras: s.cameras?.slice(0, 128) ?? [] })
}

export function validate(task: Task, s?: Scene | null) {
  if (
    task.scene &&
    (!s ||
      task.scene.instance !== s.instance ||
      task.scene.version !== s.version ||
      task.scene.camera !== s.camera ||
      task.scene.cameraId !== s.cameraId)
  )
    throw t('工程或镜头已变化，请重新核对', 'Project or camera changed. Review again.')
  for (const id of selectionIds(task)) {
    const matches = s?.objects.filter(o => o.id === id)
    if (!id || matches?.length !== 1)
      throw t('目标已丢失或编号冲突，请重新选取', 'Target missing or ambiguous. Select again.')
    const locked = task.scene?.objects.find(o => o.id === id)
    if (locked && !same(locked.material, matches[0].material))
      throw t('目标材质已变化，请重新核对', 'The target material changed. Review again.')
  }
  let selectedItems = 0
  for (const a of task.assets) {
    const ref = a.reference
    if (ref) {
      if (ref.session !== task.session || ref.project !== task.project || !ref.refId)
        throw t('附件不属于当前会话', 'Attachment belongs to another session')
      if (ref.state !== 'ready')
        throw a.name + ' · ' + (['queued','importing','changing'].includes(ref.state)
          ? t('附件处理中，请完成后再发送', 'Wait for attachments to finish before sending')
          : t('请重试、重新定位或移除附件', 'Retry, locate or remove this attachment'))
      if (!ref.count) throw a.name + ' · ' + t('空分组，请移除或选择其他文件', 'Empty group. Remove it or choose other files.')
      selectedItems += ref.count - ref.excluded.length
      if (selectedItems > 4096) throw t('每轮最多选择 4096 项，请分批发送。','Choose up to 4096 items per message.')
      if (!ready(ref)) throw a.name + ' · ' + t('请勾选要发送的内容，或移除附件', 'Choose items to send or remove this attachment')
      continue
    }
    if (!a.image && !a.text)
      throw (
        t('无法发送该文件，请移除或转换为图片', 'Unsupported attachment. Remove or convert to an image.') +
        ' ' +
        a.name
      )
    if (a.frame == null) continue
    if (
      !s ||
      !task.scene ||
      a.instance !== s.instance ||
      a.version !== s.version ||
      a.camera !== s.camera ||
      a.cameraId !== s.cameraId
    )
      throw t('旧引用已失效，请重新截取', 'Stale reference. Capture again.')
    if (a.selected && s.objects.filter((o) => o.id === a.selected?.id).length !== 1)
      throw t('目标已丢失或编号冲突', 'Target missing or ambiguous')
  }
}
// Keep the prompt bounded on long shots and never reread the live timeline for a queued task.
export function summarizeMotion(samples: Sample[] = []) {
  const n = Math.min(17, samples.length)
  return Array.from({ length: n }, (_, i) =>
    structuredClone(samples[Math.round((i * (samples.length - 1)) / Math.max(n - 1, 1))]),
  )
}
export function prepare(chat: Chat, s: Scene, project: string, path?: Sample[]): Task & { scene: Scene }
export function prepare(chat: Chat, s: Scene | null, project: string, path?: Sample[]): Task
export function prepare(chat: Chat, s: Scene | null, project: string, path?: Sample[]): Task {
  if (!chat.text.trim() && !chat.assets.length)
    throw t('请输入描述或添加引用', 'Enter a message or attach a reference')
  const scene = s && compactScene(s, chat.assets, chat.text)
  const refs = chat.assets.filter((a) => a.frame != null)
  if (refs.length && scene) {
    // The viewport is free to move after capture. Never rebind a reference to a later selection.
    scene.selected = refs[0].selected || null
    scene.frame = refs[0].frame!
    // An observation view has its own pose. Only use a shooting camera for shot metadata.
    const key =
      refs.find((a) => a.frame === scene.frame && a.view === 'camera' && a.pose)?.pose ??
      path?.find((a) => a.frame === scene.frame)
    if (key) {
      scene.position = [...key.position]
      scene.rotation = [...key.rotation]
      scene.lens = key.lens
    }
  }
  const task = {
    id: id(),
    agent: chat.agent,
    session: chat.id,
    project,
    scene,
    objectCount: s?.objects?.length,
    cameraCount: s?.cameras?.length,
    discussion: !!scene && ((chat.assets.some(a => a.reference) &&
      !/(?:修改|调整|制作|生成|建模|添加|移除|创建|设置|移动|替换|删除|绘制|还原|复刻|\b(?:edit|set|apply|model|build|add|move|modify|update|delete|replace|create|make|recreate)\b)/i.test(chat.text)) ||
      /(?:只回答|只回复|只读(?:检查|回答|问答)|仅(?:作)?问答|不要(?:修改|操作)(?:工程|场景)(?:。|$)|不做任何操作|\b(?:answer only|read[- ]only|do not (?:edit|change|modify))\b)/i.test(chat.text)),
    motion: summarizeMotion(path),
    model: chat.model,
    effort: chat.effort,
    text: chat.text.trim(),
    assets: structuredClone(chat.assets),
  }
  validate(task, s)
  return task
}
export function context(task: Task) {
  if (!task.scene) return { refs: task.assets.map(safeReference) }
  const {
    frame,
    start,
    end,
    version,
    fps,
    width,
    height,
    camera,
    cameras,
    lens,
    constraints,
    objects,
    selected,
    instance,
  } = task.scene
  return {
    frame,
    start,
    end,
    version,
    fps,
    width,
    height,
    camera,
    cameras,
    lens,
    constraints,
    objects,
    selected,
    instance,
    cameraId: task.scene.cameraId,
    objectCount: task.objectCount ?? objects.length,
    cameraCount: task.cameraCount ?? cameras.length,
    objectListPartial: objects.length < (task.objectCount ?? 0),
    allowedObjectIds: task.expandSelection && canExpand(task) ? [] : selectionIds(task),
    expandSelection: !!task.expandSelection && canExpand(task),
    motionSamples: task.motion,
    cameraPose: task.assets.every((a) => a.frame == null)
      ? { position: task.scene.position, rotation: task.scene.rotation, lens }
      : (task.assets.find((a) => a.view === 'camera' && a.frame === frame)?.pose ??
        task.motion?.find((a) => a.frame === frame)),
    refs: task.assets.map(safeReference),
  }
}
export function confirmation(task: Task) {
  const data = context(task)
  const bytes = new TextEncoder().encode(task.text + JSON.stringify(data)).length
  return { data, bytes, overLimit: bytes > 2 * 1024 * 1024 - 256 }
}
export function toggleDiscussion() {
  if (!pending?.scene) return
  pending.discussion = !pending.discussion
  pending.expandSelection = false
  render()
}
export function toggleExpansion() {
  if (!pending || pending.discussion || !canExpand(pending)) return
  pending.expandSelection = !pending.expandSelection
  render()
}
// Follow-ups can explicitly reuse the most recent set. Never apply an
// implicit file grant outside the visible confirmation step.
export function requestsPrevious(text: string) {
  return /(?:刚才|上[次轮一]|之前|前面|继续|第[一二三四五六七八九十\d]+(?:个)?(?:文件|张|份|幅)|图\s*\d+|\b(?:previous|earlier|continue|last (?:file|image|folder|attachment)|(?:image|file|figure) #?\d+)\b)/i.test(text)
}

export let reused: Attachment[] = []
export function toggleReuse() {
  if (!pending || !reused.length) return
  if (pending.assets.some(a => a.reference)) pending.assets = pending.assets.filter(a => !a.reference)
  else pending.assets.push(...structuredClone(reused))
  render()
}
export function request() {
  if (!wb.chatProject || wb.pending) throw t('请等待项目就绪', 'Wait for the workspace')
  reused = wb.chat.assets.some(a => a.reference) ? [] : previous(wb.chat)
  const draft = reused.length && requestsPrevious(wb.chat.text)
    ? { ...wb.chat, assets: [...wb.chat.assets, ...reused] }
    : wb.chat
  const task = prepare(draft, wb.error ? null : (wb.scene ?? null), wb.chatProject, wb.curve?.samples)
  if (!wb.agent) run(wb.checkAgent())
  else run(wb.refreshIdentity())
  pending = task
  wb.dialog('send')
}
export let pending: Task | undefined
let running: Message | undefined,
  paused = true,
  stopping = false
export function isStopping() {
  return stopping
}
export function isPaused() {
  return paused
}
export function submit() {
  if (!pending || pending.session !== wb.chat.id || wb.chatProject !== pending.project) return
  validate(pending, pending.scene ? wb.scene : null)
  if (pending.agent === 'codex') {
    if (!wb.agent?.accountKey || wb.agent.auth !== 'chatgpt')
      throw t(
        '请先在本机 Codex 登录 ChatGPT 并重新检测账号',
        'Sign in to Codex with ChatGPT and recheck your account',
      )
    pending.accountKey = wb.agent.accountKey
  }
  if (confirmation(pending).overLimit)
    throw t('文本与附件数据超过 2 MiB，请分批发送。', 'Split the message and attached text into smaller batches.')
  const wasWaiting = wb.doc.queue.length > 0
  pending.billingAccepted = pending.agent === 'claude'
  wb.doc.queue.push(pending)
  pending = undefined
  wb.chat.assets = []
  wb.chat.text = ''
  wb.dialog()
  wb.update()
  if (!wasWaiting && !running) resume()
}
function restore(msg: Message) {
  const c = wb.doc.sessions.find((c) => c.id === msg.task.session)
  if (c && !c.text && !c.assets.length) {
    c.text = msg.task.text
    c.assets = structuredClone(msg.task.assets)
  }
}
function finish(msg: Message, error?: unknown) {
  if (running !== msg) return
  if (error) {
    if (msg.stage !== 'cancelled') {
      msg.stage =
        msg.result || /unverified|inspect blender|unknown write/i.test(String(error))
          ? 'uncertain'
          : stopping
            ? 'cancelled'
            : 'failed'
    }
    if (msg.stage === 'uncertain')
      msg.outcome = t(
        '请先核对 Blender 现场，避免重复写入。',
        'Check Blender before retrying to avoid duplicate changes.',
      )
    // A refresh may fail after a confirmed write. Preserve the receipt and
    // never repopulate the composer with a command that already ran.
    if (msg.result) msg.result += '\n' + String(error)
    else {
      msg.result = String(error)
      if (msg.stage !== 'uncertain') restore(msg)
    }
    paused = true
    wb.note(error)
  }
  if (!error && stopping && msg.result)
    msg.outcome = (msg.outcome || '') + t(' 已完成当前写入，后续任务已暂停。', ' The current write finished. The queue is paused.')
  running = undefined
  stopping = false
  wb.streaming = false
  wb.update()
  if (!paused) {
    function next() {
      if (wb.writing) window.setTimeout(next, 75)
      else if (!paused) resume()
    }
    window.setTimeout(next, 0)
  }
}
async function discardProposal(msg: Message, reason: unknown) {
  if (running !== msg) return
  if (msg.reply?.state === 'done' && msg.reply.operations?.length) {
    try {
      // Wait for the host to invalidate this exact proposal before releasing the queue.
      await rpc('agent_stop', { opId: msg.task.id })
    } catch (e) {
      reason =
        String(reason) + ' · ' + t('作废状态待核对', 'Verify proposal cancellation') + ' · ' + String(e)
    }
  }
  finish(msg, reason)
}
type Change = {
  id?: string
  name?: string
  op: string
  verified?: boolean
  unchangedOthers?: boolean
  material?: MaterialReadback | null
  beforeMaterial?: MaterialReadback | null
}
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)
export function sameFrame(a: Attachment, b: Attachment, task: Task) {
  const s = task.scene
  if (
    !s ||
    !a.camera ||
    !a.cameraId ||
    !a.pose ||
    !b.pose ||
    !a.colorProfile ||
    !a.shading ||
    !a.previewQuality ||
    a.previewSize?.length !== 2 ||
    !a.previewSize.every((x) => x > 0)
  )
    return false
  return (
    a.view === 'camera' &&
    b.view === 'camera' &&
    a.instance === s.instance &&
    b.instance === s.instance &&
    a.camera === s.camera &&
    b.camera === s.camera &&
    a.cameraId === s.cameraId &&
    b.cameraId === s.cameraId &&
    a.version === s.version &&
    b.version === s.version + 1 &&
    a.frame === s.frame &&
    b.frame === s.frame &&
    a.shading === b.shading &&
    same(a.colorManagement, b.colorManagement) &&
    same(a.colorProfile, b.colorProfile) &&
    same(a.previewSize, b.previewSize) &&
    same(a.previewQuality, b.previewQuality) &&
    same(a.pose, b.pose)
  )
}

export function verifyChanges(ops: Reply['operations'], changes: Change[], state: Scene, before: Scene) {
  const messages: string[] = []
  const fail = () => {
    throw t(
      '已收到回执，但最终材质或非目标物体未通过核对。',
      'A receipt arrived, but the final material or other objects could not be verified.',
    )
  }
  const materials = ops.filter((o) => o.op === 'material')
  if (materials.length && materials.length === ops.length) {
    const ids = new Set(materials.map((o) => o.id))
    const actual = new Map(state.objects.map((o) => [o.id, o]))
    if (
      state.objects.length !== before.objects.length ||
      actual.size !== state.objects.length ||
      before.objects.some(
        (o) => !ids.has(o.id) && (!actual.has(o.id) || !same(actual.get(o.id)?.material, o.material)),
      )
    )
      fail()
  }
  for (const [i, op] of ops.entries()) {
    if (op.op !== 'material') continue
    const changed = changes[i]
    const selected = state.objects.filter((o) => o.id === op.id)
    const after = selected[0]?.material
    const prior = changed?.beforeMaterial
    const rough = op.roughness ?? prior?.roughness
    const rgb = op.color
    if (
      !after ||
      selected.length !== 1 ||
      changed?.op !== 'material' ||
      changed.id !== op.id ||
      changed.verified !== true ||
      changed.unchangedOthers !== true ||
      !same(after, changed.material) ||
      !Array.isArray(rgb) ||
      rgb.length !== 3 ||
      after.color.length !== 3 ||
      after.color.some((x, j) => Math.abs(x - rgb[j]) > 1e-5) ||
      (typeof rough === 'number' && (after.roughness == null || Math.abs(rough - after.roughness) > 1e-5)) ||
      (prior?.kind === 'ramp' &&
        (after.kind !== 'ramp' ||
          !after.stops?.length ||
          after.stops.length !== prior.stops?.length ||
          !same(prior.sources, after.sources)))
    )
      return fail()
    const texture =
      after.grain && prior?.grain
        ? t('保留了原有程序纹理。', 'Existing procedural texture retained.')
        : after.kind === 'plain'
          ? t('这是纯色材质，没有新增木纹贴图。', 'This is a solid color. No wood texture was added.')
          : ''
    const roughness =
      after.roughness == null
        ? t('粗糙度由节点控制', 'Node-driven roughness')
        : t('粗糙度 ', 'Roughness ') + Number(after.roughness.toFixed(4))
    messages.push(
      selected[0].name + t(' 的颜色已核对，', ' color verified. ') + roughness + t('。', '. ') + texture,
    )
  }
  if (messages.length === ops.length && ops.length)
    return {
      stage: 'verified' as const,
      text: messages.join('\n') + t('其他物体的材质未变。', ' Other objects’ materials are unchanged.'),
    }
  return {
    stage: 'written' as const,
    text:
      t('Blender 已写入，回读场景版本为 ', 'Blender applied the changes. Scene version ') +
      'v' +
      state.version +
      t('。请在视口核对效果。', '. Inspect the result in the viewport.'),
  }
}

async function commit(msg: Message) {
  if (!wb.scene || running !== msg || stopping || !msg.reply) throw t('任务已停止', 'Task stopped')
  const task = msg.task
  if (!task.scene) throw t('纯聊天不能写入工程', 'This conversation has no editable scene')
  if (wb.chat.id === task.session) wb.comparison = undefined
  const beforeState = await rpc<Scene>('state')
  validate(task, beforeState)
  const { operations } = msg.reply
  requireScope(task, operations)
  if (stopping || running !== msg) throw t('已停止，未写入', 'Stopped before writing')
  msg.stage = 'applying'
  render()
  await wb.flush()
  if (stopping || running !== msg) throw t('已停止，未写入', 'Stopped before writing')
  const result = await rpc<{ version: number; changes: Change[] }>('apply', {
    opId: task.id,
    operations,
    expanded: !!task.expandSelection && canExpand(task),
    version: task.scene.version,
    approved: true,
  })
  msg.result =
    t('写入回执', 'Write receipt') + ' · v' + result.version + '\n' + JSON.stringify(result.changes, null, 2)
  msg.stage = 'readback'
  wb.update()
  const state = await rpc<Scene>('state')
  if (
    state.version !== result.version ||
    state.version !== task.scene.version + 1 ||
    state.instance !== task.scene.instance ||
    wb.chatProject !== task.project
  )
    throw t('版本不一致，需核对写入结果', 'Version mismatch. Check changes.')
  const review = verifyChanges(operations, result.changes, state, beforeState)
  msg.stage = review.stage
  msg.outcome = review.text
  wb.curve = undefined
  wb.scene = state
  const a = task.assets.find((a) => a.view === 'camera' && a.frame != null && a.camera === state.camera)
  if (a && state.camera && wb.viewMode !== 'scene') {
    try {
      if (a.frame !== state.frame) {
        await rpc('seek', { frame: a.frame })
        wb.scene = await rpc<Scene>('state')
      }
      const after = await wb.readCapture('camera')
      const before = { ...a, path: a.original || a.path }
      if (!sameFrame(before, after, task) || wb.chatProject !== task.project)
        throw t('机位、帧或预览设置发生变化', 'Camera, frame or display settings changed')
      msg.before = before
      msg.after = after
      if (wb.chat.id === task.session) wb.comparison = [before, after]
    } catch (e) {
      msg.result += '\n' + t('缺少对比图', 'Comparison unavailable') + ' · ' + String(e)
    }
  }
}
function approve(msg: Message) {
  const task = msg.task,
    reply = msg.reply!
  if (!task.scene) throw t('当前没有可写工程', 'No editable project')
  requireScope(task, reply.operations)
  msg.stage = 'approval'
  wb.update()
  return wb.write(
    'apply',
    { operations: reply.operations },
    {
      source: task.agent,
      version: task.scene.version,
      frame: task.scene.frame,
      target: task.scene.selected,
      ...(task.expandSelection && canExpand(task) ? { expanded: true } : {}),
      affected: reply.operations.map(o => ({
        op: o.op,
        id: o.id,
        name: wb.scene?.objects.find(obj => obj.id === o.id)?.name ?? o.name ?? o.create ?? task.scene?.camera,
      })),
      operations: reply.operations,
    },
    task.scene.version,
    async () => {
      try {
        await commit(msg)
        finish(msg)
      } catch (e) {
        await discardProposal(msg, e)
      }
    },
    () => {
      msg.stage = 'cancelled'
      void discardProposal(msg, t('已拒绝，未应用提案', 'Declined. No changes applied.'))
    },
  )
}
async function perform(msg: Message, c: Chat) {
  const task = msg.task
  if (wb.chatProject !== task.project) throw t('项目已切换', 'Project changed')
  validate(task, task.scene ? await rpc<Scene>('state') : null)
  if (!wb.agent) await wb.checkAgent()
  if (!task.agent || task.agent !== c.agent) throw t('会话已切换', 'Session changed')
  if (c.agent === 'claude' && (!wb.agent?.claudeLoggedIn || !task.billingAccepted))
    throw t('请先在原客户端登录 Claude Code 并确认费用', 'Sign in to Claude Code and confirm billing')
  if (c.agent === 'codex' && (!wb.agent?.loggedIn || wb.agent.auth !== 'chatgpt'))
    throw t('仅支持登录 ChatGPT 的本机 Codex', 'Sign in to Codex via ChatGPT')
  if (c.agent === 'codex' && (!task.accountKey || task.accountKey !== wb.agent?.accountKey))
    throw t('账号已改变，请重新确认后发送', 'Account changed. Review before sending.')
  const references = task.assets.flatMap(({ reference }) =>
    reference ? [{ refId: reference.refId, excluded: reference.excluded }] : [])
  const images = task.assets.filter((a) => !a.reference && a.image).map((a) => a.path)
  if (
    c.agent === 'codex' &&
    (images.length || task.assets.some(a => a.reference && a.image)) &&
    task.model &&
    wb.agent?.imageModels &&
    !wb.agent.imageModels.includes(task.model)
  )
    throw t('该模型不支持图片', 'This model does not accept images')
  await wb.flush()
  if (stopping || running !== msg) {
    finish(msg, t('已停止', 'Stopped'))
    return
  }
  await rpc('agent_start', {
    opId: task.id,
    session: c.id,
    accountKey: task.accountKey,
    project: task.project,
    chatOnly: !task.scene,
    discussion: !!task.discussion,
    agent: c.agent,
    billingAccepted: task.billingAccepted,
    thread: c.thread || undefined,
    model: task.model || undefined,
    effort: task.effort || undefined,
    text: task.text || t('请根据附件处理', 'Review the attachments'),
    images,
    references,
    scene: context(task),
  })
  msg.stage = 'responding'
  // A stop can arrive while the host is validating the start request.
  if (stopping) run(rpc('agent_stop', { opId: task.id }))
  while (running === msg) {
    const reply = await rpc<Reply>('agent_poll', { opId: task.id })
    if (running !== msg) return
    if (reply.state === 'error' && reply.text?.startsWith('Another Codex window is writing')) {
      reply.text = t('同一会话正由另一个 Codex 窗口写入。请在那里完成或关闭该会话，再从此处重试。本轮尚未发送。', reply.text)
    }
    msg.reply = reply
    if (reply.thread && c.thread !== reply.thread) {
      c.thread = reply.thread
      c.directory = reply.directory
      wb.update()
    }
    render()
    if (reply.state === 'done') {
      if (stopping) throw t('已停止，未执行提案', 'Stopped before applying proposal')
      if (!reply.operations?.length) {
        msg.stage = 'answered'
        return finish(msg)
      }
      if (!task.scene) throw t('离线对话不执行任何提案', 'Offline chat cannot apply edits')
      validate(task, await rpc<Scene>('state'))
      if (stopping || running !== msg) throw t('任务已停止', 'Task stopped')
      return approve(msg)
    }
    if (reply.state !== 'running')
      throw reply.state === 'stopped'
        ? t('已停止，等待任务已暂停', 'Stopped. Queue is paused.')
        : reply.text || reply.state
    await new Promise((r) => setTimeout(r, 350))
  }
}
export function resume() {
  if (running || wb.writing || wb.pending || !wb.chatProject) return
  const task = wb.doc.queue[0]
  if (!task) return
  const c = wb.doc.sessions.find((s) => s.id === task.session)
  if (!c || c.archived) return
  paused = false
  const msg: Message = { task, stage: 'preparing' }
  wb.doc.queue.shift()
  c.history.push(msg)
  running = msg
  wb.streaming = true
  wb.update()
  perform(msg, c).catch((e) => discardProposal(msg, e))
}
export async function stop() {
  const msg = running
  if (!msg || stopping) return
  paused = true
  stopping = true
  render()
  if (wb.writing) {
    // Blender applies an approved batch atomically. Once dispatched, wait
    // for its readback and keep the rest of the queue paused.
    wb.note(t('停止中，等待当前写入回执。后续任务已暂停。', 'Stopping after the current write. The queue is paused.'))
    return
  }
  if (wb.modal === 'approve') {
    wb.dialog()
    return
  }
  await rpc('agent_stop', { opId: msg.task.id })
  if (running === msg) wb.note(t('停止中…', 'Stopping…'))
}
wb.stopAgent = stop
