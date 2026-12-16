import { accentColor, resolvedTheme } from './theme'
import { useState, useEffect, useRef } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { GlassTabs } from '@/components/liquid-glass'
import { Switch } from '@/components/liquid-glass/controls/Switch'
import { wb, rpc, render, t, run, id } from './core'
import { B, I, IB, Drop, F } from './ui'
import { Ratio } from './Camera'
import { Viewport } from './Viewport'
import type { Job, RenderSettings, Scene } from './types'

let loading = false,
  refreshAgain = false,
  batch: string[] = [],
  attempt = ''
export async function job(id: string, command: string) {
  await rpc('job', { id, command })
  if (['cancel', 'pause', 'remove'].includes(command)) {
    batch = batch.filter((x) => x !== id)
    if (id === attempt || command === 'pause') batch = []
  }
  // Replace the array so an old poll cannot resurrect a job or regress a command.
  wb.receiveJobs(wb.jobs.filter((j) => command !== 'remove' || j.id !== id))
  render()
  await loadJobs()
}
export async function loadJobs() {
  if (loading) {
    refreshAgain = true
    return
  }
  loading = true
  try {
    const before = wb.jobs
    const jobs = await rpc<Job[]>('jobs')
    if (before !== wb.jobs) return // A newer enqueue receipt arrived while this poll was in flight.
    wb.receiveJobs(jobs)
    const active = jobs.find((j) => j.id === attempt)
    if (active && ['error', 'cancelled', 'paused'].includes(active.state)) batch = []
    if (batch.length && !wb.activeJobs.length) {
      const key = batch.shift()!
      if (jobs.some((j) => j.id === key && j.state === 'queued')) {
        attempt = key
        try {
          await rpc('job', { id: key, command: 'start' })
        } catch (e) {
          batch = []
          throw e
        }
      }
    }
    render()
  } finally {
    loading = false
    if (refreshAgain) {
      refreshAgain = false
      await loadJobs()
    }
  }
}
function status(state: string) {
  const states: Record<string, string> = {
    queued: '等待',
    rendering: '渲染中',
    pausing: '暂停中',
    paused: '已暂停',
    encoding: '合成与验片',
    done: '完成',
    error: '失败',
    cancelled: '已取消',
  }
  return t(states[state] || state, state)
}
export function RenderAlert() {
  const job = wb.jobs.find((j) => j.id === wb.renderAlerts[0])
  if (!job) return null
  const project = wb.setup?.projects.find((p) => p.id === job.project)
  const count = wb.renderAlerts.length
  const title = [project?.name || job.project, job.name, job.error].filter(Boolean).join(' · ')
  return (
    <div className="render-alert row gap-2">
      <div className="truncate" title={title} role="status">
        <b className={job.state === 'error' ? 'error' : 'text-blue-200'}>
          {job.state === 'error' ? t('渲染失败', 'Render failed') : t('渲染完成', 'Render complete')}
          {count > 1 && ' (' + count + ')'}
        </b>
        {' · ' + title}
      </div>
      <B small disabled={wb.pending || wb.writing || wb.frozen} click={() => run(wb.openRender(job))}>
        {job.project === wb.project?.id ? t('查看任务', 'View job') : t('返回源项目', 'Open source project')}
      </B>
      <IB
        small
        n="cross"
        label={t('关闭通知', 'Dismiss notification')}
        onClick={() => wb.dismissRender(job.id)}
      />
    </div>
  )
}

export function describeJob(job: Job) {
  const v = job.settings
  const fields = ['v' + job.version, v.camera, v.width + ' × ' + v.height, v.engine.replace('BLENDER_', '')]
  if (job.elapsedMs != null && (job.state === 'done' || job.state === 'error'))
    fields.push((job.elapsedMs / 1000).toFixed(2) + ' s')
  return fields.join(' · ')
}

// Rust verifies the unique sorted list and generates its thumbnail from the lowest frame.
export function orderedFrames(job: Job) {
  return [...new Set(job.settings.frames ?? [job.settings.start])].sort((a, b) => a - b)
}
export function testHistory(jobs: Job[], project: string, camera: string, cameraId?: string) {
  // The database returns jobs in descending last-update order, including retries.
  const tests = jobs.filter(
    (j) =>
      j.project === project &&
      j.settings.frames?.length &&
      (cameraId ? j.settings.cameraId === cameraId : j.settings.camera === camera),
  )
  const last = tests.find((j) => j.state === 'done' || j.state === 'error')
  return {
    failed: last?.state === 'error' ? last : undefined,
    success: tests.find((j) => j.state === 'done'),
  }
}
export function FramePreview({ id, frame, name }: { id: string; frame: number; name: string }) {
  const [result, setResult] = useState<{ id: string; frame: number; src?: string; error?: string }>()
  useEffect(() => {
    let stale = false
    rpc<{ dataUrl: string }>('preview', { id, frame }).then(
      (v) => {
        if (!stale) setResult({ id, frame, src: v.dataUrl })
      },
      (e) => {
        if (!stale) setResult({ id, frame, error: String(e) })
      },
    )
    return () => {
      stale = true
    }
  }, [id, frame])
  if (result?.id !== id || result.frame !== frame)
    return <span role="status">{t('读取试片…', 'Reading frame…')}</span>
  return result.src ? (
    <img className="w-full h-full object-contain" src={result.src} alt={name + ' · ' + F(frame)} />
  ) : (
    <span role="alert" className="error">
      {t('帧读取失败', 'Frame unavailable')} · {result.error}
    </span>
  )
}
function name() {
  return 'Shot-' + new Date().toISOString().slice(0, 10) + '-' + id().slice(0, 6)
}
export function sourceShot(scene: Scene) {
  return [scene.width, scene.height, scene.fps, scene.start, scene.end].join('/')
}
function presetKey(scene: Scene) {
  return 'camera:' + scene.cameraId
}
export function initial(scene: Scene, presets: Record<string, RenderSettings>): RenderSettings {
  const { camera, cameraId, start, end, width, height, fps } = scene
  const saved = cameraId && presets[presetKey(scene)]
  const current = sourceShot(scene)
  const preset = saved && saved.cameraId === cameraId ? saved : undefined
  const refresh = !preset || preset.sourceShot !== current
  return {
    format: wb.setup?.ffmpeg ? 'mp4' : 'png',
    name: name(),
    engine: 'BLENDER_WORKBENCH',
    samples: 8,
    denoise: false,
    transparent: false,
    motionBlur: false,
    device: 'CPU',
    ...preset,
    start: refresh ? start : preset.start,
    end: refresh ? end : preset.end,
    width: refresh ? width : preset.width,
    height: refresh ? height : preset.height,
    fps: refresh ? fps : preset.fps,
    camera,
    cameraId,
    sourceShot: current,
    testList: refresh ? undefined : preset.testList,
  }
}
export function testFrames(value: string, settings: RenderSettings) {
  const frames = [
    ...new Set(
      value
        .trim()
        .split(/[,，\s]+/)
        .map((x) => Number(x.replace(/^F/i, ''))),
    ),
  ]
  if (!value.trim() || frames.some((f) => !Number.isInteger(f) || f < settings.start || f > settings.end))
    throw t('试片帧号超出范围', 'Invalid test frame')
  return frames.sort((a, b) => a - b)
}
// PNG test frames are independent of the delivery container, filename and codec.
export function sameRender(left:RenderSettings, right:RenderSettings) {
  const fields: (keyof RenderSettings)[] = [
    'camera',
    'cameraId',
    'start',
    'end',
    'width',
    'height',
    'fps',
    'engine',
    'samples',
    'device',
    'motionBlur',
    'denoise',
    'transparent',
  ]
  return fields.every(field=>left[field]===right[field])
}
export function trialIsStale(job:Job, version:number, settings:RenderSettings, list:string) {
  if (job.version!==version || !sameRender(job.settings, settings)) return true
  if (!job.settings.frames?.length) return false
  try {
    return testFrames(list,settings).join()!==orderedFrames(job).join()
  } catch { return true }
}
// Match the actual test request. An ordinary movie/sequence job never occupies the test button.
export function activeTest(jobs: Job[], project: string, version: number, v: RenderSettings, list: string) {
  let frames: number[]
  try {
    frames = testFrames(list, v)
  } catch {
    return undefined
  }
  return jobs.find(
    (j) =>
      j.version === version &&
      j.project === project &&
      ['queued', 'rendering', 'pausing', 'paused', 'encoding'].includes(j.state) &&
      j.settings.frames?.length &&
      orderedFrames(j).join(',') === frames.join(',') &&
      sameRender(j.settings, v) &&
      (j.settings.folder || '') === (v.folder || ''),
  )
}
export function TestButton({
  ticket,
  busy,
  disabled,
  submit,
}: {
  ticket?: Job
  busy: boolean
  disabled?: boolean
  submit: () => void
}) {
  return (
    <B primary disabled={busy || disabled || !!ticket} click={submit}>
      <I n="frame" />
      {ticket
        ? t('试片 · ', 'Test · ') + status(ticket.state)
        : busy
          ? t('请稍候…', 'Please wait…')
          : t('渲染试片', 'Render test frames')}
    </B>
  )
}
function Queue({ jobs, preview }: { jobs: Job[]; preview: (j: Job) => void }) {
  const waiting = jobs.filter((j) => j.state === 'queued')
  const busy = wb.activeJobs.length > 0
  return (
    <>
      <div className="row justify-between">
        <h3>
          {t('渲染队列', 'Render queue')} · {jobs.length}
        </h3>
        <B
          small
          disabled={!waiting.length || busy}
          click={() => {
            attempt = ''
            batch = waiting.map((j) => j.id).reverse()
            run(loadJobs())
          }}
        >
          {t('依次开始', 'Start queue')}
        </B>
      </div>
      {jobs.map((j) => {
        const v = j.settings,
          active = ['rendering', 'pausing', 'encoding'].includes(j.state),
          done = j.state === 'done'
        const control = (cmd: string) => run(job(j.id, cmd))
        return (
          <section className="job stack" key={j.id} id={'job-' + j.id} tabIndex={-1}>
            <div className="row justify-between gap-2">
              <b className="truncate">{j.name}</b>
              <span className="sub">
                {status(j.state)} · {j.completed}/{j.total}
              </span>
            </div>
            <small>
              {describeJob(j)} · {v.format.toUpperCase()} · {v.fps} fps · {v.format==='png' ? 'PNG 8-bit' : t('H.264 · 8 位 · 无声','H.264 · 8-bit · Silent')}
              {v.frames && ' · ' + orderedFrames(j).map(F).join(', ')}
            </small>
            <progress aria-label={j.name} max={j.total} value={j.completed} />
            {j.error && <span className="error">{j.error}</span>}
            <div className="row flex-wrap gap-2">
              {done ? (
                <>
                  <B small click={() => preview(j)}>
                    {t('查看', 'View')}
                  </B>
                  {v.format !== 'png' && (
                    <B primary small click={() => control('play')}>
                      {t('播放', 'Play')}
                    </B>
                  )}
                  <IB
                    small
                    n="folder"
                    label={t('打开目录', 'Open folder')}
                    onClick={() => control('folder')}
                  />
                  <B small click={() => run(navigator.clipboard.writeText(j.path))}>
                    {t('复制路径', 'Copy path')}
                  </B>
                </>
              ) : (
                <>
                  {active ? (
                    <B small disabled={j.state !== 'rendering'} click={() => control('pause')}>
                      {t('暂停', 'Pause')}
                    </B>
                  ) : (
                    <B primary small disabled={busy} click={() => control('start')}>
                      {j.state === 'queued'
                        ? t('开始', 'Start')
                        : j.state === 'paused'
                          ? t('继续', 'Resume')
                          : t('重试', 'Retry')}
                    </B>
                  )}
                  {j.state !== 'cancelled' && (
                    <B
                      small
                      danger
                      disabled={j.state === 'encoding' || j.state === 'pausing'}
                      click={() => control('cancel')}
                    >
                      {t('取消', 'Cancel')}
                    </B>
                  )}
                  {!active && j.state !== 'queued' && (
                    <B small disabled={busy} click={() => control('retryAs')}>
                      {t('另存重试', 'Retry with new name')}
                    </B>
                  )}
                </>
              )}
              <IB
                n="cross"
                small
                disabled={active}
                label={t('移出队列，保留文件', 'Remove from queue and keep files')}
                onClick={() => control('remove')}
              />
            </div>
            <small className="select-text break-all">{j.path}</small>
          </section>
        )
      })}
    </>
  )
}
export function Render() {
  const s = wb.scene!
  return <ShotOutput key={JSON.stringify([s.instance, s.cameraId, s.camera, sourceShot(s)])} />
}
function riskLabel(label: string) {
  const names: Record<string, string> = {
    compositor: t('合成节点', 'Compositor'),
    sequencer: t('序列编辑器', 'Video sequencer'),
    markers: t('标记切镜', 'Camera markers'),
    'high-bit-depth': t('高位深', 'High bit depth'),
    multiview: t('多视图', 'Multiview'),
    border: t('局部渲染', 'Render border'),
  }
  return names[label] || label
}
function ShotOutput() {
  const scene = wb.scene!,
    doc = wb.doc
  const jobs = wb.jobs.filter((j) => j.project === wb.project?.id)
  const focus = wb.renderFocus
  const camera = scene.camera
  const [v, set] = useState<RenderSettings>(() => initial(scene, doc.presets))
  const legacy = Object.hasOwn(doc.presets, camera) && doc.presets[camera]
  const risks = scene.renderRisks || []
  const riskKey = JSON.stringify([scene.version, risks])
  const [consent, accept] = useState('')
  const sending = useRef(false)
  const [busy, pending] = useState(false),
    [previewId, preview] = useState<string>()
  const [frame, seek] = useState(0)
  const [failure, fail] = useState<{ camera: string; reason: string; version: number }>()
  const list =
    v.testList ??
    [...new Set([v.start, scene.frame, v.end].filter((n) => n >= v.start && n <= v.end))].join(', ')
  const show = jobs.find((j) => j.id === previewId && j.state === 'done')
  const { failed, success } = testHistory(jobs, wb.project!.id, camera, scene.cameraId)
  const preflight = failure?.camera === camera ? failure : undefined
  const problem = preflight || failed
  const prior =
    show &&
    (trialIsStale(show, scene.version, v, list) ||
      show.settings.cameraId !== scene.cameraId ||
      (show.settings.frames && (show.settings.camera !== camera || !!problem || success?.id !== show.id)))
  function select(j: Job) {
    preview(j.id)
    seek(orderedFrames(j)[0])
  }
  const formats = wb.setup?.ffmpeg ? ['mp4', 'mov', 'png'] : ['png']
  const engines = ['BLENDER_WORKBENCH', 'BLENDER_EEVEE', 'CYCLES']
  const options = ['1080p', '4K', 'Custom']
  const fields: [keyof RenderSettings, string][] = [
    ['width', t('宽', 'Width')],
    ['height', t('高', 'Height')],
    ['start', t('起始帧', 'From')],
    ['end', t('结束帧', 'To')],
    ['fps', 'FPS'],
  ]
  function update(delta: Partial<RenderSettings>) {
    const next = { ...v, ...delta }
    set(next)
    if (scene.cameraId) doc.presets[presetKey(scene)] = next
    wb.update()
  }
  async function folder() {
    const path = await open({ directory: true })
    if (path && wb.doc === doc) update({ folder: path })
  }
  async function enqueue(test = false) {
    if (sending.current || blocked) return
    sending.current = true
    let accepted = false
    pending(true)
    try {
      const args = test ? { ...v, name: 'Test-' + name(), frames: testFrames(list, v), format: 'png' } : v
      const j = await rpc<Job>('enqueue', {
        ...args,
        testList: undefined,
        acceptedRisks: risks,
        version: scene.version,
        instance: scene.instance,
      })
      accepted = true
      // A short job may finish before the next polling interval.
      if (!wb.jobs.some((x) => x.id === j.id)) wb.jobs = [j, ...wb.jobs]
      if (!test && wb.doc === doc) update({ name: name() })
      if (test) {
        fail(undefined)
        if (!wb.activeJobs.length) await job(j.id, 'start')
        else wb.note(t('已有任务运行，试片已入队', 'Busy. Test frames were queued.'))
      }
      await loadJobs()
    } catch (e) {
      if (test && !accepted) fail({ camera, reason: String(e), version: scene.version })
      wb.note(e)
      throw e
    } finally {
      sending.current = false
      pending(false)
    }
  }
  useEffect(() => {
    if (!focus || wb.project?.id !== focus.project || wb.error) return
    const target = jobs.find((j) => j.id === focus.id)
    if (!target) return
    const element = document.getElementById('job-' + target.id)
    if (!element) return
    element.focus({ preventScroll: true })
    element.scrollIntoView({ block: 'nearest' })
    if (target.state === 'done') select(target)
    wb.renderFocus = undefined
    wb.dismissRender(target.id)
  }, [focus, jobs])
  const longer = Math.max(v.width, v.height)
  const changed =
    v.width * scene.height !== v.height * scene.width ||
    Math.abs(v.fps - scene.fps) > 0.0001 ||
    v.start < scene.start ||
    v.end > scene.end
  const blocked =
    busy || wb.writing || !camera || !scene.cameraId || changed || (risks.length > 0 && consent !== riskKey)
  return (
    <>
      <div className="mainview">
        {show ? (
          <>
            <div className="monitor">
              <FramePreview id={show.id} frame={frame} name={show.name} />
            </div>
            <div className="preview-caption">
              <b className={prior ? 'amber' : ''}>
                {prior ? (show.settings.frames ? t('试片已过期 · 旧版结果', 'Outdated test · Earlier result') : t('旧版结果', 'Earlier result')) : t('已完成快照', 'Rendered snapshot')}
              </b>
              {' · ' + describeJob(show)}
            </div>
            <div className="bar gap-2">
              <span className="truncate" title={show.name}>
                {show.name}
              </span>
              <div className="row gap-2">
                {show.settings.frames ? (
                  <Drop
                    items={orderedFrames(show).map(F)}
                    label={F(frame)}
                    choose={(i) => seek(orderedFrames(show)[i])}
                  />
                ) : (
                  F(frame)
                )}
                <B small click={() => preview(undefined)}>
                  {t('返回实时画面', 'Return to live')}
                </B>
              </div>
            </div>
          </>
        ) : (
          <Viewport view="camera" />
        )}
        {!show && success && trialIsStale(success,scene.version,v,list) && !problem && (
          <div className="bar" role="status">
            <span className="amber">{t('试片已过期，请重新渲染', 'Test frames are outdated. Render again.')}</span>
            <B small click={()=>select(success)}>{t('查看旧版','View previous')}</B>
          </div>
        )}
        {problem && (
          <div className="test-failure">
            <div role="alert" className="error">
              {t('试片失败', 'Test render failed')} · v{problem.version} ·{' '}
              {preflight?.reason || failed?.error || t('请查看渲染队列', 'Check the render queue')}
            </div>
            {success && (
              <B small click={() => select(success)} title={describeJob(success)}>
                {t('查看旧版', 'View previous')} · v{success.version}
              </B>
            )}
          </div>
        )}
        <div className="bar">
          <input
            className="editor w-2/5"
            aria-label={t('试片帧号', 'Test frames')}
            value={list}
            onChange={(e) => update({ testList: e.target.value })}
          />
          <TestButton
            ticket={activeTest(jobs, wb.project!.id, scene.version, v, list)}
            busy={busy || wb.writing}
            disabled={blocked}
            submit={() => run(enqueue(true))}
          />
        </div>
      </div>
      <section className="camera render-panel">
        <h3>
          {t('输出设置', 'Output settings')}{' '}
          <span className="mono">
            {v.width} × {v.height} · {((v.end - v.start + 1) / v.fps).toFixed(2)} s
          </span>
        </h3>
        <small className="muted">{v.format==='png' ? t('PNG 序列 · 8 位', '8-bit PNG sequence') :
          t('H.264 · 8 位 · 4:2:0 · 无音轨', 'H.264 · 8-bit · 4:2:0 · No audio') + (v.format==='mov' ? ' · MOV' : ' · MP4')}</small>
        {scene.cameras.length > 0 && (
          <Drop
            label={camera || t('选择摄影机', 'Camera')}
            items={scene.cameras}
            value={scene.cameras.indexOf(camera)}
            choose={(i) => {
              const key = scene.cameras[i]
              if (key !== camera && !busy) run(wb.write('camera', { name: key }))
            }}
          />
        )}
        {legacy && !legacy.cameraId && !doc.presets[presetKey(scene)] && (
          <B
            small
            click={() =>
              update({
                engine: legacy.engine,
                format: legacy.format,
                samples: legacy.samples,
                denoise: legacy.denoise,
                device: legacy.device,
                motionBlur: legacy.motionBlur,
                transparent: legacy.transparent,
                folder: legacy.folder,
              })
            }
          >
            {t('沿用同名旧预设的编码与采样', 'Use legacy encoding and samples for this name')}
          </B>
        )}
        <input
          aria-label={t('文件名', 'Filename')}
          value={v.name}
          onChange={(e) => update({ name: e.target.value })}
        />
        <div className="row gap-2">
          <IB small n="folder" label={t('输出文件夹', 'Output folder')} onClick={() => run(folder())} />
          <small className="select-text break-all">
            {v.folder || t('默认输出目录 · 见项目与存储', 'Default output · See Projects & storage')}
          </small>
        </div>
        <Ratio width={v.width} height={v.height} change={update} />
        <GlassTabs
          aria-label={t('分辨率', 'Resolution')}
          value={longer === 3840 ? '4K' : longer === 1920 ? '1080p' : 'Custom'}
          options={options.map((value) => ({
            value,
            label: value === 'Custom' ? t('自定义', 'Custom') : value,
          }))}
          onValueChange={(label) => {
            if (label === 'Custom') return
            const k = (label === '4K' ? 3840 : 1920) / longer
            update({ width: Math.round((v.width * k) / 2) * 2, height: Math.round((v.height * k) / 2) * 2 })
          }}
          highlightClassName="bg-blue-600"
        />
        <div className="grid grid-cols-2 gap-2">
          {fields.map(([k, name]) => (
            <label key={k} className="row justify-between text-xs">
              {name}
              <input
                type="number"
                className="w-20"
                step="any"
                value={Number(v[k])}
                onChange={(e) => update({ [k]: Number(e.target.value) })}
              />
            </label>
          ))}
        </div>
        <GlassTabs
          aria-label={t('格式', 'Format')}
          options={formats.map((value) => ({ value, label: value.toUpperCase() }))}
          value={v.format}
          onValueChange={(format) => update({ format, transparent: format === 'png' && v.transparent })}
          highlightClassName="bg-blue-600"
        />
        <details>
          <summary>
            {t('高级参数', 'Advanced')} · {v.engine.replace('BLENDER_', '')}
          </summary>
          <div className="stack">
            <Drop
              label={v.engine}
              items={engines}
              choose={(i) => update({ engine: engines[i], samples: 8, denoise: false })}
            />
            {v.engine === 'BLENDER_WORKBENCH' ? (
              <Drop
                label={t('采样', 'Samples') + ' · ' + v.samples}
                items={['1', '5', '8', '11', '16', '32']}
                choose={(i) => update({ samples: [1, 5, 8, 11, 16, 32][i] })}
              />
            ) : (
              <label>
                {t('采样', 'Samples')}{' '}
                <input
                  type="number"
                  value={v.samples}
                  onChange={(e) => update({ samples: Number(e.target.value) })}
                />
              </label>
            )}
            {v.engine === 'CYCLES' && (
              <>
                <Drop
                  label={v.device}
                  items={['CPU', 'GPU · OptiX']}
                  choose={(i) => update({ device: i ? 'GPU' : 'CPU' })}
                />
                <Switch
                  label={t('降噪', 'Denoise')}
                  theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)}
                  checked={v.denoise}
                  onChange={(denoise) => update({ denoise })}
                />
              </>
            )}
            {v.format === 'png' && (
              <Switch
                label={t('透明背景', 'Transparent')}
                theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)}
                checked={v.transparent}
                onChange={(transparent) => update({ transparent })}
              />
            )}
            <Switch
              label={t('运动模糊', 'Motion blur')}
              theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)}
              checked={v.motionBlur}
              onChange={(motionBlur) => update({ motionBlur })}
            />
            <small>{v.format === 'png' ? 'PNG' : 'H.264 · libx264 · CRF 17 · yuv420p'}</small>
          </div>
        </details>
        {!scene.cameraId && (
          <small role="alert" className="error">
            {t('请先选择可唯一识别的摄影机', 'Choose a uniquely identified camera')}
          </small>
        )}
        {changed && (
          <div className="stack">
            <small className="amber">
              {t(
                '画幅、帧率或帧段与实时镜头不同，请先同步。',
                'Aspect, rate or range differs. Sync the live shot first.',
              )}
            </small>
            <B
              small
              click={() =>
                run(
                  wb.write('camera', {
                    width: v.width,
                    height: v.height,
                    fps: v.fps,
                    start: v.start,
                    end: v.end,
                  }),
                )
              }
            >
              {t('同步至当前镜头', 'Apply to active shot')}
            </B>
            <B
              small
              click={() =>
                update({
                  width: scene.width,
                  height: scene.height,
                  fps: scene.fps,
                  start: scene.start,
                  end: scene.end,
                  testList: undefined,
                })
              }
            >
              {t('恢复镜头参数', 'Use shot settings')}
            </B>
          </div>
        )}
        <small>
          {t(
            '试片与输出均采用单镜头、全画幅、8 位 PNG 中间帧。视频无声。',
            'Single camera, full frame, 8-bit PNG intermediates. Videos are silent.',
          )}
        </small>
        {risks.length > 0 && (
          <div className="stack">
            <small role="alert" className="amber">
              {t('以下设置将被忽略或降级', 'These settings will be skipped or reduced')} ·{' '}
              {risks.map(riskLabel).join(' · ')}
            </small>
            <B small click={() => run(wb.show())}>
              {t('在 Blender 中按原生设置输出', 'Use native output in Blender')}
            </B>
            <Switch
              theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)}
              label={t('接受本次输出限制', 'Accept these output limits')}
              checked={consent === riskKey}
              onChange={(yes) => accept(yes ? riskKey : '')}
            />
          </div>
        )}
        <B primary disabled={blocked} click={() => run(enqueue())}>
          {busy ? t('正在保存快照…', 'Saving snapshot…') : t('加入队列', 'Add to queue')}
        </B>
        <Queue jobs={jobs} preview={select} />
      </section>
    </>
  )
}
