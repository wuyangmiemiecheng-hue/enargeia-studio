// A decorative layer only. Blender and project boot must not wait for it.
export function watchIntro(onExit: () => void) {
  const layer = document.getElementById('bw-intro')
  if (!layer) {
    onExit()
    return
  }
  let active = true
  const dispose = () => {
    if (!active) return
    active = false
    layer.remove()
    window.clearTimeout(expiry)
    window.removeEventListener('keydown', skip, true)
    window.removeEventListener('pointerdown', hold, true)
    window.removeEventListener('click', click, true)
    layer.removeEventListener('animationend', finish)
    layer.removeEventListener('animationcancel', finish)
  }
  const dismiss = () => {
    if (!active) return
    dispose()
    onExit()
  }
  // A modal can set pointer-events:none on the body and treat pointerdown
  // as an outside dismissal. Swallow the gesture before it hits the dialog.
  const hold = (event: MouseEvent) => {
    if (getComputedStyle(layer).visibility === 'hidden') return
    event.stopImmediatePropagation()
  }
  const click = (event: MouseEvent) => {
    if (event.detail === 0 && !(event.target instanceof Node && layer.contains(event.target))) return
    event.preventDefault()
    event.stopImmediatePropagation()
    dismiss()
  }
  const skip = (event: KeyboardEvent) => {
    if (event.key !== 'Escape' || event.isComposing) return
    event.preventDefault()
    event.stopImmediatePropagation()
    dismiss()
  }
  const finish = (event: AnimationEvent) => {
    if (event.target === layer && event.animationName === 'bw-reveal') dismiss()
  }
  // Animation events own the transition. This timeout is only a fail-safe.
  const expiry = window.setTimeout(dismiss, 3200)
  if (getComputedStyle(layer).visibility === 'hidden' || getComputedStyle(layer).display === 'none') {
    dismiss()
    return
  }
  window.addEventListener('keydown', skip, true)
  window.addEventListener('pointerdown', hold, true)
  window.addEventListener('click', click, true)
  layer.addEventListener('animationend', finish)
  layer.addEventListener('animationcancel', finish)
  return dispose
}

// Keep a detached copy of the original SVG and lockup before startup removes
// the decorative layer. A replay must never enter the window-start sequence.
const artwork = document.getElementById('bw-intro')?.cloneNode(true) as HTMLElement | undefined
export const canReplay = !!artwork

export function replayIntro(host: HTMLElement | null, template = artwork) {
  if (!host || !template || document.getElementById('bw-intro') ||
      window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return
  const layer = template.cloneNode(true) as HTMLElement
  layer.removeAttribute('id')
  layer.classList.add('en-intro-replay')
  layer.dataset.running = 'true'
  const end = (e: AnimationEvent) => {
    if (e.target === layer && e.animationName === 'bw-reveal') layer.remove()
  }
  layer.addEventListener('animationend', end)
  layer.addEventListener('animationcancel', end)
  host.replaceChildren(layer)
}
