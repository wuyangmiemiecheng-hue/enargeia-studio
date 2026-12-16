import { getCurrentWindow } from '@tauri-apps/api/window'
import { watchIntro } from './intro'
import { render, rpc, run, wb } from './core'
import { applyAppearance } from './theme'
import type { Prefs } from './types'

type Launch = {prefs?: Prefs; testRun?: string}

// A bounded, content-free trace for isolated test libraries. Observe DOM changes as well
// as animation frames so a one-frame opening or focus leak cannot be hidden by polling.
function traceLaunch() {
  const samples: { at:number; source:string; intro:boolean; dialog:boolean; backdrop:boolean; focus:boolean; inert:boolean }[] = []
  Object.defineProperty(window, '__wbLaunchSamples', { value: samples, configurable: true })
  const start = performance.now()
  const record = (source: string) => {
    const dialog = document.querySelector('[role=dialog]')
    samples.push({
      at: performance.now(), source,
      intro: !!document.getElementById('bw-intro'),
      dialog: !!dialog,
      backdrop: !!document.querySelector('[data-glass-skip][style*="--glass-dialog-dim"]'),
      focus: !!dialog?.contains(document.activeElement),
      inert: document.querySelector('.app')?.hasAttribute('inert') ?? false,
    })
  }
  const observer = new MutationObserver(() => {
    if (samples.length < 1800) record('dom')
  })
  const focus = () => record('focus')
  const loop = () => {
    record('frame')
    if (samples.length > 1700 || performance.now() - start > 10000 ||
        (!document.getElementById('bw-intro') &&
         document.querySelector('[role=dialog],.workspace canvas.lens'))) {
      observer.disconnect()
      document.removeEventListener('focusin', focus)
    } else requestAnimationFrame(loop)
  }
  observer.observe(document.body, {childList:true, subtree:true})
  document.addEventListener('focusin', focus)
  record('start')
  requestAnimationFrame(loop)
}

// Show the hidden native window as soon as the lockup and lightweight preferences
// are available. Do not wait on requestAnimationFrame while WebView2 is hidden.
export function startWindow(done: () => void) {
  let disposed = false
  let stop: (() => void) | undefined
  let timeout = 0
  const load = rpc<Launch>('launch_prefs').catch(() => ({} as Launch))
  const deadline = new Promise<Launch>(resolve => {
    timeout = window.setTimeout(() => resolve({}), 1200)
  })
  run(Promise.race([load, deadline]).then(async data => {
    window.clearTimeout(timeout)
    if (disposed) return
    const prefs = data?.prefs
    if (prefs && !wb.setup) {
      wb.prefs = {...wb.prefs, ...prefs}
      applyAppearance(wb.prefs)
      render()
    }
    const layer = document.getElementById('bw-intro')
    if (wb.prefs.intro === false || window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) layer?.remove()
    if (data?.testRun) traceLaunch()
    performance.mark('wb:window-ready')
    stop = watchIntro(() => {
      performance.mark('wb:intro-done')
      done()
    })
    if (layer?.isConnected) {
      layer.dataset.running = 'true'
      performance.mark('wb:intro-start')
    }
    await getCurrentWindow().show()
    performance.mark('wb:window-shown')
  }))
  return () => {
    disposed = true
    window.clearTimeout(timeout)
    stop?.()
  }
}
