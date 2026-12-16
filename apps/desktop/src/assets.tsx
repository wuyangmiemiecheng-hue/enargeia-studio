import { useEffect, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { rpc, t, wb, render, run } from './core'
import { F } from './ui'
import type { Attachment, Chat, View, Pose } from './types'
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
export function Thumb({ file, className }: { file: Attachment; className?: string }) {
  const [state, set] = useState<{ path: string; src: string }>()
  useEffect(() => {
    let stale = false
    if (file.image)
      load(file.path).then(
        (src) => !stale && set({ path: file.path, src }),
        () => !stale && set({ path: file.path, src: '' }),
      )
    return () => {
      stale = true
    }
  }, [file.path, file.image])
  if (!file.image) return <span className="mono">FILE</span>
  if (!state || state.path !== file.path) return <span>…</span>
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
export function preview(a: Attachment) {
  wb.attachment = a
  wb.dialog('ref')
}
export function attach(a: Attachment, chat = wb.chat) {
  chat.assets.push(a)
  wb.update({ hide: false })
}
function addFile(file: FileResult, chat: Chat, time?: number) {
  const { dataUrl, ...info } = file
  if (dataUrl) {
    cache.set(file.path, Promise.resolve(dataUrl))
    if (cache.size > 24) cache.delete(cache.keys().next().value!)
  }
  attach({ ...info, role: 'reference', image: !!dataUrl || /\.(?:png|jpe?g|webp)$/i.test(info.path), time }, chat)
}
export function assertProject() {
  if (!wb.project || wb.pending) throw t('请先打开工程', 'Open a project first')
  return wb.project.id
}
export let videoPath = ''
export async function files(paths?: string[], time?: number) {
  const key = assertProject(),
    chat = wb.chat
  const input = paths || (await open({ multiple: true })) || []
  const failed: string[] = []
  let video = ''
  for (const path of input) {
    if (key !== wb.project?.id) return
    if (/\.(mov|mp4|webm|mkv|avi|m4v)$/i.test(path) && time == null) {
      if (!video) video = path
      else failed.push((path.split(/[\\/]/).pop() || path) + t(' · 请逐个提取视频帧', ' · Extract one video at a time'))
      continue
    }
    try {
      const result = await rpc<FileResult>('import', { path, time })
      if (key === wb.project?.id) addFile(result, chat, time)
    } catch (e) {
      failed.push((path.split(/[\\/]/).pop() || path) + ' · ' + String(e))
    }
  }
  if (key !== wb.project?.id) return
  if (video && chat === wb.chat) {
    videoPath = video
    wb.dialog('video')
  } else if (video) {
    failed.push(t('会话已切换，请重新添加视频。', 'Chat changed. Add the video again.'))
  }
  if (failed.length) wb.note(failed.join(' · '))
}
export async function paste(list: File[]) {
  const key = assertProject(),
    chat = wb.chat
  for (const image of list) {
    if (!image.type.startsWith('image/')) throw t('请用文件选择器添加', 'Use the file picker')
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const r = new FileReader()
      r.onload = () => resolve(String(r.result))
      r.onerror = () => reject(r.error)
      r.readAsDataURL(image)
    })
    if (key !== wb.project?.id) return
    const result = await rpc<FileResult>('import', { name: image.name, dataUrl })
    if (key === wb.project?.id) addFile(result, chat)
  }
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
