import { invoke } from '@tauri-apps/api/core'
import type { Scene, View } from './types'

export type Ticket = {
  epoch: number; request: number; stream?: number; mode: View | 'dual'
  project: string; cameraId: string; instance: string; camera: string; version: number
}
export type Source = Pick<Scene, 'instance' | 'version' | 'camera' | 'frame'>
const utf8 = new TextDecoder('utf-8', { fatal: true })
export function pixels(buffer: ArrayBuffer, start = 0, length = buffer.byteLength) {
  if (length < 16) return
  const h = new DataView(buffer, start, length)
  const gen = h.getUint32(0, true), width = h.getUint32(4, true),
    height = h.getUint32(8, true), frame = h.getInt32(12, true)
  const offset = length - width * height * 4
  if (!width || !height || ![16, 336, 648].includes(offset)) throw Error('Invalid RGBA frame')
  const text = (i: number, size: number) => {
    const bytes = new Uint8Array(buffer, start + i, size)
    const end = bytes.indexOf(0)
    return utf8.decode(end === -1 ? bytes : bytes.subarray(0, end))
  }
  // WB02 remains readable for previously archived evidence only.
  if (offset !== 16 && text(16, 4) !== (offset === 648 ? 'WB03' : 'WB02'))
    throw Error('Viewport protocol mismatch')
  const source = offset !== 16
    ? { version: h.getUint32(20, true), instance: text(24, 48), camera: text(72, 256), view: text(328, 8) }
    : undefined
  const stamp = offset === 648 ? {
    epoch: h.getUint32(336, true), request: h.getUint32(340, true),
    project: text(344, 48), cameraId: text(392, 256)
  } : undefined
  return { gen, width, height, frame, source, stamp, data: new Uint8ClampedArray(buffer, start + offset, width * height * 4) }
}
export type Surface = NonNullable<ReturnType<typeof pixels>>
export function acceptsFrame(
  image: Surface, scene: Source | undefined, view: View, displayed: number,
  requested?: number, playing = false,
) {
  const src = image.source
  return !!scene && !!src && image.gen > displayed && src.instance === scene.instance &&
    src.version === scene.version && src.camera === scene.camera && src.view === view &&
    (image.frame === (requested ?? scene.frame) || (playing && image.frame === scene.frame))
}
type Sink = { generation: () => number; paint: (image: Surface) => void }
const sinks = new Map<View, Sink>()
export function subscribeView(view: View, sink: Sink) {
  sinks.set(view, sink)
  return () => { if (sinks.get(view) === sink) sinks.delete(view) }
}
export function prepare(raw: ArrayBuffer, ticket: Ticket, frame: number) {
  let cursor = 0
  function take() {
    const len = new DataView(raw, cursor, 4).getUint32(0, true)
    cursor += 4
    if (!len || cursor + len > raw.byteLength) throw Error('Incomplete playback packet')
    const start = cursor
    cursor += len
    return {start, len}
  }
  const meta = take()
  const data = JSON.parse(utf8.decode(new Uint8Array(raw, meta.start, meta.len)))
  if (data.frame !== frame || data.pose.camera !== ticket.camera ||
      Object.entries(ticket).some(([k,v]) => data.ticket[k] !== v)) throw Error('Evaluation changed')
  const views: View[] = ticket.mode === 'dual' ? ['scene', 'camera'] : [ticket.mode]
  const pair = views.map(view => {
    const {start, len} = take()
    const image = pixels(raw, start, len)
    const sink = sinks.get(view)
    const stamp = image?.stamp
    if (!sink || !image || !stamp || stamp.epoch !== ticket.epoch || stamp.request !== ticket.request ||
        stamp.project !== ticket.project || stamp.cameraId !== ticket.cameraId ||
        !acceptsFrame(image, {...ticket,frame}, view, Math.max(sink.generation(),data.generation)))
      throw Error('Viewport binding changed')
    return {sink, image}
  })
  if (cursor !== raw.byteLength) throw Error('Unexpected playback packet')
  // Do not await, emit callbacks or yield to another paint between the two canvases.
  return { data, paint: () => { for (const {sink, image} of pair) sink.paint(image) } }
}


type SharedEvent = Event & {
  additionalData?: { kind: string; epoch: number; request: number }
  getBuffer(): ArrayBuffer
}
type WebView = EventTarget & { releaseBuffer: (data: ArrayBuffer) => void }
let fallback = false
export async function transfer(ticket: Ticket, frame: number) {
  const bridge = (window as Window & { chrome?: { webview?: WebView } }).chrome?.webview
  const shared = !fallback && typeof bridge?.releaseBuffer === 'function'
  let finish: (v: ArrayBuffer) => void
  const packet = new Promise<ArrayBuffer>(ok => { finish = ok })
  let held: ArrayBuffer | undefined
  const release = () => {
    if (!held) return
    const old = held
    held = undefined
    bridge!.releaseBuffer(old)
  }
  const receive = (event: Event) => {
    const e = event as SharedEvent, tag = e.additionalData
    if (tag?.kind !== 'wb03') return
    const data = e.getBuffer()
    // Synchronous Canvas2D paint only reads the buffer. Keep one lease until
    // both surfaces have been consumed or the current ticket is invalidated.
    if (!held && tag.epoch === ticket.epoch && tag.request === ticket.request) {
      held = data
      finish(data)
    } else bridge!.releaseBuffer(data)
  }
  if (shared) bridge!.addEventListener('sharedbufferreceived',receive)
  let timer: number | undefined
  try {
    const raw = await invoke<ArrayBuffer>('present', {ticket, frame, shared})
    if (raw.byteLength || !shared) return {raw, shared:false, release}
    const limit = new Promise<never>((_,fail) => {
      timer = window.setTimeout(() => {
        fallback = true
        fail(Error('WebView transfer timed out. Retry using the fallback transport.'))
      },1500)
    })
    return {raw:await Promise.race([packet,limit]),shared:true,release}
  } catch (error) {
    release()
    throw error
  } finally {
    window.clearTimeout(timer)
    if (shared) bridge!.removeEventListener('sharedbufferreceived',receive)
  }
}
