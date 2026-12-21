import { startWindow } from './startup'
import { requestWindowClose, WindowControls } from './WindowControls'
import { applyAppearance } from './theme'
import { useState, useEffect, useLayoutEffect, type PointerEvent } from 'react'
import { createRoot } from 'react-dom/client'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { GlassActionButton as Action, GlassTabs } from '@/components/liquid-glass'
import { I, IB, Drop, blue, B, clamp, type Glyph } from './ui'
import { appTitle, t, wb, useWorkbench, run, render, rpc } from './core'
import { files } from './references'
import { capture } from './assets'
import { Viewport } from './Viewport'
import Timeline from './Timeline'
import { Dialogs } from './Dialogs'
import { Chat } from './Chat'
import { Camera } from './Camera'
import { Render, RenderAlert, loadJobs } from './Render'
import type { Page } from './types'
import './app.css'
import './desktop.css'
import './settings.css'
import './window-frame.css'
function divider(e: PointerEvent<HTMLDivElement>, main = false) {
  const rail = e.currentTarget
  rail.setPointerCapture(e.pointerId)
  const rect = rail.parentElement!.getBoundingClientRect()
  rail.onpointermove = (p) => {
    const x = ((p.clientX - rect.left) / rect.width) * 100
    wb.update(main ? { width: clamp(x, 20, 36) } : { split: clamp(x, 30, 69) })
  }
  rail.onlostpointercapture = () => {
    rail.onpointermove = null
  }
}
function ProjectMenu() {
  const a: [string, () => unknown][] = [
    [t('首次连接', 'Set up connections'), () => wb.dialog('setup')],
    [t('新建项目', 'New project'), () => wb.dialog('new')],
    [t('打开副本…', 'Import copy…'), () => run(wb.choose())],
    [t('最近项目', 'Recent projects'), () => wb.dialog('recent')],
  ]
  if (wb.project)
    a.push(
      [t('恢复点', 'Recovery points'), () => wb.dialog('recoveries')],
      [t('保存', 'Save'), () => run(wb.save())],
      [t('另存副本', 'Save a copy'), () => run(wb.save(true))],
      [
        wb.visible ? t('隐藏 Blender', 'Hide Blender') : t('在 Blender 中打开', 'Show Blender'),
        () => run(wb.show()),
      ],
    )
  return (
    <Drop
      n="folder"
      label={wb.project?.name || t('项目', 'Project')}
      items={a.map((i) => i[0])}
      choose={(i) => a[i][1]()}
      align="start"
    />
  )
}
function Header() {
  const options = [
    ['scene', t('场景', 'Scene'), 'box'],
    ['camera', t('摄影机', 'Camera'), 'cam'],
    ['animation', t('动画', 'Animation'), 'film'],
    ['render', t('渲染', 'Render'), 'output'],
  ].map(([value, label, n]) => ({ value, label, icon: <I n={n as Glyph} /> }))
  return (
    <header className="nav" data-tauri-drag-region="">
      <div className="brand" data-tauri-drag-region="">
        <img src="/workbench.svg" width={30} height={30} alt="" draggable={false} />
        <span className="wordmark">{appTitle()}</span>
        <span className="project">
          <ProjectMenu />
        </span>
      </div>
      <GlassTabs
        aria-label={t('工作区', 'Workspace')}
        options={options}
        value={wb.doc.page}
        onValueChange={(v) => wb.go(v as Page)}
        highlightClassName="bg-blue-600"
        size="lg"
      />
      <div className="row gap-3 justify-end nav-tools" data-tauri-drag-region="">
        {wb.project && (
          <B title={wb.visible ? t('隐藏 Blender', 'Hide Blender') : t('在 Blender 中打开', 'Show Blender')}
            click={() => run(wb.show())}>
            <span className="blender-label">{wb.visible ? t('隐藏 Blender', 'Hide Blender') : t('在 Blender 中打开', 'Show Blender')}</span>
            <span className="blender-short" aria-hidden="true"><I n="eye" /> Blender</span>
          </B>
        )}
        <IB n="setup" label={t('显示与操作', 'Display & controls')} onClick={() => wb.dialog('settings')} />
      </div>
    </header>
  )
}
function Workspace() {
  const { page, layout, split, short, loop } = wb.doc,
    s = wb.scene!
  const anim = page === 'animation',
    cam = page === 'camera',
    scene = page === 'scene',
    out = page === 'render'
  const layouts = [
    t('左右双视图', 'Side by side'),
    t('上下双视图', 'Stacked'),
    t('画中画', 'Picture in picture'),
    t('单监看', 'Monitor only'),
  ]
  const playback = {
    frame: s.frame,
    playing: wb.playing,
    looping: loop,
    onLoop: () => wb.update({ loop: !loop }),
    onPlay: () => wb.toggle(),
    onSeek: (f: number) => wb.seek(f),
  }
  return (
    <>
      <div className="bar">
        <div className="row gap-3 min-w-0">
          {wb.doc.hide && (
            <IB n="collapse" label={t('展开聊天', 'Show chat')} onClick={() => wb.update({ hide: false })} />
          )}
          <I n="film" />
          <b className="truncate">{s.camera || wb.project?.name}</b>
          <span className="vline" />
          <span className="sub">
            {scene
              ? t('场景漫游', 'Explore')
              : cam
                ? t('机位设置', 'Camera setup')
                : anim
                  ? t('运镜', 'Motion')
                  : t('输出设置', 'Output')}
          </span>
        </div>
        <div className="row gap-2.5">
          {anim && (
            <>
              {layout < 2 && (
                <IB
                  n="compare"
                  label={t('交换视图', 'Swap views')}
                  onClick={() => wb.update({ swap: !wb.doc.swap })}
                />
              )}
              <Drop
                n="panels"
                label={layouts[layout]}
                items={layouts}
                choose={(i) => wb.go('animation', i)}
                value={layout}
              />
              <IB
                n="film"
                active={short}
                label={t('展开或收起动作编辑器', 'Toggle Action Editor')}
                onClick={() => wb.update({ short: !short })}
              />
            </>
          )}
          {scene && (
            <>
              <Drop
                n="cam"
                label={t('保存机位', 'Save pose')}
                items={[t('设为起点', 'Set start'), t('中间机位', 'Intermediate'), t('设为终点', 'Set end')]}
                choose={(i) => run(capture('scene', undefined, ['start', 'via', 'end'][i]))}
              />
              <B disabled={!wb.comparison} click={() => wb.dialog('compare')}>{t('同帧对比', 'Compare frame')}</B>
            </>
          )}
          {out ? (
            <B click={() => wb.go('animation')}>{t('返回动画', 'Back to animation')}</B>
          ) : (
            <Action
              onAction={() => capture(scene ? 'scene' : 'camera')}
              material="tinted"
              className={blue}
              icon={<I n="frame" />}
              resetAfter={1500}
              pendingLabel={t('截取中', 'Capturing')}
              successLabel={t('已引用', 'Attached')}
              errorLabel={t('重试', 'Retry')}
            >
              {scene && s.selected ? t('引用物体', 'Attach object') : t('引用当前帧', 'Attach frame')}
            </Action>
          )}
        </div>
      </div>
      <div className="workspace">
        {out ? (
          <Render key={wb.project?.id} />
        ) : (
          <>
            <div className="mainview">
              {anim ? (
                <div
                  className={'views layout' + layout + (wb.doc.swap ? ' swapped' : '')}
                  style={layout === 0 ? { gridTemplateColumns: split + '% 4px 1fr' } : {}}
                >
                  {layout !== 3 && <Viewport view="scene" />}
                  {layout === 0 && <div className="rail" onPointerDown={(e) => divider(e)} />}
                  <Viewport view="camera" />
                </div>
              ) : (
                <Viewport view={scene ? 'scene' : 'camera'} />
              )}
              {scene ? (
                <div className="bar">
                  <div className="row gap-2 min-w-0">
                    <I n="box" />
                    <span className="truncate">
                      {s.selected?.name || t('单击物体，再引用到对话', 'Select an object to attach it')}
                    </span>
                  </div>
                  <div className="row gap-2.5">
                    <B small click={() => wb.dialog('objects')}>
                      {t('对象列表', 'Objects')}
                    </B>
                    <B primary small disabled={!s.selected} click={() => run(capture('scene'))}>
                      {t('引用物体', 'Attach object')}
                    </B>
                  </div>
                </div>
              ) : (
                <div className={short || cam ? 'mini' : 'tracks'}>
                  <Timeline {...playback} compact={short || cam} />
                </div>
              )}
            </div>
            {cam && <Camera />}
          </>
        )}
      </div>
    </>
  )
}
function App() {
  useWorkbench()
  useLayoutEffect(() => {
    const title = appTitle()
    document.title = title
    if ('__TAURI_INTERNALS__' in window) {
      void getCurrentWindow().setTitle(title).catch(() => console.warn('Could not update the window title'))
    }
  }, [wb.prefs.language])
  const [introDone, setIntroDone] = useState(() => !document.getElementById('bw-intro'))
  const s = wb.scene,
    d = wb.doc
  const [starting, setStarting] = useState(true)
  useLayoutEffect(() => {
    const apply = () => applyAppearance(wb.prefs)
    apply()
    const media = window.matchMedia?.('(prefers-color-scheme: dark)')
    const change = () => { apply(); render() }
    media?.addEventListener('change', change)
    return () => media?.removeEventListener('change', change)
  }, [wb.prefs.theme, wb.prefs.accent, wb.prefs.glass])
  useEffect(() => {
    const clearIntro = startWindow(() => setIntroDone(true))
    run(
      wb.bootstrap().catch((e) => {
        wb.dialog('setup')
        throw e
      }).finally(() => setStarting(false)),
    )
    const windowHandle = getCurrentWindow()
    // Use Tauri's native drop only. Register once and release asynchronous
    // listeners even when a development remount occurs before registration.
    let disposed = false
    const cleanup: (() => void)[] = []
    function track(pending: Promise<() => void>) {
      run(pending.then(unlisten => {
        if (disposed) unlisten()
        else cleanup.push(unlisten)
      }))
    }
    track(windowHandle.onDragDropEvent(e => {
      if (e.payload.type === 'drop' && !disposed && !wb.modal && !document.getElementById('bw-intro'))
        run(files(e.payload.paths))
    }))
    track(windowHandle.onCloseRequested(e => {
      e.preventDefault()
      if (!disposed) requestWindowClose()
    }))
    const timer = setInterval(() => {
      if (wb.migration === 'idle' && !wb.pending && !wb.playing && !wb.writing && !wb.navigating) run(wb.refresh())
    }, 850)
    const monitor = setInterval(() => {
      if (wb.migration !== 'idle' || (wb.presenting && !wb.activeJobs.length)) return
      wb.webgl = !!document.querySelector('[data-glass-host][data-glass-ready]')
      render()
      if (wb.project || wb.activeJobs.length) run(loadJobs())
    }, 1500)
    return () => {
      disposed = true
      cleanup.forEach(unlisten => unlisten())
      clearIntro?.()
      clearInterval(timer)
      clearInterval(monitor)
    }
  }, [])
  const workspace = (
    <div className="app" inert={!introDone || starting}>
      <Header />
      <div className="bodyrow">
        {!d.hide && (
          <>
            <aside style={{ width: 'clamp(316px, ' + d.width + '%, min(510px, 100% - 760px))' }}>
              <Chat />
            </aside>
            <div className="rail" onPointerDown={(e) => divider(e, true)} />
          </>
        )}
        <article>
          {starting ? (
            <div className="empty" role="status">{t('正在载入显境…', 'Loading Enargeia…')}</div>
          ) : s && wb.project ? (
            <Workspace />
          ) : wb.modal === 'setup' ? null : (
            <div className="empty">
              <img src="/workbench.svg" width={64} height={64} alt="" />
              <strong>{appTitle()}</strong>
              <p>
                {wb.pending
                  ? t('正在连接 Blender…', 'Connecting to Blender…')
                  : wb.error ||
                    t('创建空工程或打开本机工程副本', 'Create a new project or open a local copy')}
              </p>
              <B primary disabled={wb.pending} click={() => wb.dialog('setup')}>
                {t('设置连接', 'Set up connections')}
              </B>
            </div>
          )}
          {wb.notice && !wb.modal && (
            <div role="status" className="note">
              {wb.notice}
            </div>
          )}
        </article>
      </div>
      <footer>
        <span title={wb.project?.path}>
          ●　{wb.webgl ? 'WebGL2' : t('静态回退', 'Static fallback')}　 /
          {wb.persistError ||
            wb.error ||
            (wb.project
              ? wb.project.name + (s?.dirty ? ' *' : '') + ' · v' + s?.version
              : t('未连接', 'Disconnected'))}
        </span>
        {wb.renderAlerts.length && !wb.modal ? (
          <RenderAlert />
        ) : (
          <span>
            {wb.pending
              ? t('正在连接…', 'Connecting…')
              : wb.writing
                ? t('正在写入…', 'Writing…')
                : wb.frozen
                  ? t('截取中…', 'Capturing…')
                  : d.page === 'scene'
                    ? t(
                        'Z 着色　 中键旋转　 滚轮缩放　 Ctrl + Z 撤销',
                        'Z Shading　 MMB Orbit　 Wheel Zoom　 Ctrl+Z Undo',
                      )
                    : t(
                        '时间轴聚焦　 空格 播放 / 暂停　 ← → 逐帧',
                        'Timeline　 Space Play / Pause　 ← → Step',
                      )}
          </span>
        )}
        {s && (
          <span className="mono">
            {s.fps} FPS　 {s.end - s.start + 1} F　 {s.width} × {s.height}
          </span>
        )}
      </footer>
      {/* Keep the pending modal in workbench state. Mount the portal only after the intro exits. */}
      {introDone && !starting && <Dialogs />}
    </div>
  )
  return <>{workspace}{introDone && <WindowControls />}</>
}
createRoot(document.getElementById('root')!).render(<App />)
