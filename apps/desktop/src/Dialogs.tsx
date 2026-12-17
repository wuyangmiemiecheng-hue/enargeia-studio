import { Connections, ProjectConnection } from './Connections'
import { AttachmentEditor } from './AttachmentEditor'
import { ChatDialog } from './Chat'
import { useState, useEffect } from 'react'
import { open, save } from '@tauri-apps/plugin-dialog'
import { GlassTabs } from '@/components/liquid-glass'
import {
  GlassDialog as Dialog,
  GlassDialogContent as Pane,
  GlassDialogTitle as Title,
} from '@/components/liquid-glass/glass-dialog'
import { Settings } from './Settings'
import { Updates } from './Updates'
import { NewProject, Storage, PathText, size } from './Storage'
import { B, IB } from './ui'
import { wb, t, run, rpc, render } from './core'
import { files, videoPath, preview, goTo, Thumb, comparisonLabel } from './assets'
import { shade, keys, names } from './Viewport'
import type { Dialog as Kind, Prefs } from './types'
function Language() {
  return (
    <GlassTabs
      aria-label="Language"
      value={wb.prefs.language}
      options={[
        { label: '简体中文', value: 'zh-CN' },
        { label: 'English', value: 'en' },
      ]}
      onValueChange={(language) => wb.preference({ language: language as Prefs['language'] })}
      highlightClassName="bg-blue-600"
    />
  )
}
function Setup() {
  const s = wb.setup
  const [retrying, retry] = useState(false)
  if (!s) return <>
    <p>{t('显境启动失败，请检查资料库位置后重试。','Enargeia startup failed. Check the library location and try again.')}</p>
    <B disabled={retrying} primary click={() => {
      retry(true)
      run(wb.bootstrap().finally(()=>retry(false)))
    }}>{t('重新载入','Reload')}</B>
  </>
  return (
    <>
      <Language />
      <Connections wizard />
      <h3>03　{t('选择工程', 'Choose project')}</h3>
      {!wb.project && (s?.unclean || s?.project?.unclean) ? (
        <p className="error">
          {t('上次退出异常，先核对最近项目与任务。', 'Unexpected exit. Review recent projects and queued tasks.')}
        </p>
      ) : null}
      <div className="row flex-wrap gap-2">
        <B primary click={() => wb.dialog('new')}>
          {t('新建项目', 'New project')}
        </B>
        <B click={() => run(wb.choose())}>{t('打开副本…', 'Import copy…')}</B>
        <B click={() => wb.dialog('recent')}>{t('最近项目', 'Recent')}</B>
        <B click={() => run(wb.open({ sample: true }))}>{t('验证样例', 'Try sample')}</B>
      </div>
      <ProjectConnection />
    </>
  )
}
function Maintenance() {
  type Cache = { files: number; bytes: number; render:number;recoverable:number;projects:number;output:number;history:number }
  const [info, show] = useState<string>()
  const [cache, measure] = useState<Cache>()
  const [busy, working] = useState(false)
  async function operation(action: 'preview' | 'export' | 'clear') {
    if (busy) return
    working(true)
    try {
      if (action === 'export') {
        if (!info) return
        const path = await save({
          defaultPath: 'enargeia-diagnostics.json',
          filters: [{ name: 'JSON', extensions: ['json'] }],
        })
        if (!path) return
        if (!path.toLowerCase().endsWith('.json')) throw t('请使用新的 JSON 文件名', 'Choose a new .json file')
        await rpc('export_diagnostics', { path })
        wb.note(t('诊断文件已保存', 'Diagnostics saved'))
        return
      }
      if (action === 'clear' && cache) {
        await rpc('clear_cache', { bytes: cache.bytes, files: cache.files })
        wb.note(t('旧会话缓存已清理', 'Old session cache cleared'))
      }
      show(JSON.stringify(await rpc('diagnostics'), null, 2))
      measure(await rpc<Cache>('cache'))
    } finally {
      working(false)
    }
  }
  return (
    <details>
      <summary>{t('诊断与缓存', 'Diagnostics & cache')}</summary>
      <div className="stack">
        <B disabled={busy} small click={() => run(operation('preview'))}>
          {t('预览诊断并检查缓存', 'Preview diagnostics and check cache')}
        </B>
        {info && (
          <>
            <pre className="tip">{info}</pre>
            <B small disabled={busy} click={() => run(operation('export'))}>
              {t('导出为新 JSON 文件', 'Export to a new JSON file')}
            </B>
          </>
        )}
        {cache && (
          <>
            <div className="tip">
              {t('旧会话缓存', 'Previous sessions')} · {cache.files} {t('项', 'files')} ·{' '}
              {cache.bytes.toLocaleString()} B<br />
              {t('渲染缓存','Render cache')} · {size(cache.render)}　{t('可续渲帧','Resumable frames')} · {size(cache.recoverable)}<br/>
              {t('项目','Projects')} · {size(cache.projects)}　{t('成品','Output')} · {size(cache.output)}　{t('历史','History')} · {size(cache.history)}<br/>
              {t(
                '仅清理旧会话缓存，保留工程、引用与有效渲染帧。',
                'Only old session cache is removed. Projects, references and valid frames are kept.',
              )}
            </div>
            <B small danger disabled={busy || !cache.files} click={() => run(operation('clear'))}>
              {t('仅清理旧会话缓存', 'Clear old sessions only')}
            </B>
          </>
        )}
      </div>
    </details>
  )
}
async function relocate(id: string) {
  const folder = await open({
    directory: true,
    title: t('选择移动后的项目目录', 'Select the relocated project folder'),
  })
  if (!folder) return
  await rpc('relocate', { id, folder })
  await wb.detect()
  wb.note(t('已核对并复制回原位置', 'Verified and copied back to original location'))
}
function Exit() {
  const busy = wb.streaming || (wb.exiting && wb.activeJobs.length > 0)
  return (
    <>
      <p>
        {busy
          ? t('请先停止当前任务并暂停渲染，确认停稳后再退出。', 'Stop tasks and pause renders before quitting.')
          : wb.error ||
            t(
              '当前工程可能有未保存的修改。聊天草稿单独保存。',
              'There may be unsaved Blender edits. Drafts are saved separately.',
            )}
      </p>
      {busy ? (
        <div className="row gap-3">
          {wb.streaming && (
            <B danger click={() => wb.stopAgent && run(wb.stopAgent())}>
              {t('停止', 'Stop')}
            </B>
          )}
          {wb.exiting &&
            wb.activeJobs.map((j) => (
              <B key={j.id} click={() => run(rpc('job', { id: j.id, command: 'pause' }))}>
                {t('暂停', 'Pause')} {j.name}
              </B>
            ))}
        </div>
      ) : (
        <div className="row gap-2">
          <B click={() => wb.dialog()}>{t('取消', 'Cancel')}</B>
          <B danger disabled={wb.pending} click={() => run(wb.proceed(true))}>
            {t('放弃修改', 'Discard')}
          </B>
          <B primary disabled={wb.pending || !!wb.error} click={() => run(wb.proceed(false))}>
            {t('保存并继续', 'Save & continue')}
          </B>
        </div>
      )}
    </>
  )
}
function Recovery() {
  type Checkpoint = { name: string; path: string; time: number }
  const [list, set] = useState<Checkpoint[]>()
  useEffect(() => {
    run(rpc<Checkpoint[]>('recoveries').then(set))
  }, [])
  return (
    <>
      <div className="tip">
        {t(
          '打开恢复点会新建独立工程副本。当前工程与历史版本都会保留。',
          'Open a checkpoint in a new project copy. Your original project and history remain unchanged.',
        )}
      </div>
      {list && !list.length ? t('暂无恢复点', 'No checkpoints') : null}
      {list?.map((a) => (
        <div className="row justify-between gap-2" key={a.path}>
          <div className="min-w-0">
            <div>{new Date(a.time).toLocaleString(wb.prefs.language)}</div>
            <small title={a.path}>{a.name}</small>
          </div>
          <B disabled={wb.pending} click={() => run(wb.open({ path: a.path }))}>
            {t('打开副本', 'Open copy')}
          </B>
        </div>
      ))}
    </>
  )
}
function Contents({ kind }: { kind: Kind }) {
  const [input, set] = useState(''),
    a = wb.attachment,
    s = wb.scene
  switch (kind) {
    case 'setup':
      return <Setup />
    case 'agent':
    case 'queue':
    case 'send':
    case 'chats':
      return <ChatDialog />
    case 'settings':
      return <Settings language={<Language />} storage={<Storage maintenance={<Maintenance/>}/>} updates={<Updates/>} />
    case 'exit':
      return <Exit />
    case 'new':
      return <NewProject />
    case 'recent':
      return (
        <>
          {!wb.setup?.projects.length && t('没有历史项目', 'No recent projects')}
          {wb.setup?.projects.map((p) => (
            <div className="row gap-2" key={p.id}>
              <div className="flex-1 min-w-0">
                <b>{p.name}</b>
                <PathText short path={p.path}/>
              </div>
              {p.missing ? (
                <div className="flex-1">
                  <small>
                    {t(
                      '校验所选文件夹并复制回原位置，保留所选文件夹。',
                      'Verify and copy to the original location. The selected folder stays intact.',
                    )}
                  </small>
                  <B small click={() => run(relocate(p.id))}>
                    {t('找回文件夹', 'Locate folder')}
                  </B>
                </div>
              ) : (
                <B small disabled={wb.pending} click={() => run(wb.open({ id: p.id }))}>
                  {t('打开', 'Open')}
                </B>
              )}
              {wb.project?.id !== p.id && (
                <IB
                  small
                  n="cross"
                  label={t('从最近项目移除', 'Forget project')}
                  onClick={() => run(rpc('forget', { id: p.id }).then(() => wb.detect()))}
                />
              )}
            </div>
          ))}
            {!!wb.setup?.unlisted?.length && (
              <details>
                <summary>{t('已移出列表的项目', 'Projects removed from Recents')} · {wb.setup.unlisted.length}</summary>
                <p className="sub">{t('恢复列表项会保留原会话、附件和任务。', 'Restore the listing with its original conversations, files and jobs.')}</p>
                {wb.setup.unlisted.map((p) => (
                  <div className="row gap-2" key={p.id}>
                    <div className="flex-1 min-w-0"><b>{p.name}</b><PathText short path={p.path}/></div>
                    <B small click={() => run(rpc('relist', { id: p.id }).then(() => wb.detect()))}>
                      {t('恢复到最近项目', 'Restore to Recents')}
                    </B>
                  </div>
              ))}
              </details>
            )}
        </>
      )
    case 'shade':
      return (
        <div className="directions">
          {names().map((v, i) => (
            <div className={'z' + i} key={v}>
              <B click={() => shade(i)}>
                {v}　{keys[i]}
              </B>
            </div>
          ))}
          <span>Z</span>
        </div>
      )
    case 'approve':
      return (
        <>
          <b>{wb.approval?.title}</b>
          <p>
            {t('核对下列操作，批准后将在工程副本执行。', 'Review the following changes to your project copy.')}
          </p>
          <pre className="tip">{JSON.stringify(wb.approval?.details, null, 2)}</pre>
          <div className="row gap-3">
            <B click={() => wb.dialog()}>{t('拒绝', 'Reject')}</B>
            <B
              primary
              click={() => {
                const a = wb.approval
                wb.approval = undefined
                wb.dialog()
                if (a) run(a.perform())
              }}
            >
              {t('本次允许', 'Allow once')}
            </B>
          </div>
        </>
      )
    case 'objects':
      return (
        <>
          <input
            value={input}
            onChange={(e) => set(e.target.value)}
            placeholder={t('筛选物体', 'Filter objects')}
          />
          {s?.objects
            .filter((o) => o.name.toLowerCase().includes(input.toLowerCase()))
            .map((o, i) => (
              <div key={i} className="row gap-2">
                <b>{o.name}</b>
                <small className="flex-1">
                  {o.type} {o.id}
                </small>
                <B
                  small
                  click={() =>
                    run(
                      rpc('select', { id: o.id, view: wb.activeView }).then(() => {
                        wb.dialog()
                        return wb.refresh()
                      }),
                    )
                  }
                >
                  {t('选择', 'Select')}
                </B>
              </div>
            ))}
        </>
      )
    case 'compare':
      return wb.comparison ? (
        <>
          {wb.comparison.map((v, i) => (
            <div key={i}>
              <small>
                {i ? 'B' : 'A'} · {comparisonLabel(wb.comparison![0], v)} · v{v.version}
              </small>
              <Thumb file={v} className="max-h-[29vh] rounded-xl" />
            </div>
          ))}
        </>
      ) : (
        t('缺少同一构图的两次留图。', 'No matching captures available.')
      )
    case 'ref':
      return a ? <AttachmentEditor a={a} /> : null
    case 'recoveries':
      return <Recovery />
    case 'video':
      return (
        <>
          <small>{videoPath}</small>
          <label>
            {t('抽帧时间（秒）', 'Time (seconds)')}{' '}
            <input type="number" min="0" step=".01" value={input} onChange={(e) => set(e.target.value)} />
          </label>
          <B
            primary
            disabled={Number(input) < 0}
            click={() => {
              wb.dialog()
              run(files([videoPath], Number(input)))
            }}
          >
            {t('抽取并预览', 'Extract frame')}
          </B>
        </>
      )
  }
}
export function Dialogs() {
  const k = wb.modal
  const titles: Record<Kind, string> = {
    '': '',
    setup: t('首次连接', 'Set up connections'),
    settings: t('显示与操作', 'Display & controls'),
    agent: t('本机 Agent', 'Local agent'),
    chats: t('会话历史', 'Chat history'),
    compare: t('同帧对比', 'Compare frame'),
    ref: t('引用预览', 'Attachment'),
    shade: t('视口着色', 'Shading'),
    new: t('新建项目', 'New project'),
    approve: t('审批', 'Review changes'),
    exit: t('离开工程', 'Leave project'),
    queue: t('任务队列', 'Task queue'),
    poses: t('机位记录', 'Poses'),
    video: t('参考视频', 'Reference video'),
    recoveries: t('恢复点', 'Recovery points'),
    recent: t('最近项目', 'Recent projects'),
    objects: t('对象列表', 'Objects'),
    camera: t('摄影机', 'Camera'),
    send: t('发送给 Agent', 'Send to agent'),
  }
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (!e.isComposing && k === 'shade' && keys.includes(e.key)) shade(keys.indexOf(e.key))
    }
    document.addEventListener('keydown', key)
    return () => document.removeEventListener('keydown', key)
  }, [k])
  return (
    <Dialog
      open={!!k}
      onOpenChange={(open) => {
        if (!open) wb.dialog()
      }}
    >
      <Pane
        blur={wb.prefs.glass===false ? 0 : undefined}
        tint={wb.prefs.glass===false ? 1 : undefined}
        className={
          k === 'settings' ? 'wb-settings-pane !max-w-none' :
          k === 'ref' || k === 'compare' ? '!w-[min(800px,90vw)] !max-w-none' : '!w-[min(550px,90vw)] !max-w-none'
        }
      >
        <div className="row justify-between gap-3 wb-dialog-head">
          {k==='settings'&&<img width={30} height={30} alt="" src="/workbench.svg"/>}
          <Title className="flex-1">{titles[k]}</Title>
          {k==='settings'&&<B primary small disabled={wb.migration!=='idle'} click={()=>wb.dialog('new')}>{t('新建项目','New project')}</B>}
          <IB small n="cross" label={t('关闭', 'Close')} disabled={wb.migration!=='idle'} onClick={() => wb.dialog()} />
        </div>
        <div className="settings">
          <Contents key={k} kind={k} />
          {wb.notice && (
            <div role="status" className="error">
              {wb.notice}
            </div>
          )}
        </div>
      </Pane>
    </Dialog>
  )
}
