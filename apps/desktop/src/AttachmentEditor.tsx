import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { GlassTabs } from '@/components/liquid-glass'
import { wb, t, run, rpc } from './core'
import { B, IB, F, clamp } from './ui'
import { identity, attachImage } from './references'
import { imageSource, label, marked, goTo, attach, Thumb } from './assets'
import type { Attachment } from './types'
type Mark = { kind: string; x: number; y: number; u: number; v: number; text: string }
function draw(c: CanvasRenderingContext2D, img: HTMLImageElement, list: Mark[]) {
  const w = img.width,
    h = img.height
  c.clearRect(0, 0, w, h)
  c.drawImage(img, 0, 0)
  c.strokeStyle = c.fillStyle = '#ff9942'
  c.lineWidth = Math.max(2, w / 400)
  c.lineCap = 'round'
  c.shadowBlur = 3
  c.shadowColor = '#101215'
  c.font = 'bold ' + Math.max(18, w / 36) + 'px system-ui'
  for (const mark of list) {
    const x = mark.x * w,
      y = mark.y * h,
      u = mark.u * w,
      v = mark.v * h,
      dx = u - x,
      dy = v - y
    if (mark.kind === 'text') {
      c.fillText(mark.text, x, y)
      continue
    }
    c.beginPath()
    if (mark.kind === 'rect') c.rect(x, y, dx, dy)
    if (mark.kind === 'circle')
      c.ellipse(x + dx / 2, y + dy / 2, Math.abs(dx / 2), Math.abs(dy / 2), 0, 0, Math.PI * 2)
    if (mark.kind === 'arrow') {
      const a = Math.atan2(dy, dx),
        r = Math.max(10, c.lineWidth * 5)
      c.moveTo(x, y)
      c.lineTo(u, v)
      for (const rad of [a + 0.44, a - 0.44]) {
        c.moveTo(u, v)
        c.lineTo(u - r * Math.cos(rad), v - r * Math.sin(rad))
      }
    }
    c.stroke()
  }
}
export function Annotate({ a, done }: { a: Attachment; done: () => void }) {
  const [image, set] = useState<HTMLImageElement>()
  const [kind, choose] = useState('rect'),
    [text, write] = useState('')
  const [list, change] = useState<Mark[]>([]),
    [draft, preview] = useState<Mark>()
  const [busy, pending] = useState(false)
  const c = useRef<HTMLCanvasElement>(null)
  useEffect(() => {
    let stale = false
    run(
      imageSource(a).then(async (src) => {
        const img = new Image()
        img.src = src
        await img.decode()
        if (!stale) set(img)
      }),
    )
    return () => {
      stale = true
    }
  }, [a.path, a.reference?.refId])
  useEffect(() => {
    if (!image || !c.current) return
    draw(c.current.getContext('2d')!, image, draft ? [...list, draft] : list)
  }, [image, list, draft])
  function start(e: PointerEvent<HTMLCanvasElement>) {
    if (e.button !== 0 || !e.isPrimary || !image || busy) return
    const canvas = e.currentTarget,
      r = canvas.getBoundingClientRect()
    const x = (e.clientX - r.x) / r.width,
      y = (e.clientY - r.y) / r.height
    function point(ev: globalThis.PointerEvent): Mark {
      return {
        kind,
        text,
        x,
        y,
        u: clamp((ev.clientX - r.x) / r.width, 0, 1),
        v: clamp((ev.clientY - r.y) / r.height, 0, 1),
      }
    }
    if (kind === 'text' && !text.trim()) {
      wb.note(t('请输入标注文字', 'Enter a label'))
      return
    }
    canvas.setPointerCapture(e.pointerId)
    canvas.onpointermove = (ev) => preview(point(ev))
    canvas.onpointerup = (ev) => {
      change([...list, point(ev)])
      preview(undefined)
    }
    canvas.onlostpointercapture = () => {
      canvas.onpointermove = null
      canvas.onpointerup = null
      preview(undefined)
    }
  }
  async function commit() {
    if (!c.current || !list.length) return
    pending(true)
    const project = wb.project,
      chat = wb.chat
    try {
      if (a.reference) {
        await attachImage('annotation.png', c.current.toDataURL('image/png'))
        if (wb.modal === 'ref' && wb.attachment === a) wb.dialog()
        return
      }
      const update = await marked(a, c.current)
      if (wb.project !== project) return
      const index = chat.assets.indexOf(a)
      if (index >= 0) {
        chat.assets[index] = update
        wb.update()
      } else attach(update, chat)
      if (wb.modal === 'ref' && wb.attachment === a) wb.dialog()
    } finally {
      pending(false)
    }
  }
  const names = [t('框选', 'Box'), t('圈注', 'Circle'), t('箭头', 'Arrow'), t('文字', 'Text')]
  return (
    <>
      <div className="row gap-2">
        <GlassTabs
          aria-label={t('标注', 'Annotate')}
          value={kind}
          options={['rect', 'circle', 'arrow', 'text'].map((value, i) => ({ label: names[i], value }))}
          onValueChange={choose}
          highlightClassName="bg-blue-600"
        />
        {kind === 'text' && (
          <input
            className="min-w-0"
            value={text}
            onChange={(e) => write(e.target.value)}
            placeholder={t('标注文字', 'Label')}
          />
        )}
        <IB
          small
          n="undo"
          label={t('撤销标注', 'Undo annotation')}
          disabled={!list.length || busy}
          onClick={() => change(list.slice(0, -1))}
        />
      </div>
      {image && (
        <canvas
          ref={c}
          className="max-h-[42vh] max-w-full self-center touch-none cursor-crosshair"
          width={image.width}
          height={image.height}
          onPointerDown={start}
        />
      )}
      <div className="row gap-2">
        <B click={done}>{t('取消', 'Cancel')}</B>
        <B primary disabled={busy || !list.length} click={() => run(commit())}>
          {t('保存到草稿', 'Save to draft')}
        </B>
      </div>
    </>
  )
}
export function AttachmentEditor({ a, source }: { a: Attachment; source?: string }) {
  const [edit, mode] = useState(false)
  const attached = wb.chat.assets.includes(a)
  const [against, compare] = useState<Attachment>()
  const available = [...wb.chat.assets, ...wb.chat.history.flatMap((m) => m.task.assets)].filter(
    (b) => b.image && identity(b) !== identity(a),
  )
  const unique = [...new Map(available.map((b) => [identity(b), b])).values()]
  return (
    <>
      {!a.reference && <b>{label(a)}</b>}
      {edit ? (
        <Annotate a={a} done={() => mode(false)} />
      ) : (
        <>
          {a.image ? (
            <div className="row justify-center gap-2">
              {[a, against].map((file, i) =>
                file ? (
                  i === 0 && source
                    ? <img key={i} alt={file.name} src={source} className="max-h-[44vh] min-w-0 object-contain rounded-xl" />
                    : <Thumb key={i} file={file} className="max-h-[44vh] min-w-0 object-contain rounded-xl" />
                ) : null,
              )}
            </div>
          ) : (
            <pre className="tip">
              {a.text ||
                t('该文件仅存于本地，无法发给模型。', 'Local file only. This type cannot be sent to the model.')}
            </pre>
          )}
          <small className="select-text">
            {[a.view, a.camera, a.version != null ? 'v' + a.version : '', a.selected?.id, a.hash]
              .filter(Boolean)
              .join(' · ')}
          </small>
          <div className="row flex-wrap gap-2">
            {a.image && <B click={() => mode(true)}>{t('标注', 'Annotate')}</B>}
            {a.image && !!unique.length && (
              <B click={() => compare(against ? undefined : unique[0])}>
                {against ? t('单图', 'Single') : t('并排对照', 'Compare')}
              </B>
            )}
            {against && unique.length > 1 && (
              <B click={() => compare(unique[(unique.indexOf(against) + 1) % unique.length])}>
                {t('下一张', 'Next')}
              </B>
            )}
            {!attached && !a.reference && (
              <B
                click={() => {
                  attach({ ...a })
                  wb.dialog()
                }}
              >
                {t('复制到草稿', 'Copy to draft')}
              </B>
            )}
            {a.frame != null && (
              <B primary click={() => goTo(a)}>
                {t('返回该帧', 'Go to frame')}
              </B>
            )}
          </div>
          {against && <small>{label(against)}</small>}
        </>
      )}
    </>
  )
}
