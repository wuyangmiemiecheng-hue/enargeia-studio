import { useEffect, useState } from 'react'
import { identity, inspect, ready } from './references'
import { rpc, t, wb, render, run } from './core'
import { F } from './ui'
import type { Attachment, View, Pose } from './types'
type FileResult = { path: string; name: string; hash: string; dataUrl?: string; text?: string }
const cache = new Map<string, Promise<string>>()
export function load(path: string) {
  if (cache.has(path)) return cache.get(path)!
  const task = rpc<{ dataUrl: string }>('asset', { path }).then((v) => v.dataUrl)
  cache.set(path, task)
  if (cache.size > 24) cache.delete(cache.keys().next().value!)
  task.catch(() => cache.delete(path))
  return task
}
export async function imageSource(file: Attachment, thumb = false) {
  if (!file.reference) return load(file.path)
  const ref = file.reference
  if (ready(ref) && ref.project === wb.chatProject && ref.session === wb.chat.id) {
    const result = await inspect<{ dataUrl?: string }>(ref, 'ref_read', { mode: 'preview', thumb })
    if (result.dataUrl) return result.dataUrl
  }
  throw t('图像预览不可用', 'Image preview unavailable')
}
export function Thumb({ file, className }: { file: Attachment; className?: string }) {
  const [state, set] = useState<{ path: string; src: string }>()
  useEffect(() => {
    let stale = false
    const key = identity(file)
    if (file.image)
      imageSource(file, !className).then(
        (src) => !stale && set({ path: key, src }),
        () => !stale && set({ path: key, src: '' }),
      )
    return () => {
      stale = true
    }
  }, [file.path, file.image, file.reference?.refId])
  if (!file.image) return <span className="mono">FILE</span>
  if (!state || state.path !== identity(file)) return <span>…</span>
  return state.src ? (
    <img className={className} src={state.src} alt={file.name} />
  ) : (
    <span>{t('文件不可用', 'File unavailable')}</span>
  )
}
export function label(a: Attachment) {
  return [a.name, a.frame != null ? F(a.frame) : '', a.time != null ? a.time + 's' : '']
    .filter(Boolean)
    .join(' · ')
}
// A/B captions describe the frozen reference, even if the live selection
// changes before read-back. Keep each capture's actual metadata intact.
export function comparisonLabel(source: Attachment, frame: Attachment) {
  return label({ ...frame, name: source.name })
}
export function preview(a: Attachment, member?: string, detail?: string) {
  wb.refDetail = detail
  wb.refMember = member
  wb.attachment = a
  wb.dialog('ref')
}
export function attach(a: Attachment, chat = wb.chat) {
  chat.assets.push(a)
  wb.update({ hide: false })
}
export function assertProject() {
  if (!wb.project || wb.pending) throw t('请先打开工程', 'Open a project first')
  return wb.project.id
}
export async function annotate(a: Attachment, box: number[]) {
  const img = new Image()
  img.src = await load(a.original || a.path)
  await img.decode()
  const c = document.createElement('canvas')
  c.width = img.width
  c.height = img.height
  const ctx = c.getContext('2d')!
  ctx.drawImage(img, 0, 0)
  const [x, y, u, v] = box
  ctx.strokeStyle = '#ff9331'
  ctx.lineWidth = Math.max(2, c.width / 420)
  ctx.strokeRect(x * c.width, y * c.height, (u - x) * c.width, (v - y) * c.height)
  return marked(a, c, box)
}
export async function marked(a: Attachment, canvas: HTMLCanvasElement, box?: number[]) {
  const result = await rpc<FileResult>('import', {
    name: 'annotation.png',
    dataUrl: canvas.toDataURL('image/png'),
  })
  return { ...a, original: a.original || a.path, path: result.path, hash: result.hash, box: box || a.box }
}
export function sameShot(a: { cameraId?: string }, b: { cameraId?: string }) {
  return !!a.cameraId && a.cameraId === b.cameraId
}
export async function capture(view: View = wb.activeView, box?: number[], role?: string) {
  const chat = wb.chat,
    key = assertProject()
  try {
    let a: Attachment = await wb.readCapture(view)
    if (box) a = await annotate(a, box)
    if (role) {
      const pose = a.pose || (await rpc<Pose>('pose', { view }))
      a = { ...a, role, pose }
      if (key !== wb.project?.id) throw t('工程已切换', 'Project changed')
      if (a.camera && !a.cameraId) throw t('摄影机标识缺失或重复，请先检查摄影机', 'Resolve the missing or duplicate camera ID first')
      const poses = wb.doc.poses.filter((p) => !sameShot(p, a) || role === 'via' || p.role !== role)
      poses.push({ ...a })
      poses.sort((a, b) => ['start', 'via', 'end'].indexOf(a.role) - ['start', 'via', 'end'].indexOf(b.role))
      wb.doc.poses = poses
    }
    if (key !== wb.project?.id) throw t('工程已切换', 'Project changed')
    wb.mark = false
    attach(a, chat)
  } catch (e) {
    wb.note(e)
    throw e
  }
}
export function goTo(a: Attachment) {
  const s = wb.scene
  if (
    !s ||
    a.frame == null ||
    s.version !== a.version ||
    (!!a.camera || !!s.camera) && !sameShot(a, s) ||
    a.instance !== s.instance ||
    (a.selected && s.objects.filter((o) => o.id === a.selected?.id).length !== 1)
  )
    return wb.note(t('引用失效，请重新引用', 'Reference expired. Attach again.'))
  wb.go(a.view === 'scene' ? 'scene' : 'camera')
  wb.seek(a.frame)
  if (a.selected) run(rpc('select', { view: a.view, id: a.selected.id }).then(() => wb.refresh()))
}
