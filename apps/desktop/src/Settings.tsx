import { useEffect, useRef, useState, type ReactNode } from 'react'
import { canReplay, replayIntro } from './intro'
import { getVersion } from '@tauri-apps/api/app'
import { GlassTabs } from '@/components/liquid-glass'
import { B, I, type Glyph } from './ui'
import { appTitle, t, wb, rpc, run } from './core'
import { accents } from './theme'
import { Row, Toggle } from './SettingControls'
import { Connections } from './Connections'
import type { Prefs } from './types'

function Appearance({language}:{language:ReactNode}) {
  const names = {
    blue:t('湖蓝','Lake blue'), violet:t('靛紫','Violet'),green:t('松绿','Pine green'),
    amber:t('琥珀','Amber'), rose:t('玫红','Rose'),
  }
  const selected = wb.prefs.accent || 'blue'
  const looks = {system:t('跟随系统','System'),light:t('浅色','Light'),dark:t('深色','Dark')}
  return <>
    <p>{t('只改变显境界面，保留素材和渲染画面的原始颜色。','Appearance applies to the interface. Media and rendered images keep their original colors.')}</p>
    <div className="looks">{(Object.keys(looks) as (keyof typeof looks)[]).map((theme,i) => {
      const chosen = (wb.prefs.theme || 'dark') === theme
      return <button className="look" key={theme} onClick={()=>wb.preference({theme})} aria-pressed={chosen}>
        <div className={'mac p'+i} aria-hidden="true">
          <div className="mac-bar"><u/><u/><u/></div><em/>
          <div className="mac-view"><img src="/workbench.svg" alt=""/></div>
          <div className="mac-track"><i/></div>
        </div>
        <div className="cap">{looks[theme]}{chosen&&<span className="tick"><I n="check"/></span>}</div>
      </button>
    })}</div>
    <div className="wb-group">
      <Row title={t('强调色','Accent color')} note={names[selected] + t(' · 选中项、按钮和开关',' · Selections, buttons and switches')}>
        <div className="swatches">{(Object.keys(accents) as (keyof typeof accents)[]).map(accent=>
          <button key={accent} aria-label={names[accent]} title={names[accent]} style={{background:accents[accent]}} onClick={()=>wb.preference({accent})} aria-pressed={selected===accent}>
            {selected===accent&&<I n="check"/>}
          </button>)}</div>
      </Row>
      <Toggle label={t('玻璃效果','Glass effects')} note={t('关闭后使用实色面板。','Turn off for solid panels.')} checked={wb.prefs.glass!==false} change={glass=>wb.preference({glass})}/>
      <Toggle label={t('启动动画','Startup animation')} note={t('首次连接在动画结束后显示。点击或按 Esc 跳过。','Setup appears after the animation. Click or press Esc to skip.')} checked={wb.prefs.intro!==false} change={intro=>wb.preference({intro})}/>
    </div>
    <div className="wb-actions"><span>{t('更改即时预览','Changes apply immediately')}</span>
      <B small click={()=>wb.preference({theme:'dark',accent:'blue',glass:true,intro:true})}>{t('恢复外观默认值','Reset appearance')}</B>
    </div>
    <div className="wb-group">
      <Row title={t('语言','Language')}>{language}</Row>
      <Row title={t('工程权限','Project permissions')}>
        <GlassTabs aria-label={t('权限', 'Permissions')} value={wb.prefs.permission}
          options={[
            { label: t('只查看', 'View'), value: 'read' },
            { label: t('修改前询问', 'Ask before edits'), value: 'ask' },
            { label: t('项目内自动', 'Auto'), value: 'auto' },
          ]}
          onValueChange={permission=>wb.preference({permission:permission as Prefs['permission']})}
          highlightClassName="bg-blue-600" />
      </Row>
    </div>
  </>
}

function Playback(){
  const d = wb.doc
  const mode = wb.prefs.playbackMode || 'smooth'
  const label = t('预览模式','Preview mode')
  const s = wb.scene
  return <>
    <p>{t('这些选项只影响运镜预览。正式输出沿用工程设置。','These options apply to camera previews. Final output follows the project settings.')}</p>
    <div className="wb-group">
      <Row title={label}>
        <GlassTabs aria-label={label} value={mode} options={[
          {label:t('流畅优先','Smooth'),value:'smooth'},
          {label:t('逐帧检查','Inspect frames'),value:'inspect'},
        ]} onValueChange={v=>wb.preference({playbackMode:v as Prefs['playbackMode']})} highlightClassName="bg-blue-600"/>
      </Row>
      <p className="wb-hint">{mode==='smooth'?
        t('保持运镜速度，负载高时可能跳过预览帧。暂停后恢复清晰画面。','Keeps the camera moving in real time. Preview frames may be skipped under load. Pause for a sharp image.'):
        t('依次显示每一帧。负载高时播放会变慢，适合核对首尾帧和关键动作。','Displays every frame in order. Playback slows under load for precise inspection.')}</p>
      <Toggle label={t('显示实时帧率','Show live frame rate')} note={t('将项目帧率和实际预览速度分开。','Show project and actual preview speeds separately.')} checked={wb.prefs.showFps!==false} change={showFps=>wb.preference({showFps})}/>
      <Toggle label={t('新项目默认循环播放','Loop new projects by default')} note={t('已保存的项目保留自己的设置。','Existing projects keep their settings.')} checked={wb.prefs.defaultLoop!==false} change={defaultLoop=>wb.preference({defaultLoop})}/>
    </div>
    {wb.project && s && <>
      <div className="wb-actions"><b>{wb.project.name}</b><span>F{s.frame} / {s.end} · {s.fps} FPS</span></div>
      <progress className="wb-frames" value={s.frame - s.start + 1} max={s.end - s.start + 1} aria-label={t('当前帧','Current frame')}/>
      <div className="wb-group">
        <Toggle label={t('构图参考线','Composition guides')} checked={d.guides} change={guides=>wb.update({guides})}/>
        <Toggle label={t('循环播放','Loop playback')} checked={d.loop} change={loop=>wb.update({loop})}/>
        <Toggle label={t('折叠动作编辑器','Collapse Action Editor')} checked={d.short} change={short=>wb.update({short})}/>
      </div>
    </>}
    <p>{t('中键旋转，Shift 加中键平移，滚轮缩放。聚焦视口后按 Z 着色，Shift + 反引号步行。按 Enter 确认或 Esc 退出。',
    'Orbit with middle mouse, pan with Shift, zoom with wheel. Focus viewport for Z shading or Shift + backtick to walk, Enter to confirm or Esc to cancel.')}</p>
  </>
}

export function Settings({language,storage,updates}:{language:ReactNode;storage:ReactNode;updates:ReactNode}) {
  const pages = [
    { id: 'appearance', icon: 'dark', label: t('外观','Appearance') },
    { id: 'playback', icon: 'play', label: t('播放','Playback') },
    { id: 'storage', icon: 'db', label: t('项目与存储','Projects & storage') },
    { id: 'connections', icon: 'setup', label: t('连接设置','Connections') },
    { id: 'about', icon: 'info', label: t('关于','About') },
  ] as const satisfies readonly {id:string; icon:Glyph; label:string}[]
  type Page = typeof pages[number]['id']
  const preview = useRef<HTMLDivElement>(null)
  const [repository, setRepository] = useState<string | null>(null)
  const locked = wb.migration !== 'idle'
  // Open each panel lazily. Keeping visited panels mounted preserves storage
  // drafts, scroll offsets and in-flight discovery without rerunning work.
  const [page, select] = useState<Page>('appearance')
  const [visited, remember] = useState<Page[]>(['appearance'])
  const openPage = (id:Page) => {
    if (locked) return
    if (!visited.includes(id)) remember(previous => [...previous, id])
    select(id)
  }
  const [version,showVersion] = useState('…')
  useEffect(()=>{
    run(getVersion().then(showVersion))
    run(rpc<string | null>('repository').then(setRepository))
  },[])
  return <div className="wb-settings">
    <nav aria-label={t('设置','Settings')}>
      <small>{t('设置','Settings')}</small>
      {pages.map(({id, icon, label})=><button key={id} className="wb-nav" data-page={id}
        aria-current={page===id?'page':undefined} aria-controls={'wb-settings-'+id}
        disabled={locked} onClick={()=>openPage(id)}>
        <I n={icon}/>{label}
      </button>)}
      <div className="wb-sidefoot"><img width={24} height={24} alt="" src="/workbench.svg"/><span>{appTitle()}<br/><b>{version}</b></span></div>
    </nav>
    {pages.map(({id, label})=><section key={id} id={'wb-settings-'+id} hidden={page!==id}
      aria-label={label} tabIndex={0}>
      {visited.includes(id) && <>
      <h1>{label}</h1>
      {id==='appearance'&&<Appearance language={language}/>}
      {id==='playback'&&<Playback/>}
      {id==='storage'&&storage}
      {id==='connections'&&<Connections/>}
      {id==='about'&&<>
        <div className="wb-hero" style={{position:'relative'}}>
          <div className="en-intro-host" aria-hidden="true" ref={preview}/>
          <img width={92} height={92} src="/workbench.svg" alt=""/>
          <h2>{appTitle()}</h2>
          <p lang="en">Let words become visible.</p>
          <p>{t('版本','Version')} {version}</p>
        </div>
        {canReplay && <div className="en-replay-control" style={{textAlign:'center',margin:'2px 0 16px'}}>
          <B small click={()=>replayIntro(preview.current)}><I n="play"/> {t('重播开场动画','Replay opening')}</B>
        </div>}
        <div className="wb-group">
          <Row title={t('开发者','Developer')}><span>五羊咩咩成</span></Row>
          <Row title={t('联系开发者','Contact developer')} note={t('ORCID 个人主页','ORCID profile')}>
            <button className="wb-external" title="https://orcid.org/0009-0007-7914-0207" onClick={()=>run(rpc('open_contact'))}>0009-0007-7914-0207 <I n="link"/></button>
          </Row>
          {repository && <Row title={t('GitHub 项目','GitHub project')}>
            <button className="wb-external" title={repository} onClick={()=>run(rpc('open_repository'))}>
              {t('查看源代码','View source')} <I n="link"/>
            </button>
          </Row>}
        </div>
        <div className="stack">{updates}</div>
        <p>{wb.webgl ? 'WebGL2' : t('静态回退', 'Static fallback')}</p>
      </>}
      </>}
    </section>)}
  </div>
}
