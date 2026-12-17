import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { wb, rpc, run, t } from './core'
import { B, Drop } from './ui'

function agentState(present: boolean, signedIn: boolean) {
  if (!present) return t('未检测到', 'Not detected')
  return signedIn ? t('已登录', 'Signed in') : t('未登录', 'Signed out')
}

// These controls never navigate. First launch supplies the language and project
// steps outside this component. Settings retains its own sidebar and scroll area.
export function Connections({ wizard = false }: { wizard?: boolean }) {
  const setup = wb.setup
  const agent = wb.agent
  const [codecs, setCodecs] = useState<boolean>()
  const [busy, setBusy] = useState(false)
  const [expanded, setExpanded] = useState<boolean>()
  const toolsLocked = !!wb.project || wb.activeJobs.length > 0 || wb.streaming || wb.pending
  const checking = busy || wb.checking
  const available = !!setup

  useEffect(() => {
    if (!available) return
    let current = true
    setBusy(true)
    run(rpc<boolean>('codecs').then(ok => {
      if (current) setCodecs(ok)
    }).finally(() => { if (current) setBusy(false) }))
    if (!wb.agent) run(wb.checkAgent())
    return () => { current = false }
  }, [available])

  async function check(tool?: 'mcp' | 'encoder') {
    if (checking || wb.migration !== 'idle' || (tool && toolsLocked)) return
    setBusy(true)
    try {
      if (tool && !(await invoke<boolean>('choose_tool', { kind: tool }))) return
      await wb.detect()
      setCodecs(undefined)
      await Promise.all([
        rpc<boolean>('codecs').then(setCodecs),
        wb.checkAgent(),
      ])
    } finally {
      setBusy(false)
    }
  }

  async function select() {
    const path = await open({ filters: [{ name: 'Blender', extensions: ['exe'] }] })
    if (path) wb.preference({ blender: path })
  }

  if (!setup) return <p className="error">{t('请先重新载入显境。', 'Reload Enargeia before checking connections.')}</p>
  const blender = wb.prefs.blender || setup.blender
  const repair = expanded ?? (codecs === false || !!agent && ((!agent.loggedIn && !agent.claudeLoggedIn) || !agent.mcpInstalled))
  return (
    <>
      <h3>{wizard && '01　'}Blender</h3>
      <div className="tip">{blender || t('未检测到，请安装或手选 blender.exe', 'Choose an installed blender.exe')}</div>
      <div className="row flex-wrap gap-2">
        {setup.blenders?.length > 1 && (
          <Drop
            label={t('安装列表', 'Installations')}
            items={setup.blenders}
            choose={(i) => wb.preference({ blender: setup.blenders[i] })}
            value={setup.blenders.indexOf(blender)}
          />
        )}
        <B small click={() => run(select())}>{t('手动选择', 'Browse')}</B>
        <B small disabled={checking} click={() => run(wb.detect())}>{t('重新检测', 'Detect again')}</B>
        {wb.project && <small>{t('更改将在下次打开项目时生效。', 'Changes apply the next time you open a project.')}</small>}
      </div>
      <h3>{wizard && '02　'}{t('本机 Agent 与工具', 'Local agents and tools')}</h3>
      <div className="tip wb-tool-status" role="status" aria-busy={checking}>
        {agent && <>
          <div><b>Codex</b><span>{agent.version && agent.version + ' · '}{agentState(agent.installed, agent.loggedIn)}</span></div>
          <div><b>Claude Code</b><span>{agentState(agent.claude, agent.claudeLoggedIn)}</span></div>
          <div><b>MCP</b><span>{agent.mcpVersion} {agent.mcp ? t('已连接', 'Connected') :
            agent.mcpInstalled ? t('已安装', 'Installed') : t('未连接', 'Offline')}</span></div>
          {agent.error && <p className="error">Codex · {agent.error}</p>}
          {agent.mcpError && <p className="error">MCP · {agent.mcpError}</p>}
        </>}
        {!agent && <p>{wb.checking ? t('正在检测本机 Agent…', 'Checking local agents…') :
          t('暂未获取 Agent 状态，请重新检查。', 'Agent status unavailable. Check connections again.')}</p>}
        <div><b>FFmpeg · H.264</b><span>{codecs == null ? (busy ? '…' : t('未确认','Unknown')) :
          codecs ? t('可用', 'Available') : t('不可用', 'Unavailable')}</span></div>
      </div>
      <div className="row flex-wrap gap-2">
        <B small disabled={checking} click={() => run(check())}>
          {checking ? t('检测中…', 'Checking…') : t('检查连接', 'Check connections')}
        </B>
        <small>{t('检测不会调用模型。', 'Checking does not run a model.')}</small>
      </div>
      <details className="tip" open={repair}>
        <summary onClick={event => { event.preventDefault(); setExpanded(!repair) }}>
          {t('配置与修复', 'Setup and repair')}
        </summary>
        {toolsLocked && <p>{t('更换本机工具前，请保存并关闭项目，等待任务结束。', 'Save and close the project and finish active tasks before changing tools.')}</p>}
        <p>{t('按需登录 Codex（ChatGPT 账号）或 Claude Code，再检查连接。', 'Sign in to Codex with ChatGPT or to Claude Code, then check connections again.')}</p>
        <p>{t('在独立 Python 环境安装 mcp-for-blender 2.2.7，选择其中的 Scripts/python.exe。配套插件将自动校验。', 'Install mcp-for-blender 2.2.7 in a venv and choose Scripts/python.exe. The bundled add-on is verified automatically.')}</p>
        <p>{t('编码需同目录的 ffmpeg.exe、ffprobe.exe 与 libx264 支持。只选择可信的本机程序。', 'Select FFmpeg with libx264 and ffprobe in the same folder. Choose only trusted local programs.')}</p>
        <div className="row flex-wrap gap-2">
          <B small disabled={toolsLocked || checking} click={() => run(check('mcp'))}>{t('选择 MCP 环境', 'MCP environment')}</B>
          <B small disabled={toolsLocked || checking} click={() => run(check('encoder'))}>{t('选择 FFmpeg', 'Choose FFmpeg')}</B>
        </div>
      </details>
      {!wizard && <ProjectConnection/>}
    </>
  )
}

export function ProjectConnection() {
  if (!wb.project) return null
  return <div className="tip">
    {wb.project.path}
    <br />
    {wb.error || wb.scene?.instance}
    <br />
    <B small click={() => run(wb.refresh())}>{t('重试连接', 'Retry')}</B>
  </div>
}
