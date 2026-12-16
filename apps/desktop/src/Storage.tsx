import { useEffect, useState, type ReactNode } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { rpc, run, t, wb } from './core'
import { Row, Toggle } from './SettingControls'
import { B, I } from './ui'

type Location = {path:string;free:number;total:number;bytes:number;online:boolean;custom:boolean}
type Defaults = 'projects'|'render'|'output'
type Move = 'project'|'library'
type Info = Record<Defaults|Move|'codex',Location> & {defaults:Record<Defaults,string>}
type Preview = {id:string;path:string;parent:string;free:number;duplicate:boolean}
type Plan = {from:string;to:string;files:number;bytes:number;free:number;threads:number;retained:string[];token:string}

export function size(bytes:number) {
  if(!Number.isFinite(bytes)) return '—'
  const unit = Math.max(0,Math.min(4,Math.floor(Math.log2(bytes)/10)))
  return (bytes / 1024 ** unit).toLocaleString(wb.prefs.language,{maximumFractionDigits:2})+' '+['B','KiB','MiB','GiB','TiB'][unit]
}

export function PathText({path,short=false}:{path:string;short?:boolean}) {
  return <div className="wb-path">
    <span title={path} className="mono">{short&&path.length>60?path.slice(0,26)+'…'+path.slice(-31):path}</span>
    <button title={t('复制完整路径','Copy full path')} aria-label={t('复制完整路径','Copy full path')} onClick={()=>run(navigator.clipboard.writeText(path).then(()=>{wb.note(t('已复制路径','Path copied'))}))}>
      <I n="compare"/>
    </button>
  </div>
}

function Folder({path,change,placeholder,disabled}:{path:string;change:(value:string)=>void;placeholder?:string;disabled:boolean}) {
  const title = t('选择本机文件夹','Select a local folder')
  async function browse(){
    const chosen = await open({directory:true,title})
    if(chosen) change(chosen)
  }
  return <div className="row gap-2">
    <input className="min-w-0 flex-1" aria-label={t('文件夹路径','Folder path')} disabled={disabled} placeholder={placeholder} value={path} title={path} spellCheck={false} onChange={e=>change(e.target.value)}/>
    <B small disabled={disabled} click={()=>run(browse())}>{t('浏览…','Browse…')}</B>
  </div>
}

export function NewProject(){
  const [id] = useState(()=>crypto.randomUUID())
  const [name,setName] = useState('')
  const [parent,change] = useState('')
  const [makeDefault,remember] = useState(false)
  const [preview,setPreview] = useState<Preview>()
  const [error,failed] = useState('')
  const [waiting,busy] = useState(false)
  useEffect(()=>{
    let current = true
    failed('')
    setPreview(undefined)
    const timer = window.setTimeout(()=>{
      rpc<Preview>('project_preview',{name,parent,projectId:id})
        .then(p=>{if(current) setPreview(p)})
        .catch(e=>{if(current) failed(String(e))})
    },70)
    return ()=>{ current=false; clearTimeout(timer) }
  },[name,parent,id])
  const ready = !!name.trim() && preview && !error && !waiting && !wb.pending
  const start = () => {
    if(!ready) return
    busy(true)
    run(wb.open({name,parent:preview.parent,projectId:preview.id,makeDefault}).finally(()=>busy(false)))
  }
  const title = t('项目名称','Project name')
  return <div className="stack wb-new" onKeyDown={e=>{
    if(e.key==='Enter' && !e.nativeEvent.isComposing && e.target instanceof HTMLInputElement) start()
  }}>
    <label>{title}
      <input aria-label={title} autoFocus placeholder={title} disabled={waiting} value={name} onChange={e=>setName(e.target.value)}/>
    </label>
    <b>{t('项目位置','Project location')}</b>
    <Folder path={parent} placeholder={preview?.parent||t('使用默认项目目录','Default project folder')} change={change} disabled={waiting}/>
    <Toggle label={t('设为默认目录','Use as default folder')} note={t('只影响以后创建的项目。','Applies to future projects only.')} checked={makeDefault} change={remember}/>
    <div className="tip" role="status">
      <b>{t('将创建的工作副本','New working copy')}</b>
      {error ? <p className="error">{error}</p> : preview ? <>
        <PathText path={preview.path}/>
        <p>{t('可用空间','Free space')} · {size(preview.free)}</p>
        {preview.duplicate && <p>{t('已有同名项目。将创建独立目录，不会覆盖原文件。','A project has this name. A separate folder will be created and the original kept.')}</p>}
      </> : <p>{t('正在检查位置…','Checking location…')}</p>}
    </div>
    <div className="wb-actions">
      <B disabled={waiting} click={()=>wb.dialog()}>{t('取消','Cancel')}</B>
      <B primary disabled={!ready} click={start}>{t('新建空工程','Create empty project')}</B>
    </div>
  </div>
}

function Space({item}:{item:Location}) {
  return <>
    <PathText path={item.path}/>
    {item.online ?
      <span>{t('已用','Used')} {size(item.bytes)}　{t('磁盘可用','Disk free')} {size(item.free)} / {size(item.total)}</span> :
      <span className="error">{t('目录离线或不可用','Offline or inaccessible')}</span>}
  </>
}

function Destination({kind,info,label,cancel,finish}:{kind:Defaults|Move;info:Info;label:string;cancel:()=>void;finish:(path:string)=>void}){
  const moving = kind==='library'||kind==='project'
  const [path,choose] = useState(moving?'':info.defaults[kind]||'')
  const [plan,review] = useState<Plan>()
  const [busy,setBusy] = useState(false)
  const [error,fail] = useState('')
  const [project] = useState(wb.project?.id)
  const id = kind==='project'?project:undefined
  const dirty = wb.scene?.dirty
  const blocked = !!(wb.activeJobs.length||wb.streaming||wb.visible||wb.error||wb.writing||wb.pending||dirty)
  async function confirm(reset=false){
    if(busy) return
    setBusy(true)
    fail('')
    try {
      const parent=path
      if(!moving){
        await rpc('storage_defaults',{[kind]:reset?'':parent})
        finish('')
      } else if(!plan){
        review(await rpc<Plan>('storage_plan',{kind,id,parent}))
      } else {
        if(project!==wb.project?.id) throw t('项目已变化，请重新检查。','Project changed. Check again.')
        const result = await wb.moveStorage({kind,id,parent,token:plan.token})
        finish(result.path)
      }
    } catch(e) {
      review(undefined)
      fail(String(e))
    } finally {setBusy(false)}
  }
  return <div className="stack">
    <h3>{label}</h3>
    <div className="tip"><b>{t('当前位置','Current location')}</b><PathText path={plan?.from||info[kind].path}/></div>
    {!plan ? <>
      <p>{t('输入已存在的本地绝对路径，或选择一个文件夹。','Enter an existing local absolute path or browse for a folder.')}</p>
      <Folder path={path} change={choose} disabled={busy}/>
      {!moving&&info.defaults[kind]&&<B small disabled={busy} click={()=>run(confirm(true))}>{t('恢复默认位置','Restore default location')}</B>}
    </> : <>
      <div className="tip">
        <b>{t('迁移预演 · 目标位置','Migration preview · destination')}</b><PathText path={plan.to}/>
        <p>{plan.files} {t('个文件','files')} · {size(plan.bytes)}　{t('可用','Free')} {size(plan.free)}　{t('线程','Threads')} {plan.threads}</p>
        <b>{t('保留原位','Kept in place')}</b>
        {plan.retained.map((path,i)=><PathText key={i} path={path}/>)}
      </div>
      <p>{kind==='library'?t('备份资料库和项目索引。项目目录不变，完成后请重启显境。','Back up the library and index. Project locations stay unchanged. Restart after the move.'):
        t('校验工作副本和项目资料。原 Codex 工作目录继续用于已有会话。','Verify the working copy and project data. Existing conversations keep their original Codex directory.')}</p>
      <p>{t('确认将关闭当前项目，复制并验证文件。原目录保留供回退。','Confirm to close the current project, copy and verify files. Keep the source for rollback.')}</p>
      {blocked&&<div className="tip">
        <p>{t('请先保存项目、隐藏 Blender，等待写入和任务完成。','Save the project, hide Blender and wait for tasks and writes to finish.')}</p>
        {dirty&&<B small disabled={busy} click={()=>run(wb.save().then(()=>review(undefined)))}>{t('保存后重新检查','Save and check again')}</B>}
      </div>}
    </>}
    {busy&&<p role="status">{plan?t('正在迁移和校验，请勿退出…','Copying and verifying. Keep this window open…'):t('正在检查…','Checking…')}</p>}
    {error&&<p className="error" role="alert">{error}</p>}
    <div className="wb-actions">
      <B disabled={busy} click={plan?()=>review(undefined):cancel}>{plan?t('上一步','Back'):t('取消','Cancel')}</B>
      <B primary disabled={busy||!path.trim()||!!plan&&blocked} click={()=>run(confirm())}>
        {!moving?t('保存位置','Save location'):plan?t('确认迁移','Confirm move'):t('检查迁移方案','Check migration plan')}
      </B>
    </div>
  </div>
}

export function Storage({maintenance}:{maintenance:ReactNode}){
  const [info,show] = useState<Info>()
  const [error,fail] = useState('')
  const [rev,reload] = useState(0)
  const [editor,edit] = useState<Move|Defaults>()
  const [success,done] = useState<string>()
  const id = wb.project?.id
  const labels={
    projects:t('默认项目目录','Default project folder'),library:t('显境资料库','Enargeia library'),
    project:t('当前项目','Current project')+(wb.project?' · '+wb.project.name:''),
    render:t('渲染帧缓存','Render frame cache'),output:t('成品输出','Final output'),
  }
  useEffect(()=>{
    if(wb.migration!=='idle') return
    let current=true
    fail('')
    rpc<Info>('storage_info',{id}).then(res=>{if(current)show(res)}).catch(e=>{if(current)fail(String(e))})
    return ()=>{ current=false }
  },[id,rev])
  const refresh=()=>{show(undefined);reload(rev+1)}
  const finish=(path:string)=>{done(path);edit(undefined);refresh()}
  const result=success!==undefined&&<div className="tip" role="status">
    {success?<><b>{t('已迁移并校验。保留原目录。','Copied and verified. Source retained.')}</b><PathText path={success}/></>:t('已保存默认位置。','Default location saved.')}
  </div>
  if(wb.migration==='restart') return <>
    {result}
    <p>{t('资料库已切换。请退出并重新启动显境。','Library switched. Quit and restart Enargeia.')}</p>
    <B primary click={()=>run(wb.requestExit())}>{t('退出显境','Quit Enargeia')}</B>
  </>
  if(error) return <><p className="error">{error}</p><B click={refresh}>{t('重试','Retry')}</B></>
  if(!info) return <p role="status">{t('正在读取磁盘空间…','Reading disk space…')}</p>
  if(editor) return <Destination info={info} kind={editor} label={labels[editor]} cancel={()=>edit(undefined)} finish={finish}/>
  return <>
    <p>{t('更改默认位置只影响新项目和新任务。已有项目及任务保留原路径。','Changing defaults affects only new projects and jobs. Existing paths are kept.')}</p>
    {result}
    <div className="wb-group">
      {(['projects','library','project','render','output'] as const).map(kind=>{
        const moving=kind==='library'||kind==='project'
        const missing=kind==='project'&&!id
        return <Row key={kind} title={labels[kind]} note={missing?t('打开项目后查看或迁移。','Open a project to inspect or move it.'):
          <>{(kind==='render'||kind==='output')&&<p>{info[kind].custom?t('自定义','Custom'):t('跟随项目','Inside project')}</p>}<Space item={info[kind]}/></>}>
          <B disabled={missing} small click={()=>edit(kind)}>{moving?t('预览迁移','Preview move'):t('更改','Change')}</B>
        </Row>
      })}
      <Row title={t('项目内保存','Project contents')} note={t('工作副本、引用素材、恢复点和默认渲染文件。','Working copy, references, checkpoints and default renders.')}><I n="folder"/></Row>
      <Row title={t('资料库内保存','Library contents')} note={t('本地会话、草稿、项目索引和全局设置。','Local chats, drafts, project index and preferences.')}><I n="db"/></Row>
    </div>
    <div className="tip">
      <b>{t('Codex 自己的记录单独管理','Codex manages its own records')}</b>
      <p>{t('选择新盘符不会移动官方客户端的历史或登录配置。','Selecting another drive leaves Codex history and login settings in place.')}</p>
      {id&&<Space item={info.codex}/>}
    </div>
    {maintenance}
  </>
}
