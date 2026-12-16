import { memo, useMemo, useRef, useSyncExternalStore, type KeyboardEvent, type PointerEvent } from 'react'
import { GlassButton, GlassButtonGroup, GlassButtonGroupItem } from './components/liquid-glass'

type TimelineProps = {
  frame: number
  playing: boolean
  looping: boolean
  onLoop: () => void
  onPlay: () => void
  onSeek: (frame: number) => void
  compact?: boolean
}

import { wb, t } from './core'
import type { Curve } from './types'
const COLORS = ['#c5ced9', '#ffba7c', '#8cdab2', '#93baff']
const pad = (n: number, len = 2) => String(n).padStart(len, '0')
const clamp = (f: number) => Math.max(wb.scene!.start, Math.min(wb.scene!.end, Math.round(f)))
// The clock can be ahead of the canvas. Only manual, non-failed requests
// participate in the next relative step. Never advance the visual readout here.
function pendingStep() {
  return wb.playing || wb.stall ? undefined : wb.seekFrame
}
function listenForTargets(notify: () => void) {
  window.addEventListener('wb:target', notify)
  return () => window.removeEventListener('wb:target', notify)
}
function getTracks(curve: Curve, first: number, last: number) {
  const { samples, keys } = curve
  const location = keys.position || [],
    rotation = keys.rotation || [],
    lens = keys.lens || []
  let distance = 0
  const set = samples.map(({ position: [x, y, z], rotation: [rx, , rz], lens }, i) => {
    if (i) {
      const [a, b, c] = samples[i - 1].position
      distance += Math.hypot(x - a, y - b, z - c)
    }
    return [lens, distance, (rx * 180) / Math.PI - 90, (rz * 180) / Math.PI]
  })
  return [lens, location, rotation, rotation].map((key, index) => {
    const values = set.map((v) => v[index]),
      min = values.reduce((a, b) => Math.min(a, b), Infinity),
      max = values.reduce((a, b) => Math.max(a, b), -Infinity)
    const ys = values.map((v) => (min === max ? 50 : 76 - (52 * (v - min)) / (max - min)))
    const points = samples
      .map((s, i) => [((s.frame - first) * 100) / Math.max(1, last - first), ys[i]].join(','))
      .join(' ')
    return { points, values, ys, key: key.filter((f) => f >= first && f <= last) }
  })
}
const Tracks = memo(function Tracks({ curve, first, last }: { curve: Curve; first: number; last: number }) {
  const tracks = useMemo(() => getTracks(curve, first, last), [curve, first, last])
  const position = (f: number) => ((f - first) * 100) / Math.max(1, last - first) + '%'
  return (
    <div className="bwt-tracks" aria-hidden="true">
      {tracks.map(({ points, ys, key }, i) => (
        <div key={i} className="bwt-curve" style={{ color: COLORS[i] }}>
          <svg viewBox="0 0 100 100" preserveAspectRatio="none" width="100%" height="100%">
            <polyline
              points={points}
              stroke="currentColor"
              vectorEffect="non-scaling-stroke"
              strokeWidth="1.3"
              opacity=".71"
              fill="none"
            />
          </svg>
          {key.map((f) => (
            <span
              key={f}
              className="bwt-key"
              style={{ left: position(f), top: (ys[Math.round(f - first)] ?? 50) + '%' }}
            />
          ))}
          {!key.length &&
            curve.samples
              .filter((s, j) => j % Math.max(1, Math.floor(curve.samples.length / 5)) === 0 || s.frame === last)
              .map((s) => (
                <span
                  key={s.frame}
                  className="bwt-sample"
                  style={{ left: position(s.frame), top: (ys[s.frame - first] ?? 50) + '%' }}
                />
              ))}
        </div>
      ))}
    </div>
  )
})
function StepPair({
  forward,
  frame,
  onSeek,
  compact,
}: Pick<TimelineProps, 'frame' | 'onSeek' | 'compact'> & { forward: boolean }) {
  const { start: FIRST, end: LAST } = wb.scene!
  // A new target must re-enable the reverse controls at either endpoint,
  // without rendering the entire timeline on each pointer move.
  const atBoundary = useSyncExternalStore(listenForTargets,
    () => (pendingStep() ?? frame) === (forward ? LAST : FIRST))
  const actions: [string, (base: number) => number, string][] = forward
    ? [
        [t('下一帧', 'Next frame'), (base) => base + 1, 'M5 4l11 8-11 8z M18 4h2v16h-2z'],
        [t('结束帧', 'Last frame'), () => LAST, 'M2 5l8 7-8 7z M10 5l8 7-8 7z M20 5h2v14h-2z'],
      ]
    : [
        [t('起始帧', 'First frame'), () => FIRST, 'M22 5l-8 7 8 7z M14 5l-8 7 8 7z M2 5h2v14H2z'],
        [t('上一帧', 'Previous frame'), (base) => base - 1, 'M19 4L8 12l11 8z M4 4h2v16H4z'],
      ]
  return (
    <GlassButtonGroup
      aria-label={forward ? t('向后查看', 'Forward') : t('向前查看', 'Back')}
      material="clear"
      tint={0.13}
      size={compact ? 'sm' : 'md'}
    >
      {actions.map(([label, target, path]) => (
        <GlassButtonGroupItem
          key={label}
          aria-label={label}
          title={label}
          disabled={atBoundary}
          onClick={() => {
            const base = pendingStep() ?? frame
            const next = clamp(target(base))
            if (next !== base) onSeek(next)
          }}
        >
          <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d={path} />
          </svg>
        </GlassButtonGroupItem>
      ))}
    </GlassButtonGroup>
  )
}

export default function Timeline({
  frame,
  playing,
  looping,
  onLoop,
  onPlay,
  onSeek,
  compact = false,
}: TimelineProps) {
  const { start: FIRST, end: LAST, camera, fps: FPS } = wb.scene!
  const CHANNELS = [
    t('焦距', 'Lens'),
    t('移动距离', 'Travel'),
    t('俯仰 · X−90°', 'Pitch · X−90°'),
    t('水平摇镜 · Z', 'Yaw · Z'),
  ]
  const position = (f: number) => ((f - FIRST) * 100) / Math.max(1, LAST - FIRST)
  const TICKS = Array.from(
    new Set(Array.from({ length: 11 }, (_, i) => Math.round(FIRST + (i * (LAST - FIRST)) / 10))),
  )
  const tracks = useMemo(() => (wb.curve ? getTracks(wb.curve, FIRST, LAST) : []), [wb.curve, FIRST, LAST])
  const cursor = useRef<HTMLDivElement>(null)
  const sec = Math.floor((frame - FIRST) / FPS)
  const clock = [Math.floor(sec / 3600), Math.floor(sec / 60) % 60, sec % 60, Math.round((frame - FIRST) % FPS)]
    .map((v) => pad(v))
    .join(':')
  const x = position(frame) + '%'
  const play = playing ? t('暂停', 'Pause') : t('播放', 'Play')
  function scrub(e: PointerEvent<HTMLDivElement>) {
    const area = cursor.current?.getBoundingClientRect()
    if (area?.width) onSeek(clamp(FIRST + ((e.clientX - area.left) / area.width) * (LAST - FIRST)))
  }
  function keyboard(e: KeyboardEvent<HTMLDivElement>) {
    if (wb.modal || e.altKey || e.metaKey || e.ctrlKey || e.nativeEvent.isComposing) return
    const base = pendingStep() ?? frame
    const target: Record<string, number> = {
      ArrowLeft: base - 1,
      ArrowRight: base + 1,
      ArrowUp: base + 1,
      ArrowDown: base - 1,
      Home: FIRST,
      End: LAST,
      PageUp: base + FPS,
      PageDown: base - FPS,
    }
    if (e.key !== ' ' && !(e.key in target)) return
    e.preventDefault()
    e.stopPropagation()
    if (e.key === ' ') {
      if (!e.repeat) onPlay()
    } else {
      const next = clamp(target[e.key])
      if (next !== base || wb.playing || wb.stall) onSeek(next)
    }
  }

  return (
    <section
      className={'bwt-root' + (compact ? ' bwt-compact' : '')}
      aria-label={compact ? t('镜头播放', 'Playback') : t('动作编辑器', 'Action Editor')}
    >
      <style>{css}</style>
      <div className="bwt-head">
        {compact ? (
          <span className="bwt-code">{clock}</span>
        ) : (
          <div className="bwt-heading">
            <svg
              width="18"
              height="18"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.7"
              strokeLinecap="round"
              aria-hidden="true"
            >
              <path d="M3 3v18h18M6 16c6 0 4-9 11-9" />
              <circle cx="19" cy="7" r="2" />
            </svg>
            <strong>{t('动作编辑器', 'Action Editor')}</strong>
            <span className="bwt-read">
              {wb.curve ? t('只读', 'Read only') : camera ? t('更新中', 'Updating') : t('无相机', 'No camera')}
            </span>
            <span className="bwt-legend">
              <i className="bwt-key" />
              {t('关键帧', 'Keys')}
              <i className="bwt-sample" />
              {t('采样', 'Samples')}
            </span>
          </div>
        )}
        <div className="bwt-tools">
          <StepPair forward={false} {...{ frame, compact, onSeek }} />
          <GlassButton
            aria-label={play}
            title={play + ' (Space)'}
            material="tinted"
            className="bg-blue-600 text-white"
            size="md"
            onClick={onPlay}
          >
            <svg key={play} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d={playing ? 'M5 4h5v16H5zM14 4h5v16h-5z' : 'M6 3v18l15-9z'} />
            </svg>
          </GlassButton>
          <StepPair forward {...{ frame, compact, onSeek }} />
          <GlassButton
            size="sm"
            aria-label={t('循环播放', 'Loop')}
            aria-pressed={looping}
            title={looping ? t('关闭循环', 'Loop off') : t('开启循环', 'Loop on')}
            material={looping ? 'tinted' : 'clear'}
            className={looping ? 'bg-[#315885] text-white' : ''}
            onClick={onLoop}
          >
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <path d="M3 12v-2a4 4 0 0 1 4-4h13m-4-4 4 4-4 4M21 12v2a4 4 0 0 1-4 4H4m4 4-4-4 4-4" />
            </svg>
          </GlassButton>
        </div>
        <div className="bwt-code bwt-readout">
          {!compact && <span>{clock}</span>}
          <b>F{pad(frame, 3)}</b> / {LAST}
        </div>
      </div>
      <div className="bwt-body">
        {!compact && (
          <div className="bwt-names">
            <div>
              <svg
                aria-hidden="true"
                viewBox="0 0 24 24"
                width="15"
                height="15"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.7"
                strokeLinejoin="round"
              >
                <rect x="2" y="5" width="13" height="14" rx="3" />
                <path d="M15 10l7-4v12l-7-4z" />
              </svg>
              <span className="truncate">{camera}</span>
            </div>
            {CHANNELS.map((name, i) => (
              <div key={name}>
                {i === 0 ? (
                  <svg
                    width="14"
                    height="14"
                    viewBox="0 0 16 16"
                    aria-hidden="true"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.7"
                  >
                    <path d="M3 6l5 5 5-5" />
                  </svg>
                ) : (
                  <i style={{ background: COLORS[i] }} />
                )}
                {name}
                {tracks[i] && (
                  <span className="bwt-code">
                    {tracks[i].values[frame - FIRST]?.toFixed(2)}
                    {i === 0 ? ' mm' : i === 1 ? ' m' : '°'}
                  </span>
                )}
                <svg
                  aria-hidden="true"
                  viewBox="0 0 24 24"
                  width="13"
                  height="13"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.8"
                >
                  <rect x="5" y="10" width="14" height="11" rx="2" />
                  <path d="M8 10V7a4 4 0 0 1 8 0v3" />
                </svg>
              </div>
            ))}
          </div>
        )}
        <div
          className="bwt-scrub"
          role="slider"
          tabIndex={0}
          aria-label={t('当前帧', 'Current frame')}
          aria-valuemin={FIRST}
          aria-valuemax={LAST}
          aria-valuenow={frame}
          aria-valuetext={'F' + frame + ' / ' + LAST}
          onKeyDown={keyboard}
          onPointerDown={(e) => {
            if (!e.isPrimary || e.button !== 0) return
            e.currentTarget.focus({ preventScroll: true })
            e.currentTarget.setPointerCapture(e.pointerId)
            scrub(e)
          }}
          onPointerMove={(e) => {
            if (e.currentTarget.hasPointerCapture(e.pointerId)) scrub(e)
          }}
        >
          <div ref={cursor} className="bwt-axis">
            {compact ? (
              <div className="bwt-rail">
                <i style={{ width: x }} />
              </div>
            ) : (
              <>
                {TICKS.map((f) => (
                  <div key={f} className="bwt-tick bwt-code" style={{ left: position(f) + '%' }}>
                    {Math.abs(f - frame) > 6 ? pad(f, 3) : ''}
                  </div>
                ))}
                {wb.curve && <Tracks curve={wb.curve} first={FIRST} last={LAST} />}
                <div className="bwt-playhead" style={{ left: x }}>
                  <span className="bwt-code">{pad(frame, 3)}</span>
                </div>
              </>
            )}
          </div>
        </div>
      </div>
    </section>
  )
}

const css = `
.bwt-root{height:100%;width:100%;display:flex;flex-direction:column;min-width:0;min-height:0;background:#191b1e;color:#e3e8ed;user-select:none;container-type:inline-size;font-size:13px;line-height:1.2;--tl-blue:#99c6ff;--tl-lines:#34383e;--tl-ruler:30px}
.bwt-root.bwt-compact{height:86px}
.bwt-head{display:grid;grid-template-columns:minmax(0,1fr) auto minmax(0,1fr);padding:0 16px;align-items:center;flex:0 0 58px;border-bottom:1px solid var(--tl-lines);position:relative;z-index:2;background:#1c1e22}
.bwt-compact .bwt-head{border-bottom:0;background:transparent;padding:0 11px;flex-basis:54px}
.bwt-heading,.bwt-tools,.bwt-legend,.bwt-names>div{display:flex;align-items:center;gap:9px;white-space:nowrap}
.bwt-heading>svg{color:#b8c2ce}
.bwt-heading strong{font-size:14px;font-weight:600}
.bwt-read{font-size:11px;color:#c1cad3;background:#2c3036;padding:3px 7px;border-radius:5px}
.bwt-legend{display:none;font-size:11.5px;color:#b8c1cd;margin-left:8px;gap:7px}
.bwt-legend .bwt-key{color:#ffc679}
.bwt-legend .bwt-sample{margin-left:7px}
.bwt-tools{gap:9px;justify-self:center}
.bwt-compact .bwt-tools{gap:7px}
.bwt-code{font-family:'DM Mono',Consolas,monospace;font-size:12px;color:#b3bfcb;font-variant-numeric:tabular-nums;white-space:pre}
.bwt-compact .bwt-code{font-size:11.5px}
.bwt-readout{justify-self:end}
.bwt-readout b{color:var(--tl-blue);font-weight:500}
.bwt-readout>span{margin-right:17px}
.bwt-body{display:flex;min-height:0;flex:1;position:relative}
.bwt-names{flex:0 0 clamp(160px,18%,225px);display:grid;grid-template-rows:var(--tl-ruler) repeat(4,1fr);border-right:1px solid var(--tl-lines);z-index:1}
.bwt-names>div{padding:0 12px 0 16px;position:relative;font-size:12px;border-bottom:1px solid #2d3137}
.bwt-names>div:first-child{background:#22252a;color:#bdc6d1}
.bwt-names>div:nth-child(2){background:#292d32;font-weight:600}
.bwt-names>div:nth-child(4){background:#202328}
.bwt-names>div:nth-child(n+3){padding-left:36px}
.bwt-names>div:nth-child(n+3)::before{content:"";position:absolute;left:22px;top:0;width:9px;height:50%;border:solid #49505b;border-width:0 0 1px 1px}
.bwt-names>div:nth-child(n+3):not(:last-child)::after{content:"";position:absolute;left:22px;top:50%;height:calc(50% + 1px);border-left:1px solid #49505b}
.bwt-names>div>svg:last-child{margin-left:auto;color:#909bad}
.bwt-names>div:first-child>svg{margin-left:0}
.bwt-names>div>i{width:6px;height:6px;border-radius:50%}
.bwt-names .bwt-code{display:none;margin-left:auto;font-size:11px}
.bwt-scrub{flex:1;position:relative;min-width:0;cursor:ew-resize;touch-action:none;outline:none}
.bwt-scrub:focus-visible{outline:1px solid var(--tl-blue);outline-offset:-2px}
.bwt-axis{position:absolute;inset:0 23px;pointer-events:none;isolation:isolate}
.bwt-tick{position:absolute;top:0;height:var(--tl-ruler);font-size:11px;line-height:24px;transform:translateX(-50%);text-align:center}
.bwt-tick::after{content:"";position:absolute;bottom:0;left:50%;height:6px;border-left:1px solid #59616b}
.bwt-tracks{position:absolute;inset:var(--tl-ruler) 0 0;display:grid;grid-template-rows:repeat(4,minmax(0,1fr))}
.bwt-tracks::before{content:"";position:absolute;inset:calc(-1 * var(--tl-ruler)) -23px 100%;background:#22252a;z-index:-1;border-bottom:1px solid var(--tl-lines)}
.bwt-tracks>i{position:absolute;top:0;bottom:0;width:1px;background:#393f487d}
.bwt-curve{position:relative}
.bwt-curve::before{content:"";position:absolute;inset:0 -23px;border-bottom:1px solid #2d3137;z-index:-1}
.bwt-curve:nth-of-type(1)::before{background:#292d32}
.bwt-curve:nth-of-type(3)::before{background:#202328}
.bwt-key,.bwt-sample{display:inline-block;width:7px;height:7px;box-sizing:border-box}
.bwt-key{background:currentColor;transform:rotate(45deg)}
.bwt-sample{border:1.5px solid currentColor;border-radius:50%;background:#1e2228}
.bwt-curve>span{position:absolute;margin:-3.5px 0 0 -3.5px}
.bwt-playhead{position:absolute;top:4px;bottom:0;width:1.5px;background:var(--tl-blue);z-index:2;transform:translateX(-50%)}
.bwt-playhead>span{display:grid;place-items:center;background:var(--tl-blue);color:#0e2138;width:36px;height:22px;transform:translateX(calc(-50% + .75px));font-size:12px;font-weight:600;border-radius:5px}
.bwt-rail{position:absolute;top:10px;width:100%;height:4px;border-radius:4px;background:#464d57}
.bwt-rail>i{position:relative;display:block;height:100%;border-radius:4px;background:var(--tl-blue)}
.bwt-rail>i::after{content:"";position:absolute;right:-6px;top:-4px;width:12px;height:12px;border-radius:50%;background:var(--tl-blue);box-shadow:0 0 0 2px #111318}
@container (min-width:1010px){.bwt-legend{display:flex}}
@container (min-width:1110px){.bwt-names .bwt-code{display:block}.bwt-names>div .bwt-code+svg{margin-left:2px}}
`
