import { invoke } from '@tauri-apps/api/core'
import { useEffect, useRef, useState, type PointerEvent, type KeyboardEvent } from 'react'
import { GlassButtonGroup as Group, GlassButtonGroupItem as Item } from '@/components/liquid-glass'
import { t, wb, run, rpc, render } from './core'
import { F, I, clamp, type Glyph } from './ui'
import { capture } from './assets'
import type { View, Vector, Gizmo } from './types'

import { pixels, acceptsFrame, subscribeView, type Source, type Surface } from './playback'
export { pixels, acceptsFrame } from './playback'
export const shades = ['RENDERED', 'SOLID', 'MATERIAL', 'WIREFRAME']
export const keys = ['8', '6', '2', '4']
export const names = () => [
  t('渲染', 'Rendered'),
  t('实体', 'Solid'),
  t('材质预览', 'Material'),
  t('线框', 'Wireframe'),
]
export function shade(i: number) {
  wb.dialog()
  if (i===0 || i===2) wb.note(t('正在准备着色器，首次加载可能需要一些时间。','Preparing shaders. The first load can take a moment.'))
  run(rpc('shade', { view: wb.shadeView, shading: shades[i] }).then(() => wb.refresh()))
}
function Gizmos({ g, w, h }: { g: Gizmo; w: number; h: number }) {
  const [delta, set] = useState<Vector>([])
  const ax = g.center[0] * w,
    ay = g.center[1] * h
  function handle(e: PointerEvent<SVGGElement>, axis: number, dx: number, dy: number) {
    if (!wb.writable || e.button !== 0 || !wb.scene?.selected) return
    const id = wb.scene.selected.id,
      origin = wb.scene.version
    const svg = e.currentTarget,
      px = e.clientX,
      py = e.clientY
    svg.setPointerCapture(e.pointerId)
    e.stopPropagation()
    svg.onpointermove = (p) => {
      const d = ((p.clientX - px) * dx + (p.clientY - py) * dy) / Math.max(1, dx * dx + dy * dy)
      set([dx * d, dy * d, g.size * d, axis])
    }
    svg.onpointerup = (p) => {
      const d = ((p.clientX - px) * dx + (p.clientY - py) * dy) / Math.max(1, dx * dx + dy * dy)
      if (Math.abs(d) > 0.01 && wb.scene?.selected?.id === id)
        run(
          wb.write('move', { id, delta: [0, 1, 2].map((i) => (i === axis ? g.size * d : 0)) }, undefined, origin),
        )
      set([])
    }
    svg.onlostpointercapture = () => {
      svg.onpointermove = null
      svg.onpointerup = null
      set([])
    }
    const cancel = (k: globalThis.KeyboardEvent) => {
      if (k.key === 'Escape' && svg.hasPointerCapture(e.pointerId)) {
        k.preventDefault()
        svg.releasePointerCapture(e.pointerId)
        svg.onpointerup = null
        set([])
      }
    }
    document.addEventListener('keydown', cancel)
    svg.addEventListener('lostpointercapture', () => document.removeEventListener('keydown', cancel), {
      once: true,
    })
  }
  return (
    <svg className="absolute inset-0 pointer-events-none overflow-visible" width={w} height={h}>
      {[g.x, g.y, g.z].map(([u, v], i) => {
        const dx = u * w - ax,
          dy = v * h - ay
        if (Math.hypot(dx, dy) < 3) return null
        return (
          <g
            key={i}
            transform={'translate(' + (ax + (delta[0] || 0)) + ' ' + (ay + (delta[1] || 0)) + ')'}
            onPointerDown={(e) => handle(e, i, dx, dy)}
            style={{ pointerEvents: 'auto', cursor: 'move', color: ['#ff5269', '#9ede43', '#4da9ff'][i] }}
          >
            <line x2={dx} y2={dy} stroke="transparent" strokeWidth="13" />
            <line x2={dx} y2={dy} stroke="currentColor" strokeWidth="3" />
            <circle cx={dx} cy={dy} r="9" fill="currentColor" />
            <text x={dx} y={dy + 4} fill="#15191e" textAnchor="middle" fontSize="11" fontWeight="bold">
              {'XYZ'[i]}
            </text>
          </g>
        )
      })}
      {delta.length > 0 && (
        <text fill="white" stroke="black" strokeWidth="3" paintOrder="stroke" x={ax} y={ay - 20}>
          {'XYZ'[delta[3]]} {delta[2].toFixed(3)} m
        </text>
      )}
    </svg>
  )
}
type Movement = { mode: string; dx: number; dy: number; dz?: number; up?: number; right?: number; phase?: string }
export function Viewport({ view }: { view: View }) {
  const s = wb.scene!,
    cam = view === 'camera',
    dual = wb.viewMode === 'dual'
  const canvas = useRef<HTMLCanvasElement>(null),
    container = useRef<HTMLDivElement>(null)
  const [[w, h], size] = useState([0, 0])
  const [box, setBox] = useState<number[]>()
  const [walk, setWalk] = useState(false)
  const [issue, problem] = useState('')
  const [display, show] = useState<Source & { view: View }>()
  const actual = display && display.view === view && display.instance === s.instance &&
    display.camera === s.camera && display.version === s.version ? display.frame : undefined
  const [fps, rate] = useState(0)
  const viewError = s.viewErrors?.[view] || (cam && !s.camera ? t('尚未创建摄影机', 'Create a camera first') : '')
  const movement = useRef<Movement[]>([]),
    busy = useRef(false)
  useEffect(() => {
    const c = canvas.current!,
      holder = container.current!,
      ctx = c.getContext('2d', { alpha: false })!
    let generation = 0,
      cancelled = false,
      raf = 0,
      timer = 0,
      count = 0,
      first = performance.now(),
      lastPaint = -Infinity,
      lastFrame: number | undefined
    const resize = () => {
      const r = holder.getBoundingClientRect(),
        k = Math.min(r.width / c.width, r.height / c.height)
      size([Math.floor(c.width * k), Math.floor(c.height * k)])
    }
    const observer = new ResizeObserver(resize)
    observer.observe(holder)
    const paint = (image: Surface) => {
      const {gen, width, height, data, source, frame} = image
      if (!source || cancelled) throw Error('Viewport disconnected')
      generation = gen
      if (c.width !== width || c.height !== height) {
        c.width = width
        c.height = height
        resize()
      }
      ctx.putImageData(new ImageData(data, width, height), 0, 0)
      lastPaint = performance.now()
      if (lastFrame !== frame) {
        count++
        lastFrame = frame
        show({ ...source, view, frame })
      }
      problem('')
    }
    const unsubscribe = subscribeView(view, { generation: () => generation, paint })
    async function step() {
      if (cancelled) return
      try {
        const raw = wb.presenting ? undefined : await invoke<ArrayBuffer>('viewport', { view, generation })
        if (cancelled) return
        const frame = raw && pixels(raw)
        if (frame && !wb.presenting && !wb.writing && wb.allows(frame.stamp) &&
            acceptsFrame(frame, wb.scene, view, generation)) paint(frame)
        const now = performance.now()
        if (now - first > 1000) {
          rate(Math.round((count * 10000) / (now - first))/10)
          count = 0
          first = now
        }
        // The IPC request already takes part of a refresh interval. During continuous
        // motion ask for the next frame promptly. Back off when the view is idle.
        if (wb.presenting) timer = window.setTimeout(step, 60)
        else if (!document.hidden && now - lastPaint < 110) timer = window.setTimeout(step, frame ? 0 : 4)
        else if (document.hidden) timer = window.setTimeout(step, 180)
        else raf = requestAnimationFrame(step)
      } catch (e) {
        if (!cancelled) {
          problem(String(e))
          timer = window.setTimeout(step, 500)
        }
      }
    }
    step()
    return () => {
      unsubscribe()
      observer.disconnect()
      cancelled = true
      cancelAnimationFrame(raf)
      clearTimeout(timer)
    }
  }, [view, s.instance, s.version, s.camera])
  function navigate(m: Movement) {
    if (cam || wb.frozen || wb.error) return
    wb.navigatingNow()
    const owner = wb.project
    const queue = movement.current,
      last = queue.at(-1)
    if (last && last.mode === m.mode && !m.phase && !last.phase) {
      last.dx += m.dx
      last.dy += m.dy
      for (const n of ['dz', 'right', 'up'] as const) last[n] = (m[n] || 0) + (last[n] || 0)
    } else queue.push(m)
    if (busy.current) return
    busy.current = true
    run(
      (async () => {
        try {
          while (owner === wb.project && queue.length) await rpc('navigate', { view, ...queue.shift() })
        } finally {
          queue.length = 0
          busy.current = false
          if (owner === wb.project && wb.move && !wb.navigating) run(wb.refresh())
        }
      })(),
    )
  }
  function walking(phase: string) {
    setWalk(phase === 'start')
    navigate({ mode: 'walk', phase, dx: 0, dy: 0 })
    if (phase === 'start') canvas.current?.focus()
  }
  useEffect(() => {
    if (walk)
      return () => {
        if (wb.doc.page !== 'scene') navigate({ mode: 'walk', phase: 'confirm', dx: 0, dy: 0 })
      }
  }, [walk])
  function shadeMenu() {
    wb.shadeView = view
    wb.dialog('shade')
  }
  function down(e: PointerEvent<HTMLCanvasElement>) {
    const c = e.currentTarget,
      r = c.getBoundingClientRect()
    if (wb.frozen || wb.error || actual !== s.frame) return
    wb.activeView = view
    c.focus()
    if (walk) {
      walking(e.button === 2 ? 'cancel' : 'confirm')
      return
    }
    const x = (e.clientX - r.x) / r.width,
      y = (e.clientY - r.y) / r.height
    const mark = wb.mark && e.button === 0
    if (!mark && e.button === 0) {
      run(rpc('select', { view, x, y }).then(() => wb.refresh()))
      return
    }
    if (!mark && (cam || e.button !== 1)) return
    e.preventDefault()
    const phase = e.shiftKey ? 'pan' : 'orbit'
    c.setPointerCapture(e.pointerId)
    let px = e.clientX,
      py = e.clientY
    const region = (p: globalThis.PointerEvent) => [
      x,
      y,
      clamp((p.clientX - r.x) / r.width, 0, 1),
      clamp((p.clientY - r.y) / r.height, 0, 1),
    ]
    c.onpointermove = (p) => {
      if (mark) setBox(region(p))
      else navigate({ mode: phase, dx: p.clientX - px, dy: p.clientY - py })
      px = p.clientX
      py = p.clientY
    }
    c.onpointerup = (p) => {
      if (mark && wb.mark) run(capture(view, region(p)))
    }
    c.onlostpointercapture = () => {
      c.onpointermove = null
      c.onpointerup = null
      setBox(undefined)
    }
  }
  function key(e: KeyboardEvent<HTMLCanvasElement>) {
    if (e.nativeEvent.isComposing || e.defaultPrevented || wb.modal) return
    const k = e.key.toLowerCase()
    if (walk) {
      if (k === 'escape' || k === 'enter') {
        walking(k === 'escape' ? 'cancel' : 'confirm')
        return
      }
      const d = e.shiftKey ? 0.35 : 0.08
      if ('wasdqe'.includes(k))
        navigate({
          mode: 'walk',
          dx: 0,
          dy: 0,
          dz: k === 'w' ? d : k === 's' ? -d : 0,
          up: k === 'e' ? d : k === 'q' ? -d : 0,
          right: k === 'd' ? d : k === 'a' ? -d : 0,
        })
      return
    }
    if (e.repeat) return
    if (k === 'escape') {
      wb.mark = false
      setBox(undefined)
      wb.pause()
      render()
    } else if (k === 'z') {
      if (e.ctrlKey) {
        e.preventDefault()
        wb.undo()
      } else shadeMenu()
    } else if (k === 'delete' && !cam && wb.writable) wb.remove()
    else if (!cam && e.shiftKey && e.code === 'Backquote') walking('start')
  }
  const tool = (n: Glyph, label: string, click: () => void, active?: boolean, disabled = false) => (
    <Item
      aria-label={label}
      title={label}
      onClick={click}
      aria-pressed={active}
      disabled={disabled}
      className={active ? '!text-blue-300' : ''}
    >
      <I n={n} />
    </Item>
  )
  return (
    <div className={cam ? 'monitor' : 'orbit'} ref={container} onContextMenu={(e) => e.preventDefault()}>
      <div className="relative shrink-0" style={{ width: w, height: h }}>
        <canvas
          ref={canvas}
          className="lens w-full h-full"
          style={{ cursor: wb.mark ? 'crosshair' : walk ? 'move' : 'default', visibility: actual == null ? 'hidden' : 'visible' }}
          tabIndex={0}
          aria-label={cam ? t('取景', 'Monitor') : t('观察', 'Scene')}
          onKeyDown={key}
          onPointerDown={down}
          onPointerMove={(e) => {
            if (walk) navigate({ mode: 'walk', dx: e.movementX, dy: e.movementY })
          }}
          onBlur={() => {
            if (walk) walking('cancel')
          }}
          onWheel={(e) => navigate({ mode: 'zoom', dx: 0, dy: e.deltaY })}
        />
        {wb.doc.guides && (
          <div className="thirds">
            <div />
          </div>
        )}
        {!cam && s.gizmo && wb.move && !wb.mark && wb.writable && <Gizmos g={s.gizmo} w={w} h={h} />}
        {wb.mark && box && (
          <div
            className="roi"
            style={{
              left: Math.min(box[0], box[2]) * w,
              top: Math.min(box[1], box[3]) * h,
              width: Math.abs(box[0] - box[2]) * w,
              height: Math.abs(box[1] - box[3]) * h,
            }}
          />
        )}
      </div>
      <div className="osd upper">
        <I n={cam ? 'lock' : 'orbit'} />
        {cam
          ? s.camera || t('无摄影机', 'No camera')
          : walk
            ? 'WASD · Q/E · Enter / Esc'
            : dual
              ? t('白模', 'Clay')
              : t('自由观察', 'Free view')}
        {actual != null && <span className="mono">{F(actual)}</span>}
      </div>
      <div className="osd topR mono">
        {wb.playing ? t('项目 ', 'Project ')+s.fps+' fps'+(wb.prefs.showFps !== false ? ' · '+t('预览 ', 'Preview ')+fps.toFixed(1)+' fps' : '') : cam ? s.lens?.toFixed(1) + ' mm' : s.shading}
      </div>
      {!cam && !dual && (
        <div className="edittools">
          <Group orientation="vertical" material="clear" tint={0.14} aria-label={t('场景工具', 'Scene tools')}>
            {tool(
              'pick',
              t('选择', 'Select'),
              () => {
                wb.move = false
                render()
              },
              !wb.move,
            )}
            {tool(
              'move',
              t('三轴移动', 'Move gizmo'),
              () => {
                wb.move = true
                render()
              },
              wb.move,
              !wb.writable,
            )}
            {tool('orbit', t('步行', 'Walk'), () => walking('start'), walk)}
            {tool('del', t('删除', 'Delete'), () => wb.remove(), undefined, !wb.writable || !s.selected)}
            {tool('undo', t('撤销', 'Undo'), () => wb.undo(), undefined, !wb.writable)}
          </Group>
        </div>
      )}
      <div className="float-tools">
        <Group size="sm" material="clear" tint={0.12} aria-label={t('视图工具', 'View tools')}>
          {!cam &&
            tool(
              'cam',
              t('回到参考机位', 'Return to reference camera'),
              () => run(rpc('navigate', { view: 'scene', mode: 'reference' }).then(() => wb.refresh())),
              undefined,
              !s.camera,
            )}
          {tool('shade', t('着色', 'Shading'), shadeMenu)}
          {tool(
            'grid',
            t('构图参考线', 'Composition guides'),
            () => wb.update({ guides: !wb.doc.guides }),
            wb.doc.guides,
          )}
          {tool(
            'select',
            t('框选', 'Mark region'),
            () => {
              wb.pause()
              wb.activeView = view
              wb.mark = !wb.mark
              canvas.current?.focus()
              render()
            },
            wb.mark,
          )}
          {dual && tool('frame', t('引用该视图', 'Attach this view'), () => run(capture(view)))}
        </Group>
      </div>
      {wb.stall && (
        <button title={wb.stall} className="osd upper !pointer-events-auto !top-12"
          onClick={() => wb.seek(wb.seekFrame ?? s.frame)}>
          {t('定位中断 · 重试', 'Interrupted · Retry')}
        </button>
      )}
      {!wb.stall && (viewError || issue || wb.error || actual == null || (!wb.playing && actual !== s.frame)) && (
        <div className="view-error">{viewError || issue || wb.error || t('同步画面…', 'Syncing…')}</div>
      )}
    </div>
  )
}
