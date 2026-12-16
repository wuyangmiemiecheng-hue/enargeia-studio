import { accentColor, resolvedTheme } from './theme'
import { useEffect, useRef, useState } from 'react'
import { GlassTabs } from '@/components/liquid-glass'
import { RangeSlider } from '@/components/liquid-glass/controls/RangeSlider'
import { Switch } from '@/components/liquid-glass/controls/Switch'
import { t, wb, run, rpc, id, render } from './core'
import { B, IB, Drop, F } from './ui'
import { Thumb, capture, preview, attach, sameShot } from './assets'
import type { Scene, Arguments } from './types'
export const ratios: [string, number, number][] = [
  ['16:9', 16, 9],
  ['9:16', 9, 16],
  ['1:1', 1, 1],
]
export function dimensions(width: number, height: number, label: string) {
  const [_, x, y] = ratios.find(([name]) => name === label)!
  const longest = Math.max(width, height)
  const n = (v: number) => 2 * Math.round((longest * v) / Math.max(x, y) / 2)
  return { width: n(x), height: n(y) }
}
export function Ratio({
  width,
  height,
  change,
}: {
  width: number
  height: number
  change: (v: { width: number; height: number }) => void
}) {
  const value = ratios.find(([, x, y]) => width * y === height * x)?.[0]
  return (
    <GlassTabs
      aria-label={t('画幅', 'Aspect ratio')}
      value={value || 'custom'}
      options={ratios.map(([label]) => ({ label, value: label }))}
      onValueChange={(v) => change(dimensions(width, height, v))}
      highlightClassName="bg-blue-600"
    />
  )
}
function edit(args: Arguments) {
  run(wb.write('camera', args))
}
export function lensLock(s: Pick<Scene, 'constraints' | 'lensLock'>) {
  const has = (key: string) => s.lensLock == null ? s.constraints.includes(key) : s.lensLock === key
  if (has('DRIVER')) return t('焦距由驱动器控制，请在 Blender 中检查驱动器', 'Inspect the lens driver in Blender')
  if (has('LENS_KEYS')) return t('焦距已有关键帧，请编辑关键帧', 'The lens is animated. Edit its keyframes.')
  if (has('NLA')) return t('请先核对非线性动画轨道', 'Review NLA tracks first')
  if (has('SHARED')) return t('摄影机数据被共用，请先独立复制', 'Shared camera data. Duplicate this shot first.')
  if (has('PROJECTION')) return t('仅透视摄影机可调焦距', 'Use a perspective camera to adjust the lens')
  if (has('AMBIGUOUS')) return t('请检查摄影机标识冲突', 'Check for duplicate camera IDs')
  if (has('LINKED')) return t('摄影机数据只读', 'Read-only camera data')
  return ''
}

type FocusReply = Pick<Scene, 'version' | 'cameraId' | 'lens' | 'fov'>

// A single consumer samples the latest value after each completed preview.
// Releasing the pointer sends the final requested value, even over a slow IPC.
export class FocusGesture {
  private latest: number
  private ending?: 'commit' | 'cancel'
  private wake?: () => void
  private readonly binding: Arguments
  constructor(private s: Scene, project: string) {
    this.latest = s.lens
    this.binding = { instance: s.instance, project, cameraId: s.cameraId, version: s.version, gesture: id() }
  }
  move(value: number) {
    if (!this.ending) {
      this.latest = value
      this.wake?.()
    }
  }
  end(commit: boolean) {
    this.ending ??= commit ? 'commit' : 'cancel'
    this.wake?.()
  }
  async process() {
    const s = this.s
    const valid = () =>
      wb.project?.id === this.binding.project && wb.scene?.instance === s.instance &&
      wb.scene.version === s.version && wb.scene.cameraId === s.cameraId &&
      !wb.visible && !wb.pending && !wb.writing && !wb.streaming && !wb.error &&
      wb.prefs.permission !== 'read'
    const stale = t('摄影机状态已变化，请重新核对', 'Camera changed. Check the current shot.')
    wb.lensBusy = true
    try {
      await wb.align()
      if (!valid()) throw Error(stale)
      const initial = await rpc<FocusReply>('lens_begin', this.binding)
      if (initial.lens !== s.lens || initial.cameraId !== s.cameraId) throw Error(stale)
      let sent = s.lens
      while (!this.ending && valid()) {
        if (this.latest === sent) {
          await new Promise<void>((wake) => { this.wake = wake })
          this.wake = undefined
          continue
        }
        sent = this.latest
        const result = await rpc<FocusReply>('lens_preview', { ...this.binding, lens: sent })
        if (result.cameraId !== s.cameraId || result.version !== s.version) throw Error(stale)
        if (valid()) {
          wb.scene = { ...wb.scene!, lens: result.lens, fov: result.fov }
          render()
        }
      }
      if (this.ending !== 'commit' || !valid() || this.latest === s.lens) {
        await rpc('lens_cancel', this.binding)
      } else {
        const result = await rpc<FocusReply>('lens_commit', { ...this.binding, lens: this.latest, opId: id() })
        if (result.cameraId !== s.cameraId || Math.abs(result.lens - this.latest) > .0005)
          throw Error(t('焦距读回不一致，请检查镜头', 'Lens read-back mismatch. Check the camera.'))
      }
    } catch (error) {
      // The gesture ID prevents a late abort from cancelling another edit.
      await rpc('lens_cancel', this.binding).catch(() => {})
      throw error
    } finally {
      wb.lensBusy = false
      wb.curve = undefined
      await wb.refresh()
      render()
    }
  }
}

const focusKeys = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown'])
function Lens({ s }: { s: Scene }) {
  const [lens, set] = useState(s.lens)
  const [reset, remount] = useState(0)
  const gesture = useRef<FocusGesture | undefined>(undefined)
  const pointer = useRef<number | undefined>(undefined)
  const max = useRef(Math.max(200, Math.ceil(s.lens)))
  useEffect(() => {
    if (!gesture.current) {
      set(s.lens)
      max.current = Math.max(200, Math.ceil(s.lens))
    }
  }, [s.lens])
  function end(commit: boolean) {
    if (!gesture.current) return
    pointer.current = undefined
    gesture.current.end(commit)
    if (!commit) remount((n) => n + 1)
  }
  useEffect(() => {
    const cancel = () => end(false)
    const escape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || !gesture.current || event.isComposing) return
      event.preventDefault()
      event.stopPropagation()
      cancel()
    }
    window.addEventListener('keydown', escape, true)
    window.addEventListener('blur', cancel)
    return () => {
      window.removeEventListener('keydown', escape, true)
      window.removeEventListener('blur', cancel)
      gesture.current?.end(false)
    }
  }, [])
  function begin(pointerId?: number) {
    if (gesture.current || !wb.project || !wb.writable || wb.frozen || !s.cameraId) return
    const current = new FocusGesture(s, wb.project.id)
    pointer.current = pointerId
    gesture.current = current
    run(current.process().finally(() => {
      gesture.current = undefined
      pointer.current = undefined
      set(wb.scene?.lens ?? s.lens)
    }))
  }
  const locked = lensLock(s) || (wb.prefs.permission === 'read' ? t('只读', 'Read-only') : '')
  if (locked)
    return (
      <div className="sub" title={locked}>
        {s.lens.toFixed(1)} mm · {locked}
      </div>
    )
  return (
    <div
      data-lens-control
      inert={!gesture.current && (!wb.writable || wb.frozen || !s.cameraId)}
      onPointerDownCapture={(e) => {
        if (e.button !== 0 || !e.currentTarget.querySelector('canvas')?.parentElement?.contains(e.target as Node)) return
        begin(e.pointerId)
      }}
      onPointerUp={(e) => { if (pointer.current === e.pointerId) end(true) }}
      onPointerCancel={() => end(false)}
      onLostPointerCapture={(e) => { if (pointer.current === e.pointerId) end(false) }}
      onKeyDownCapture={(e) => {
        if (!focusKeys.has(e.key) || e.nativeEvent.isComposing) return
        begin()
      }}
      onKeyDown={(e) => { if (focusKeys.has(e.key)) e.stopPropagation() }}
      onKeyUp={(e) => { if (focusKeys.has(e.key) && pointer.current == null) end(true) }}
      onBlur={() => { if (pointer.current == null) end(false) }}
    >
      <RangeSlider
        key={reset}
        label={t('焦距 · mm', 'Lens · mm')}
        theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)}
        size="sm"
        value={lens}
        min={1}
        max={max.current}
        step={1}
        restFrost={0.25}
        onChange={(n) => {
          if (!gesture.current) return
          gesture.current.move(n)
          set(n)
        }}
      />
    </div>
  )
}
export function lensForAngle(lens: number, angle: number, next: number) {
  if (!Number.isFinite(next) || next <= 0 || next >= 180 || lens <= 0 || angle <= 0 || angle >= 180)
    throw Error(t('视角需在 0° 和 180° 之间', 'Angle must be between 0° and 180°'))
  return (lens * Math.tan((angle * Math.PI) / 360)) / Math.tan((next * Math.PI) / 360)
}
function Angle({ s }: { s: Scene }) {
  const [value, set] = useState('')
  const disabled = !wb.writable || !!lensLock(s)
  if (s.projection !== 'PERSP') return null
  function apply() {
    try {
      const lens = lensForAngle(s.lens, s.fov, Number(value))
      if (lens < 1 || lens > 5000) throw Error(t('等效焦距超出可用范围', 'Equivalent focal length out of range'))
      edit({ lens })
      set('')
    } catch (e) {
      wb.note(e)
    }
  }
  return (
    <div className="row justify-between gap-2">
      <label className="text-xs">
        {t('视角 °', 'FOV °')}{' '}
        <input
          className="w-20"
          type="number"
          step="any"
          min={0}
          max={180}
          disabled={disabled}
          title={lensLock(s) || undefined}
          value={value}
          placeholder={s.fov?.toFixed(2)}
          onChange={(e) => set(e.target.value)}
        />
      </label>
      <B small disabled={!value || disabled} click={apply}>
        {t('调整', 'Apply')}
      </B>
    </div>
  )
}
export function Advanced({ s }: { s: Scene }) {
  const [patch, set] = useState<Arguments>({})
  const fields: [keyof Scene, string][] = [
    ['lens', t('焦距 mm', 'Lens mm')],
    ['sensor', t('传感器 mm', 'Sensor mm')],
    ['shiftX', 'Shift X'],
    ['shiftY', 'Shift Y'],
    ['clipStart', t('近裁剪 m', 'Near m')],
    ['clipEnd', t('远裁剪 m', 'Far m')],
    ['aperture', 'ƒ'],
    ['focusDistance', t('对焦距离 m', 'Focus m')],
    ['width', t('宽 px', 'Width px')],
    ['height', t('高 px', 'Height px')],
    ['start', t('起始帧', 'Start')],
    ['end', t('结束帧', 'End')],
    ['fps', 'FPS'],
  ]
  const projection = String(patch.projection ?? s.projection)
  const options = ['PERSP', 'ORTHO', 'PANO']
  return (
    <details>
      <summary>{t('详细参数', 'Advanced')}</summary>
      <div className="stack">
        <div className="tip mono">
          {t('世界坐标', 'World')} m<br />
          {s.position.map((n) => n.toFixed(3)).join(' · ')}
          <br />
          XYZ° {s.rotation.map((n) => ((n * 180) / Math.PI).toFixed(2)).join(' · ')}
          <br />
          {s.constraints.join(', ')}
        </div>
        <Drop label={projection} items={options} choose={(i) => set({ ...patch, projection: options[i] })} />
        <Switch
          theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)}
          label={t('景深', 'Depth of field')}
          checked={Boolean(patch.dof ?? s.dof)}
          onChange={(dof) => set({ ...patch, dof })}
        />
        {fields.map(([k, name]) => (
          <label className="row justify-between" key={k}>
            {name}
            <input
              type="number"
              step="any"
              className="w-24"
              aria-label={name}
              disabled={!wb.writable || (k === 'lens' && !!lensLock(s))}
              title={k === 'lens' ? lensLock(s) || undefined : undefined}
              value={Number(patch[k] ?? s[k])}
              onChange={(e) => set({ ...patch, [k]: Number(e.target.value) })}
            />
          </label>
        ))}
        <B
          primary
          disabled={!Object.keys(patch).length || !wb.writable}
          click={() => {
            edit(patch)
            set({})
          }}
        >
          {t('应用参数', 'Apply settings')}
        </B>
      </div>
    </details>
  )
}
export function Camera() {
  const s = wb.scene!,
    [name, set] = useState('')
  const poses = wb.doc.poses.filter((a) => sameShot(a, s))
  const legacy = wb.doc.poses.filter((a) => !a.cameraId)
  function manage(k: string) {
    edit({ [k]: name.trim() })
    set('')
  }
  return (
    <section className="camera">
      <h3>
        {t('镜头参数', 'Camera')} {s.camera && <span className="mono sub">{s.fov?.toFixed(1)}°</span>}
      </h3>
      {!!s.cameras.length && (
        <Drop
          label={s.camera || t('选择摄影机', 'Select camera')}
          items={s.cameras}
          value={s.cameras.indexOf(s.camera)}
          choose={(i) => edit({ name: s.cameras[i] })}
        />
      )}
      <details open={!s.camera}>
        <summary>{t('管理摄影机', 'Manage cameras')}</summary>
        <div className="stack">
          <input
            value={name}
            placeholder={t('摄影机名称', 'Camera name')}
            onChange={(e) => set(e.target.value)}
          />
          <B small disabled={!name.trim()} click={() => manage('create')}>
            {t('用观察视角新建', 'Create from free view')}
          </B>
          {s.camera && (
            <div className="row gap-2">
              <B small disabled={!name.trim()} click={() => manage('duplicate')}>
                {t('独立复制', 'Duplicate')}
              </B>
              <B small disabled={!name.trim()} click={() => manage('rename')}>
                {t('重命名', 'Rename')}
              </B>
            </div>
          )}
        </div>
      </details>
      {s.camera && (
        <>
          <Lens key={JSON.stringify(["lens", s.instance, s.cameraId, s.version])} s={s} />
          <Angle key={JSON.stringify(["angle", s.instance, s.camera, s.version])} s={s} />
          <Ratio width={s.width} height={s.height} change={edit} />
          <div className="mono sub">
            {s.width} × {s.height}　{s.fps} FPS　{((s.end - s.start + 1) / s.fps).toFixed(2)} s
          </div>
          <Advanced key={JSON.stringify(["details", s.instance, s.camera, s.version, lensLock(s)])} s={s} />
          <div className="row gap-2">
            <B small click={() => run(capture('camera', undefined, 'start'))}>
              {t('设为起点', 'Set start')}
            </B>
            <B small click={() => run(capture('camera', undefined, 'end'))}>
              {t('设为终点', 'Set end')}
            </B>
          </div>
          <h3>
            {t('机位记录', 'Saved poses')}
            <span className="mono sub">{poses.length}</span>
          </h3>
          <div className="poslist">
            {poses.map((p, i) => (
              <div key={p.path} className="pos">
                <div
                  role="link"
                  tabIndex={0}
                  className="row min-w-0 gap-2"
                  onClick={() => preview(p)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') preview(p)
                  }}
                >
                  <Thumb file={p} />
                  <span className="mono">
                    {F(p.frame!)}
                    <br />
                    {p.role}
                  </span>
                </div>
                <IB small n="plus" label={t('附加机位', 'Attach pose')} onClick={() => {
                  if (p.instance === s.instance && p.version === s.version && p.camera === s.camera) attach({ ...p })
                  else attach({ name: p.name, role: p.role, image: p.image, path: p.path, hash: p.hash, pose: p.pose })
                }} />
                <IB
                  small
                  n="cross"
                  label={t('移除机位', 'Remove pose')}
                  onClick={() => wb.update({ poses: wb.doc.poses.filter((a) => a !== p) })}
                />
              </div>
            ))}
          </div>
          {!!legacy.length && (
            <details>
              <summary>{t('未绑定的旧机位', 'Unassigned legacy poses')} · {legacy.length}</summary>
              {legacy.map((p, i) => (
                <div className="row gap-2" key={i}>
                  <B small click={() => preview(p)}>{p.camera || p.name} · {p.role}</B>
                  <B small disabled={!s.cameraId || (p.role !== 'via' && poses.some((a) => a.role === p.role))}
                    click={() => wb.update({ poses: wb.doc.poses.map((a) => a === p ? { ...a, cameraId: s.cameraId } : a) })}>
                    {t('绑定到当前镜头', 'Assign to this shot')}
                  </B>
                </div>
              ))}
            </details>
          )}
          <B primary click={() => run(capture('camera', undefined, 'via'))}>
            {t('保存中间机位', 'Save intermediate pose')}
          </B>
        </>
      )}
    </section>
  )
}
