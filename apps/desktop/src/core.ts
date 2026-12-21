import { flushSync } from 'react-dom'
import { prepare, transfer, type Ticket, type Surface } from './playback'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open, save } from '@tauri-apps/plugin-dialog'
import { useSyncExternalStore } from 'react'
import type {
  Arguments,
  Attachment,
  Chat,
  Curve,
  Doc,
  Job,
  Page,
  Prefs,
  Project,
  Scene,
  Setup,
  Status,
  View,
  Dialog,
} from './types'

export const rpc = <T = void>(action: string, args: Arguments = {}) =>
  invoke<T>('workbench', { action, args })
export const id = () => crypto.randomUUID()
export const t = (zh: string, en: string) => (wb.prefs.language === 'zh-CN' ? zh : en)
export const appTitle = () => t('Enargeia · 显境', 'Enargeia')
export const run = (work: Promise<unknown>) => void work.catch((e) => wb.note(e))
const serial = new Set<() => void>()
let rev = 0
export function render() {
  rev++
  for (const callback of serial) callback()
}
const listen = (f: () => void) => {
  serial.add(f)
  return () => {
    serial.delete(f)
  }
}
export function useWorkbench() {
  useSyncExternalStore(listen, () => rev)
  return wb
}
export function newChat(name: string, agent: Chat['agent'] = 'codex'): Chat {
  return { id: id(), name, agent, history: [], text: '', assets: [] }
}
export function blank(): Doc {
  const a = newChat('Codex')
  return {
    sessions: [a],
    active: a.id,
    queue: [],
    page: 'scene',
    layout: 0,
    split: 49,
    width: 26,
    hide: false,
    short: false,
    loop: true,
    guides: false,
    poses: [],
    presets: {},
  }
}
type Approval = { title: string; details: unknown; perform: () => Promise<void>; cancel?: () => void }
class Workbench {
  doc = blank()
  private scratch?: { id: string; doc: Doc }
  get chatProject() {
    return this.project?.id || this.scratch?.id
  }
  referenceWrites = 0
  refMember?: string
  refDetail?: string
  private restoreChats() {
    for (const chat of this.doc.sessions) {
      for (const a of chat.assets) {
        const ref = a.reference
        if (ref && ['queued', 'importing', 'changing'].includes(ref.state)) {
          ref.state = 'failed'
          ref.error = t('上次操作中断，请重试或重新定位。', 'Interrupted. Retry or locate the source again.')
        }
      }
      for (const msg of chat.history) {
        if (!msg.stage || !['preparing', 'responding', 'applying', 'approval', 'readback'].includes(msg.stage)) continue
        msg.stage = 'uncertain'
        msg.outcome = t('上次任务中断，先核对现场和历史。没有自动重试。', 'Interrupted. Check history and scene before retrying.')
        if (!chat.text && !chat.assets.length && !msg.result) {
          chat.text = msg.task.text
          chat.assets = structuredClone(msg.task.assets)
        }
      }
    }
  }
  prefs: Prefs = { language: navigator.language.startsWith('zh') ? 'zh-CN' : 'en', permission: 'ask' }
  setup?: Setup
  release?: { channel: 'github' | 'signed'; available: boolean; version?: string; ahead?: boolean; notes?: string }
  updateError = ''
  looking = false
  async checkUpdate() {
    if (this.looking) return
    this.looking = true
    this.updateError = ''
    this.release = undefined
    render()
    try {
      this.release = await invoke('check_update')
      this.updateError = ''
    } catch (e) {
      this.updateError = String(e)
      this.release = undefined
    } finally {
      this.looking = false
      render()
    }
  }
  async install() {
    if (
      this.project ||
      this.pending ||
      this.streaming ||
      this.activeJobs.length ||
      this.release?.channel !== 'signed' ||
      !this.release.available ||
      !this.release.version ||
      this.looking
    )
      return
    this.looking = true
    render()
    try {
      const jobs = await rpc<Job[]>('jobs')
      if (jobs.some((j) => ['rendering', 'pausing', 'encoding', 'preparing'].includes(j.state)))
        throw t('请先等待渲染结束', 'Wait for active jobs')
      await invoke('install_update', { version: this.release.version })
    } finally {
      this.looking = false
      render()
    }
  }

  project?: Project
  agent?: Status
  jobs: Job[] = []
  renderAlerts: string[] = []
  renderFocus?: { project: string; id: string }
  // Only notify on observed transitions. Existing results at startup are history.
  receiveJobs(jobs: Job[]) {
    const previous = new Map(this.jobs.map((j) => [j.id, j]))
    const alerts = new Set<string>()
    for (const job of jobs) {
      if (job.state !== 'done' && job.state !== 'error') continue
      const old = previous.get(job.id)
      if (!old || old.project !== job.project) continue
      const background = this.pending || this.project?.id !== job.project || this.doc.page !== 'render'
      if ((background && old.state !== job.state) || this.renderAlerts.includes(job.id)) alerts.add(job.id)
    }
    this.jobs = jobs
    this.renderAlerts = [...alerts]
  }
  dismissRender(id: string) {
    this.renderAlerts = this.renderAlerts.filter((key) => key !== id)
    render()
  }
  async openRender(job: Job) {
    if (this.pending || this.modal || this.writing || this.frozen) return
    const active = this.project
    if (active?.id !== job.project) {
      await this.detect()
      if (this.modal || this.project !== active || this.pending) return
      const target = this.setup?.projects.find((p) => p.id === job.project)
      if (!target || target.missing) {
        this.dialog('recent')
        return
      }
    }
    if (!this.jobs.some((j) => j.id === job.id && j.project === job.project))
      throw t('任务已移出队列', 'Job removed from queue')
    // Reuse the normal save/discard/cancel flow. Keep the alert on cancellation.
    if (active?.id !== job.project) return this.open({ id: job.project, renderJob: job.id })
    this.renderFocus = { project: job.project, id: job.id }
    this.go('render')
  }
  scene?: Scene
  curve?: Curve
  error = ''
  notice = ''
  private noticeDialog?: Dialog
  webgl = false
  pending = false
  writing = false
  lensBusy = false
  frozen = false
  streaming = false
  stopAgent?: () => Promise<void>
  refreshJobs?: () => Promise<void>
  modal: Dialog = ''
  approval?: Approval
  attachment?: Attachment
  comparison?: [Attachment, Attachment]
  visible = false
  private toast?: number
  private debounce?: number
  private persisting = Promise.resolve()
  persistError = ''
  private poll?: Project
  private navigationUntil = 0
  private navigationReadback?: number
  // Defer only the periodic state poll. Explicit RPC reads before editing,
  // seeking or taking a reference retain their full validation.
  get navigating() { return performance.now() < this.navigationUntil }
  navigatingNow() {
    const project = this.project
    this.navigationUntil = performance.now() + 240
    window.clearTimeout(this.navigationReadback)
    this.navigationReadback = window.setTimeout(() => {
      this.navigationReadback = undefined
      if (project && project === this.project && !this.pending && !this.writing &&
          this.migration === 'idle' && !this.presenting) run(this.refresh())
    }, 250)
  }
  private sequence = 0
  playing = false
  seekFrame?: number
  private seeking = false
  activeView: View = 'scene'
  mode = ''
  shadeView: View = 'scene'
  move = false
  mark = false
  private recent?: Arguments
  private exit = false
  get exiting() {
    return this.exit
  }
  get chat() {
    return this.doc.sessions.find((s) => s.id === this.doc.active)!
  }
  get writable() {
    return (
      !!this.scene &&
      !this.error &&
      !this.visible &&
      !this.writing &&
      !this.lensBusy &&
      !this.pending &&
      !this.streaming &&
      this.prefs.permission !== 'read'
    )
  }
  note(v: unknown, scope: 'global' | 'dialog' = 'global') {
    this.notice = String(v)
    this.noticeDialog = scope === 'dialog' ? this.modal : undefined
    window.clearTimeout(this.toast)
    this.toast = window.setTimeout(() => {
      this.notice = ''
      this.noticeDialog = undefined
      render()
    }, 6000)
    render()
  }
  dialog(which: Dialog = '') {
    if (this.migration !== 'idle') return
    if (this.noticeDialog && this.noticeDialog !== which) {
      window.clearTimeout(this.toast)
      this.notice = ''
      this.noticeDialog = undefined
    }
    if (which) this.pause()
    if (this.modal === 'approve' && this.approval) {
      const a = this.approval
      this.approval = undefined
      a.cancel?.()
    }
    this.modal = which
    this.mark = false
    render()
  }
  // Serialize rapid changes so consecutive controls cannot erase each other's values.
  private preferencesSaved = Promise.resolve()
  migration: 'idle' | 'moving' | 'restart' = 'idle'
  preference(delta: Partial<Prefs>) {
    if (this.migration !== 'idle') return
    this.preferencesSaved = this.preferencesSaved.then(async () => {
      const prefs = { ...this.prefs, ...delta }
      await rpc('prefs', { prefs })
      this.prefs = prefs
      document.documentElement.lang = prefs.language
      render()
    }).catch(e => this.note(e))
  }
  async moveStorage(plan: Arguments) {
    if (this.referenceWrites || this.pending || this.streaming || this.writing || this.lensBusy || this.frozen ||
        this.activeJobs.length || this.visible || this.error || this.migration !== 'idle')
      throw t('等待所有写入结束，并先隐藏 Blender。', 'Finish writes and hide Blender first.')
    const was = this.project
    this.pending = true
    this.migration = 'moving'
    render()
    try {
      await this.preferencesSaved
      await this.flush()
      if (was) {
        // Never discard. The host checks dirty state again before the close.
        await rpc('close', { discard: false })
        this.clearProject()
      }
      const result = await rpc<{path:string;restart:boolean}>('storage_move', plan)
      if (result.restart) this.migration = 'restart'
      else await this.detect()
      return result
    } finally {
      this.pending = false
      if (this.migration === 'moving') this.migration = 'idle'
      render()
    }
  }
  update(p: Partial<Doc> = {}) {
    if (p.active && p.active !== this.doc.active) this.comparison = undefined
    Object.assign(this.doc, p)
    // Foreground reads are bound to the persisted active session. Queue
    // its change before rendering a new session's thumbnails.
    if (p.active) run(this.flush())
    render()
    if (!p.active && this.chatProject) {
      window.clearTimeout(this.debounce)
      this.debounce = window.setTimeout(() => run(this.flush()), 300)
    }
  }
  get persisted() {
    return this.persisting
  }
  flush() {
    window.clearTimeout(this.debounce)
    if (!this.chatProject) return this.persisting
    const id = this.chatProject,
      doc = structuredClone(this.doc)
    this.persisting = this.persisting
      .catch(() => {})
      .then(() => rpc('persist', { id, doc }))
      .then(
        () => {
          this.persistError = ''
        },
        (e) => {
          this.persistError = String(e)
          throw e
        },
      )
    return this.persisting
  }
  async bootstrap() {
    const s = await rpc<Setup>('bootstrap')
    const scratch = await rpc<{id:string;doc:Partial<Doc>}>('chat_space')
    this.doc = { ...blank(), ...scratch.doc }
    if (!this.chat) this.doc = blank()
    this.scratch = { id: scratch.id, doc: this.doc }
    this.restoreChats()
    this.setup = s
    this.prefs = { ...this.prefs, ...s.prefs }
    document.documentElement.lang = this.prefs.language
    this.visible = s.visible
    render()
    if (s.project && s.projects.some((p) => p.id === s.project?.id && p.missing)) this.dialog('recent')
    else if (s.project && !s.unclean && !s.project.unclean) await this.open({ id: s.project.id })
    else this.dialog('setup')
  }
  async detect() {
    const s = await rpc<Setup>('bootstrap')
    this.setup = s
    this.visible = s.visible
    render()
  }
  checking = false
  private identityCheck = false
  async refreshIdentity() {
    if (!this.agent || this.identityCheck || this.checking) return
    const prior = this.agent
    this.identityCheck = true
    try {
      const state = await rpc<Pick<Status, 'auth'|'accountKey'|'accountLabel'|'loggedIn'>>('agent_identity')
      if (this.agent === prior) {
        Object.assign(prior, state)
        render()
      }
    } catch {
      if (this.agent === prior) {
        Object.assign(prior, { loggedIn:false, accountKey:undefined, accountLabel:undefined, auth:null })
        render()
      }
    } finally {
      this.identityCheck = false
    }
  }
  // A probe includes a Blender-instance-specific MCP receipt. A late reply from
  // the wizard or a previous project must never become the current status.
  private agentProbe?: { project?: Project; work: Promise<void> }
  checkAgent() {
    const project = this.project
    if (this.agentProbe && this.agentProbe.project === project) return this.agentProbe.work
    const current = () => this.agentProbe?.work === work && this.project === project
    const work: Promise<void> = rpc<Status>('agent_status').then(status => {
      if (current()) this.agent = status
    }).catch(error => {
      if (!current()) return
      this.agent = undefined
      throw error
    }).finally(() => {
      if (this.agentProbe?.work === work) {
        this.agentProbe = undefined
        this.checking = false
        render()
      }
    })
    this.agentProbe = { project, work }
    this.checking = true
    render()
    return work
  }
  async choose() {
    const path = await open({ filters: [{ name: 'Blender', extensions: ['blend'] }] })
    if (path) await this.open({ path })
  }
  async save(copy = false) {
    await this.align()
    if (copy) {
      const path = await save({ filters: [{ name: 'Blender', extensions: ['blend'] }] })
      if (path) await rpc('save_as', { path })
    } else {
      await rpc('save')
      await this.refresh()
      this.note(t('工程已保存', 'Saved'))
    }
  }
  async requestExit(target?: Arguments) {
    if (this.migration === 'restart') {
      if (!target) await getCurrentWindow().destroy()
      return
    }
    if (this.lensBusy) throw t('请先结束调焦', 'Finish focusing first')
    if (this.pending || this.writing || this.frozen) throw t('等待当前操作完成', 'Waiting for current action')
    this.recent = target
    this.exit = !target
    if (this.project && !this.error) await this.refresh()
    if (this.scene?.dirty || this.error || this.streaming || (!target && this.activeJobs.length))
      return this.dialog('exit')
    await this.proceed(false)
  }
  get activeJobs() {
    return this.jobs.filter((j) => ['rendering', 'pausing', 'encoding', 'preparing'].includes(j.state))
  }
  async proceed(discard: boolean) {
    if (
      this.pending ||
      this.writing ||
      this.frozen ||
      this.streaming ||
      (this.exit && this.activeJobs.length)
    )
      throw t('请先停止任务', 'Stop active jobs first')
    if (!this.error && !discard) await this.align()
    if (this.referenceWrites) throw t('请先等待或取消附件导入', 'Finish or cancel attachment imports first')
    this.resetClock()
    this.pending = true
    render()
    try {
      if (this.project && this.scene?.dirty && !discard) await this.save()
      await this.flush()
      if (this.project) {
        await rpc('close', { discard })
        this.clearProject()
      }
      if (this.exit) {
        await this.preferencesSaved
        await getCurrentWindow().destroy()
      }
      else if (this.recent?.closeOnly) this.dialog('settings')
      else if (this.recent) await this.connect(this.recent)
    } finally {
      this.pending = false
      render()
    }
  }
  clearProject() {
    this.resetClock()
    this.navigationUntil = 0
    window.clearTimeout(this.navigationReadback)
    this.navigationReadback = undefined
    this.accepted = undefined
    this.stall = ''
    this.sequence++
    this.renderFocus = undefined
    this.scene = undefined
    this.curve = undefined
    this.project = undefined
    this.agent = undefined
    this.error = ''
    this.doc = this.scratch?.doc ?? blank()
    this.comparison = undefined
    this.attachment = undefined
    this.seekFrame = undefined
    this.mode = ''
    this.visible = false
    this.move = false
    this.mark = false
    // A mounted viewport can repaint from ResizeObserver or a frame reply
    // while migration / reconnect awaits the host. Commit the scene teardown
    // and unsubscribe its observers before yielding to the next event.
    flushSync(() => render())
  }
  open(args: Arguments) {
    return this.requestExit(args)
  }
  private async connect({ renderJob, ...args }: Arguments) {
    this.dialog()
    try {
      await this.preferencesSaved
      const p = await rpc<Project>('open', {
        ...args,
        blender: this.prefs.blender || this.setup?.blender || undefined,
      })
      this.project = p
      this.activeView = p.doc?.page && p.doc.page !== 'scene' ? 'camera' : 'scene'
      this.doc = { ...blank(), ...p.doc, loop: p.doc?.loop ?? (this.prefs.defaultLoop !== false) }
      if (!this.chat) this.doc = { ...blank(), loop: this.prefs.defaultLoop !== false }
      this.restoreChats()
      if (typeof renderJob === 'string' && p.id === args.id) {
        this.renderFocus = { project: p.id, id: renderJob }
        this.doc.page = 'render'
        this.activeView = 'camera'
      }
      this.visible = false
      this.agent = undefined
      if (
        this.doc.queue.length ||
        this.doc.sessions.some((s) => s.history.some((m) => !m.reply || m.reply.state === 'running'))
      )
        this.note(t('有待核对的任务，未自动重试', 'Interrupted tasks need review. No automatic retry.'))
      await this.detect()
      await this.refresh()
      if (this.scene && this.doc.frame != null && this.scene.frame !== this.doc.frame)
        window.setTimeout(() => {
          if (this.project === p) this.seek(this.doc.frame!)
        }, 0)
    } catch (e) {
      this.dialog('setup')
      throw e
    }
  }
  async show() {
    await this.align()
    if (this.lensBusy) throw t('请先结束调焦', 'Finish focusing first')
    if (!this.project) return
    await rpc('visible', { show: !this.visible })
    this.visible = !this.visible
    this.mode = ''
    await this.refresh()
  }
  get viewMode(): View | 'dual' {
    return this.doc.page === 'scene'
      ? 'scene'
      : this.doc.page === 'animation' && this.doc.layout !== 3
        ? 'dual'
        : 'camera'
  }
  go(page: Page, layout = this.doc.layout) {
    if (this.lensBusy) return
    const resume = this.playing ? this.scene?.frame : this.seekFrame
    this.resetClock()
    this.stall = ''
    this.mark = false
    this.activeView = page === 'scene' ? 'scene' : 'camera'
    this.update({ page, layout })
    this.dialog()
    if (resume != null) this.seek(resume)
    else run(this.refresh())
  }
  async refresh() {
    if (this.lensBusy) return
    if (!this.project || this.poll === this.project || this.presenting || this.frozen) return
    this.poll = this.project
    const project = this.project,
      seq = this.sequence
    try {
      const current = await rpc<Scene>('state')
      if (this.lensBusy || project !== this.project || seq !== this.sequence) return
      const prev = this.scene
      if (
        !prev ||
        prev.version !== current.version ||
        prev.camera !== current.camera ||
        prev.cameraId !== current.cameraId ||
        prev.instance !== current.instance ||
        prev.start !== current.start ||
        prev.end !== current.end
      )
        this.curve = undefined
      this.scene = current
      this.error = ''
      if (!this.pending && !this.playing && this.seekFrame == null && prev && prev.frame !== current.frame)
        this.update({ frame: current.frame })
      if (!this.visible && this.mode !== this.viewMode) {
        const mode = this.viewMode
        await rpc('views', { mode })
        if (project !== this.project || seq !== this.sequence) return
        this.mode = mode
      }
      render()
      if (this.doc.page === 'animation' && !this.curve && current.camera) {
        const curve = await rpc<Curve>('path')
        if (project === this.project && seq === this.sequence) this.curve = curve
      }
    } catch (e) {
      if (project === this.project && seq === this.sequence) {
        this.error = String(e)
        this.pause()
        this.mode = ''
      }
    } finally {
      if (this.poll === project) this.poll = undefined
      if (this.project === project && seq === this.sequence) render()
    }
  }
  private epoch = 1
  private request = 0
  // One live request (possibly already decoded), one explicit seek at most.
  // The stream owns a real-time clock. An epoch owns exactly one pass.
  private stream?: { id:number; origin:number; offset:number; first:number; step:number; inspect:boolean }
  private releaseWait?: () => void
  private pendingFrame?: { frame: number; epoch: number; time: number }
  private drain?: Promise<void>
  private accepted?: Ticket
  stall = ''
  get presenting() { return this.playing || this.seeking || !!this.stall }
  allows(stamp: Surface['stamp']) {
    return !!stamp && (!stamp.request || (stamp.project === this.project?.id &&
      stamp.cameraId === (this.scene?.cameraId || '') && this.accepted?.epoch === stamp.epoch &&
      this.accepted.request === stamp.request))
  }
  private resetClock() {
    this.stream = undefined
    this.releaseWait?.()
    this.epoch++
    this.pendingFrame = undefined
    this.seekFrame = undefined
    this.playing = false
  }
  pause() {
    if (!this.playing) return
    const shown = this.scene?.frame
    this.resetClock()
    if (shown != null && !this.pending) this.queueFrame(shown)
    render()
  }
  async align() {
    this.pause()
    const project = this.project
    while (this.drain) await this.drain
    if (project !== this.project || this.stall || this.seeking || this.playing)
      throw this.stall || t('等待视图同步后再试', 'Wait for the view to sync')
  }
  toggle() {
    if (this.playing) return this.pause()
    const s = this.scene
    if (!s || this.frozen || this.visible || this.pending || this.writing || this.lensBusy || !s.camera) return
    this.resetClock()
    this.playing = true
    this.stall = ''
    const from = s.frame >= s.end ? s.start : s.frame
    this.stream = {id:this.epoch,origin:performance.now(),offset:from - s.start,first:from - s.start,step:1000/s.fps,
      inspect:this.prefs.playbackMode === 'inspect'}
    this.queueFrame(from)
    render()
  }
  private async waitForFrame(due:number) {
    const left = due-performance.now()
    if (left<=0) return
    await new Promise<void>(resolve=>{
      const done=()=>{ window.clearTimeout(timer); this.releaseWait=undefined; resolve() }
      const timer=window.setTimeout(done,Math.ceil(left))
      this.releaseWait=done
    })
  }
  private advance(s:Scene, frame:number) {
    const stream=this.stream
    if (!stream || !this.playing || this.pendingFrame || this.stall) return
    const span=s.end-s.start+1
    if (frame===s.end && (!this.doc.loop || span===1)) {
      // Re-evaluate at full quality before capture or editing.
      this.seek(s.end)
      return
    }
    const next=stream.offset+1
    if(frame===s.end) {
      // The last pair is painted. Only now retire its epoch, then require the first pair.
      this.epoch++
      stream.offset=next
    } else if (stream.inspect) {
      stream.offset=next
    } else {
      const elapsed=stream.first+Math.floor((performance.now()-stream.origin)/stream.step)
      // Coalesce overdue intermediate frames without stepping past either seam.
      stream.offset=Math.min(next+(s.end-frame-1),Math.max(next,elapsed))
      // After a suspended window, discard whole missed cycles without replaying a backlog.
      if(elapsed-stream.offset>=span) stream.offset+=Math.floor((elapsed-stream.offset)/span)*span
    }
    this.queueFrame(s.start+stream.offset%span)
  }
  seek(frame: number, playing = false) {
    const s = this.scene
    if (!s || !Number.isFinite(frame) || this.frozen || this.pending || this.writing || this.lensBusy || this.visible) return
    if (!playing) this.resetClock()
    this.queueFrame(Math.max(s.start, Math.min(s.end, Math.round(frame))))
  }
  private queueFrame(frame: number) {
    this.stall = ''
    this.seekFrame = frame
    this.pendingFrame = { frame, epoch: this.epoch, time: performance.now() }
    window.dispatchEvent(new CustomEvent('wb:target', { detail: {...this.pendingFrame} }))
    if (this.drain) return
    this.seeking = true
    this.sequence++
    this.drain = this.pump().finally(() => {
      this.drain = undefined
      this.seeking = false
      if (this.pendingFrame) this.queueFrame(this.pendingFrame.frame)
      else if (!this.playing && !this.stall) run(this.refresh())
    })
  }
  private async pump() {
    let retried: number | undefined
    while (this.pendingFrame && this.scene && this.project) {
      const {frame, epoch, time} = this.pendingFrame
      this.pendingFrame = undefined
      const s: Scene = this.scene
      const ticket: Ticket = {epoch, request: ++this.request, mode: this.viewMode,
        project: this.project.id, instance: s.instance, version: s.version, camera: s.camera, cameraId: s.cameraId || ''}
      const stream=this.stream
      if (stream) ticket.stream=stream.id
      const due=stream ? stream.origin+stream.step*(stream.offset-stream.first) : time
      if (this.setup?.testRun) {
        const ms = Number(sessionStorage.getItem('wb-e2e-delay'))
        if ([50,100,200].includes(ms)) Object.assign(ticket,
          sessionStorage.getItem('wb-e2e-side') === 'camera' ? { delayCamera: ms } : { delayRpc: ms })
      }
      const current = () => epoch === this.epoch && this.project?.id === ticket.project &&
        this.scene?.instance === s.instance && this.scene?.camera === s.camera &&
        this.scene?.cameraId === s.cameraId && this.scene?.version === s.version && this.viewMode === ticket.mode
      try {
        if (this.mode !== ticket.mode) {
          await rpc('views', {mode: ticket.mode, instance: ticket.instance})
          if (!current()) continue
          this.mode = ticket.mode
        }
        const sent = performance.now()
        const {raw, shared, release} = await transfer(ticket, frame)
        try {
          if (!current()) continue
          const arrived = performance.now()
          // Hold at most one read-only buffer. Pause and context changes break the wait.
          if (stream && arrived<due) await this.waitForFrame(due)
          if (!current()) continue
          const {data, paint} = prepare(raw, ticket, frame)
          const ready=performance.now()
          flushSync(() => {
            paint()
            this.scene = {...s, ...data.pose, frame}
            this.accepted = ticket
            if (frame === this.seekFrame) this.seekFrame = undefined
            if (!this.playing) this.update({frame})
            else render()
          })
          window.dispatchEvent(new CustomEvent('wb:frame', {detail: {
            time, due, sent, arrived, ready, painted: performance.now(), frame, request: ticket.request, epoch,
            generation:data.generation, cache: data.cache || false, queue:data.queueMs, cacheBytes:data.cacheBytes,
            stream:stream?.id, ordinal:stream?.offset,
            shared, eval: data.evaluateMs, rpc: data.rpcMs, camera: data.cameraMs, scene: data.sceneMs,
          }}))
          // Give an overdue seam or inspection frame a browser refresh before
          // dispatching another request. The visible sequence must survive late IPC.
          if (stream && current() && (stream.inspect || frame===s.end || frame===s.start) &&
              performance.now() >= due + stream.step - 8 && !document.hidden &&
              typeof requestAnimationFrame === 'function') {
            await new Promise<void>(resolve=>{
              const resume=()=>{window.clearTimeout(timeout);window.cancelAnimationFrame(raf);this.releaseWait=undefined;resolve()}
              const timeout=window.setTimeout(resume,60)
              const raf=window.requestAnimationFrame(resume)
              this.releaseWait=resume
            })
          }
          retried=undefined
          if (current()) this.advance(s,frame)
        } finally { release() }
      } catch (e) {
        if (!current()) continue
        // Only repeat an idempotent seek after a transport timeout. A new
        // request number is mandatory. Identity failures must stay fatal.
        const recoverable=/Timeout seek,|Timed out waiting for matching views|WebView transfer timed out|Frame reader busy/i.test(String(e))
        const retry=!!stream && recoverable && retried!==epoch && !this.pendingFrame
        if(this.setup?.testRun)window.dispatchEvent(new CustomEvent('wb:interrupted',{detail:{
          epoch,frame,retry,message:String(e).slice(0,160)
        }}))
        if (retry) {
          retried=epoch
          this.queueFrame(frame)
          continue
        }
        this.resetClock()
        this.seekFrame = frame
        this.stall = String(e)
        this.note(this.stall)
      }
    }
  }

  async readCapture(view: View) {
    await this.align()
    if (this.lensBusy) throw t('请先结束调焦', 'Finish focusing first')
    const s = this.scene
    if (!s || this.seeking || this.frozen || this.pending || this.error)
      throw t('等待视图同步后再试', 'Wait for the view to sync')
    this.pause()
    this.frozen = true
    render()
    try {
      const { dataUrl, ...a } = await rpc<Attachment & { dataUrl?: string }>('capture', {
        view,
        frame: s.frame,
        version: s.version,
      })
      if (
        a.version !== s.version ||
        a.frame !== s.frame ||
        a.view !== view ||
        a.instance !== s.instance ||
        a.camera !== s.camera ||
        a.cameraId !== s.cameraId ||
        a.selected?.id !== s.selected?.id
      )
        throw t('场景已变化，请重新引用', 'Scene changed. Attach again.')
      return { ...a, image: true, role: 'view', name: a.selected?.name || a.camera || view }
    } finally {
      this.frozen = false
      render()
    }
  }
  async write(
    action: string,
    args: Arguments = {},
    details: unknown = args,
    version = this.scene?.version,
    perform?: () => Promise<void>,
    cancel?: () => void,
  ) {
    if (
      this.visible ||
      this.writing ||
      this.lensBusy ||
      this.pending ||
      (!perform && this.streaming) ||
      this.frozen ||
      this.error ||
      version == null ||
      this.prefs.permission === 'read'
    )
      throw t('只读、断线或任务执行中', 'Read-only, offline or busy')
    await this.align()
    const project = this.project,
      instance = this.scene?.instance,
      opId = id()
    const commit = async () => {
      if (
        this.writing ||
        this.lensBusy ||
        this.project !== project ||
        !instance ||
        this.scene?.instance !== instance ||
        this.scene?.version !== version ||
        this.prefs.permission === 'read'
      ) {
        cancel?.()
        throw t('状态已变化，请重新核对', 'State changed. Review again.')
      }
      this.writing = true
      render()
      try {
        if (perform) await perform()
        else await rpc(action, { ...args, version, approved: true, opId })
      } finally {
        this.sequence++
        this.curve = undefined
        await this.refresh()
        this.writing = false
        render()
      }
    }
    if (this.prefs.permission === 'auto' && !perform && action !== 'delete') await commit()
    else {
      this.approval = {
        title: project?.name + ' · v' + version + ' · ' + action,
        details,
        perform: commit,
        cancel,
      }
      this.dialog('approve')
    }
  }
  remove() {
    if (this.scene?.selected) run(this.write('delete', { id: this.scene.selected.id }, this.scene.selected))
  }
  undo() {
    run(this.write('undo'))
  }
}
export const wb = new Workbench()
