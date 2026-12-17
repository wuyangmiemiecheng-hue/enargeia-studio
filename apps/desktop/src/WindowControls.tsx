import { useCallback, useLayoutEffect, useRef, useState } from 'react'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { bindPersistentLayer } from '@ui-sdk/core'
import { GlassButton } from '@/components/liquid-glass'
import { run, t } from './core'

const glyphs = {
  minimize: 'M3 8h10',
  maximize: 'M4.3 3.25h7.4q1 0 1 1v7.5q0 1-1 1H4.3q-1 0-1-1v-7.5q0-1 1-1Z',
  restore: 'M5.5 3h6.7q.8 0 .8.8v6.7 M3 5.5h7.5V13H3z',
  close: 'M3.6 3.6l8.8 8.8m0-8.8-8.8 8.8',
}

export function WindowControls() {
  const host = useRef<HTMLDivElement>(null)
  const [maximized, setMaximized] = useState(false)
  const revision = useRef(0)
  const syncSize = useCallback(async () => {
    if (!host.current) return
    const request = ++revision.current
    const large = await getCurrentWindow().isMaximized()
    if (!host.current || request !== revision.current) return
    setMaximized(large)
    document.documentElement.toggleAttribute('data-maximized', large)
  }, [])

  useLayoutEffect(() => {
    const node = host.current!
    // ui-sdk keeps this one region above glass dialogs. Clicking a window
    // command must not dismiss a dialog, approve a request or change projects.
    const release = bindPersistentLayer(node)
    if (typeof node.showPopover === 'function') {
      node.popover = 'manual'
      try {
        node.showPopover()
      } catch {
        node.removeAttribute('popover')
      }
    }
    const unlisten = getCurrentWindow().onResized(() => run(syncSize()))
    run(unlisten)
    run(syncSize())
    return () => {
      ++revision.current
      release()
      document.documentElement.removeAttribute('data-maximized')
      void unlisten.then(
        (off) => off(),
        () => {},
      )
    }
  }, [syncSize])

  const actions = [
    ['minimize', t('最小化', 'Minimize'), () => getCurrentWindow().minimize()],
    [
      maximized ? 'restore' : 'maximize',
      maximized ? t('还原', 'Restore') : t('最大化', 'Maximize'),
      () => getCurrentWindow().toggleMaximize().then(syncSize),
    ],
    // Route through the same onCloseRequested guard as Alt+F4.
    ['close', t('关闭窗口', 'Close window'), () => getCurrentWindow().close()],
  ] as const
  return (
    <div ref={host} className="window-controls" role="group" aria-label={t('窗口控制', 'Window controls')}>
      {actions.map(([action, label, invoke]) => (
        <GlassButton
          key={action === 'restore' ? 'maximize' : action}
          size="sm"
          pull={false}
          material="tinted"
          className={'window-button window-' + action}
          aria-label={label}
          title={label}
          onClick={() => run(invoke())}
          icon={
            <svg
              viewBox="0 0 16 16"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.4"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d={glyphs[action]} />
            </svg>
          }
        />
      ))}
    </div>
  )
}
