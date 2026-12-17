import { useEffect, useRef, useState } from 'react'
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

  const probing = useRef(false)
  const [probeFailed, setProbeFailed] = useState(false)
  const [detectFailed, setDetectFailed] = useState(false)
  const [toolFailed, setToolFailed] = useState(false)
  const [invalidBlender, setInvalidBlender] = useState(false)

  useEffect(() => {
    if (available) run(check('initial'))
  }, [available])

  async function check(mode: 'initial' | 'blender' | 'all' | 'mcp' | 'encoder') {
    const tool = mode === 'mcp' || mode === 'encoder'
    if (probing.current || wb.migration !== 'idle' || (tool && toolsLocked)) return
    probing.current = true
    setBusy(true)
    try {
      if (tool) {
        setToolFailed(false)
        try {
          if (!(await invoke<boolean>('choose_tool', { kind: mode }))) return
        } catch {
          setToolFailed(true)
          return
        }
      }
      // Keep errors inside Connections even when its panel is hidden. Wait
      // for all probes so a failed check cannot overlap a retry.
      if (mode !== 'initial') {
        try {
          await wb.detect()
          setDetectFailed(false)
        } catch {
          setDetectFailed(true)
        }
      }
      if (mode === 'blender' || wb.migration !== 'idle') return
      const [codec, status] = await Promise.allSettled([
        rpc<boolean>('codecs'),
        mode === 'initial' && wb.agent ? undefined : wb.checkAgent(),
      ])
      setCodecs(codec.status === 'fulfilled' ? codec.value : undefined)
      setProbeFailed(codec.status === 'rejected' || status.status === 'rejected')
    } finally {
      probing.current = false
      setBusy(false)
    }
  }

  async function select() {
    const path = await open({ filters: [{ name: 'Blender', extensions: ['exe'] }] })
    if (!path) return
    if (!/(?:^|[\\/])blender\.exe$/i.test(path)) {
      setInvalidBlender(true)
      return
    }
    setInvalidBlender(false)
    wb.preference({ blender: path })
  }

  if (!setup) return <p className="error">{t('请先重新载入显境。', 'Reload Enargeia before checking connections.')}</p>
  const blender = wb.prefs.blender || setup.blender
  const missing = wb.prefs.blender && wb.prefs.blender === setup.prefs?.blender && setup.blenderMissing
  const repair = expanded ?? (codecs === false || !!agent && ((!agent.loggedIn && !agent.claudeLoggedIn) || !agent.mcpInstalled || !!agent.error || !!agent.mcpError))
  return (
    <>
      <h3>{wizard && '01　'}Blender</h3>
      <div className="tip">{blender || t('未检测到，请安装或手选 blender.exe', 'Choose an installed blender.exe')}</div>
      {missing && <p role="alert" className="error">
        {t('所选 Blender 程序不存在，请重新选择。', 'The selected Blender executable is missing. Choose another installation.')}
      </p>}
      {invalidBlender && <p role="alert" className="error">
        {t('请从已安装的 Blender 文件夹中选择 blender.exe。', 'Select blender.exe from your Blender installation folder.')}
      </p>}
      {detectFailed && <p role="alert" className="error">
        {t('未能检测本机安装，请重新检测。', 'Could not scan local installations. Try detecting again.')}
      </p>}
      <div className="row flex-wrap gap-2">
        {setup.blenders?.length > 1 && (
          <Drop
            label={t('安装列表', 'Installations')}
            items={setup.blenders}
            choose={(i) => { setInvalidBlender(false); wb.preference({ blender: setup.blenders[i] }) }}
            value={setup.blenders.indexOf(blender)}
          />
        )}
        <B small click={() => run(select())}>{t('手动选择', 'Browse')}</B>
        {missing && setup.blender && <B small disabled={checking} click={() => { setInvalidBlender(false); wb.preference({ blender: '' }) }}>
          {t('使用检测到的 Blender', 'Use detected Blender')}
        </B>}
        <B small disabled={checking} click={() => run(check('blender'))}>{t('重新检测', 'Detect again')}</B>
        {wb.project && <small>{t('更改将在下次打开项目时生效。', 'Changes apply the next time you open a project.')}</small>}
      </div>
      <h3>{wizard && '02　'}{t('本机 Agent 与工具', 'Local agents and tools')}</h3>
      <div className="tip wb-tool-status" role="status" aria-busy={checking}>
        {agent && <>
          <div><b>Codex</b><span>{agent.version && agent.version + ' · '}{agentState(agent.installed, agent.loggedIn)}</span></div>
          <div><b>Claude Code</b><span>{agentState(agent.claude, agent.claudeLoggedIn)}</span></div>
          <div><b>MCP</b><span>{agent.mcpVersion} {agent.mcp ? t('已连接', 'Connected') :
            agent.mcpInstalled ? t('已安装', 'Installed') : t('未连接', 'Offline')}</span></div>
          {/* CLI failures can include local paths or credentials. Keep the suggested action here. */}
          {agent.error && <p className="error">
            {t('请检查 Codex 客户端和 ChatGPT 登录，再重试。', 'Check the Codex client and ChatGPT sign-in, then retry.')}
          </p>}
          {agent.mcpError && <p className="error">
            {t('请检查 MCP 环境和 Blender 连接，再重试。', 'Check the MCP environment and Blender connection, then retry.')}
          </p>}
        </>}
        {!agent && <p>{wb.checking ? t('正在检测本机 Agent…', 'Checking local agents…') :
          t('暂未获取 Agent 状态，请重新检查。', 'Agent status unavailable. Check connections again.')}</p>}
        <div><b>FFmpeg · H.264</b><span>{codecs == null ? (busy ? '…' : t('未确认','Unknown')) :
          codecs ? t('可用', 'Available') : t('不可用', 'Unavailable')}</span></div>
      </div>
      <div className="row flex-wrap gap-2">
        <B small disabled={checking} click={() => run(check('all'))}>
          {checking ? t('检测中…', 'Checking…') : t('检查连接', 'Check connections')}
        </B>
        <small>{t('检测不会调用模型。', 'Checking does not run a model.')}</small>
      </div>
      {probeFailed && <p role="alert" className="error">
        {t('部分工具检测失败，请重新检查连接。', 'Some tools could not be checked. Check connections again.')}
      </p>}
      <details className="tip" open={repair}>
        <summary onClick={event => { event.preventDefault(); setExpanded(!repair) }}>
          {t('配置与修复', 'Setup and repair')}
        </summary>
        {toolFailed && <p role="alert" className="error">
          {t('无法使用所选程序，请按下方说明检查环境后重试。', 'Cannot use the selected executable. Check the requirements below and try again.')}
        </p>}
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
