import { beforeEach, afterEach, vi, expect, it } from 'vitest'
import { act, cleanup, fireEvent, render, waitFor, within } from '@testing-library/react'
import { invoke } from '@tauri-apps/api/core'
import { wb, useWorkbench, blank } from './core'
import { Settings } from './Settings'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
vi.mock('@tauri-apps/api/app', () => ({ getVersion: async () => 'test-build' }))
const call = vi.mocked(invoke)
function Preferences() {
  useWorkbench()
  return <Settings language={null} storage={<input aria-label="Folder draft"/>} updates={null}/>
}

beforeEach(() => {
  vi.stubGlobal('matchMedia', vi.fn().mockReturnValue({ matches: false }))
  wb.prefs = { language: 'en', permission: 'ask' }
  wb.setup = { blender: 'D:/Blender/blender.exe', blenders: [], ffmpeg: true,
    projects: [], project: null, prefs: wb.prefs, visible: false }
  wb.modal = 'settings'
  call.mockReset()
  call.mockImplementation(async (_cmd, args) => {
    switch ((args as {action:string}).action) {
      case 'codecs': return true
      case 'agent_status': return { installed: false, loggedIn: false, claude: true, claudeLoggedIn: true, mcpInstalled: true }
      case 'bootstrap': return wb.setup
      default: return null
    }
  })
})
afterEach(() => {
  cleanup()
  wb.setup = undefined
  wb.modal = ''
  wb.agent = undefined
  wb.project = undefined
  wb.checking = false
  wb.migration = 'idle'
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

it.each(['en','zh-CN'] as const)('keeps connections in Settings and preserves edits in %s', async language => {
  wb.prefs.language = language
  const zh = language === 'zh-CN'
  const ui = render(<Preferences/>)
  const nav = within(ui.getByRole('navigation'))
  const choose = (name:string) => fireEvent.click(nav.getByRole('button',{name}))
  const connections = zh ? '连接设置' : 'Connections'
  const storage = zh ? '项目与存储' : 'Projects & storage'
  const repair = zh ? '配置与修复' : 'Setup and repair'
  const agentChecks = () => call.mock.calls.filter(([,args]) => (args as {action:string}).action === 'agent_status')
  expect(agentChecks()).toHaveLength(0)
  choose(storage)
  fireEvent.change(ui.getByRole('textbox'), {target: {value: 'E:/New Folder'}})
  choose(connections)
  expect(wb.modal).toBe('settings')
  expect(ui.getAllByRole('region')).toHaveLength(1)
  expect(ui.queryByRole('textbox')).toBeNull()
  expect(nav.getByRole('button',{name:connections}).getAttribute('aria-current')).toBe('page')
  const panel = ui.getByRole('region',{name:connections})
  expect(await within(panel).findByText('Claude Code')).toBeTruthy()
  expect(within(panel).getByText(zh ? '已登录' : 'Signed in')).toBeTruthy()
  expect(within(panel).getByText(zh ? '未检测到' : 'Not detected')).toBeTruthy()
  const details = ui.getByText(repair).closest('details')!
  expect(details.open).toBe(false)
  fireEvent.click(ui.getByText(repair))
  expect(details.open).toBe(true)
  choose(zh ? '关于' : 'About')
  choose(zh ? '播放' : 'Playback')
  choose(zh ? '外观' : 'Appearance')
  choose(storage)
  expect((ui.getByRole('textbox') as HTMLInputElement).value).toBe('E:/New Folder')
  choose(connections)
  expect(ui.getByRole('region',{name:connections})).toBe(panel)
  expect(details.open).toBe(true)
  expect(agentChecks()).toHaveLength(1)
  expect(wb.modal).toBe('settings')
})

it('keeps an in-flight connection check alive and blocks tool changes in an open project', async () => {
  wb.project = {id:'p',path:'D:/Work/Shot.blend',name:'Shot',doc:blank()}
  let finish!: (value:unknown)=>void
  const status = new Promise(resolve => { finish = resolve })
  call.mockImplementation(async (_cmd, args) => {
    switch ((args as {action:string}).action) {
      case 'agent_status': return status
      case 'codecs': return true
      default: return null
    }
  })
  const ui = render(<Preferences/>)
  const choose = (name:string) => fireEvent.click(ui.getByRole('button',{name}))
  choose('Connections')
  expect(wb.checking).toBe(true)
  choose('Playback')
  await act(async () => finish({installed: true, loggedIn: true, claude: false, claudeLoggedIn:false, mcpInstalled:false}))
  choose('Connections')
  await waitFor(() => expect(wb.checking).toBe(false))
  expect((ui.getByRole('button',{name:'MCP environment'}) as HTMLButtonElement).disabled).toBe(true)
  expect((ui.getByRole('button',{name:'Choose FFmpeg'}) as HTMLButtonElement).disabled).toBe(true)
  wb.migration = 'moving'
  ui.rerender(<Preferences/>)
  expect((ui.getByRole('button',{name:'About'}) as HTMLButtonElement).disabled).toBe(true)
})

it('joins pending checks and ignores responses belonging to a previous project', async () => {
  let finish!: (result: unknown) => void
  const first = new Promise(resolve => { finish = resolve })
  call.mockReturnValueOnce(first).mockResolvedValueOnce({ mcp: true, version: 'current' })
  const initial = wb.checkAgent()
  const joined = wb.checkAgent()
  expect(call).toHaveBeenCalledTimes(1)
  wb.project = { id:'new', path:'D:/Work/Shot.blend', name:'Shot', doc:blank() }
  await wb.checkAgent()
  finish({ mcp: false, version: 'previous' })
  await Promise.all([initial, joined])
  expect(call).toHaveBeenCalledTimes(2)
  expect(wb.agent?.version).toBe('current')
  expect(wb.agent?.mcp).toBe(true)
  expect(wb.checking).toBe(false)
})

it('reports missing configured Blender paths without silently switching installations', async () => {
  const blender = 'D:/Removed/blender.exe'
  wb.prefs.blender = blender
  Object.assign(wb.setup!, { blenderMissing: true })
  const ui = render(<Preferences/>)
  fireEvent.click(ui.getByRole('button', {name: 'Connections'}))
  expect(await ui.findByText(/selected Blender executable is missing/i)).toBeTruthy()
  expect(wb.prefs.blender).toBe(blender)
  fireEvent.click(ui.getByRole('button', {name: 'Use detected Blender'}))
  await waitFor(() => expect(wb.prefs.blender).toBeFalsy())
  expect(ui.queryByText(/selected Blender executable is missing/i)).toBeNull()
})

it('keeps failed discovery local and prevents concurrent retries while changing tabs', async () => {
  let retry = false
  let finish!: (result: unknown) => void
  const attempt = new Promise(resolve => { finish = resolve })
  call.mockImplementation(async (_cmd, args) => {
    switch ((args as {action:string}).action) {
      case 'agent_status': return {installed: true, loggedIn: false}
      case 'bootstrap': return attempt
      case 'codecs': {
        if (!retry) throw Error('private diagnostic')
        return true
      }
      default: return null
    }
  })
  const ui = render(<Preferences/>)
  const choose = (name: string) => fireEvent.click(ui.getByRole('button', {name}))
  choose('Connections')
  const panel = ui.getByRole('region', {name:'Connections'})
  expect(await within(panel).findByRole('alert')).toBeTruthy()
  expect(wb.notice).not.toContain('private diagnostic')
  retry = true
  choose('Detect again')
  choose('About')
  expect(ui.queryByRole('alert')).toBeNull()
  choose('Connections')
  expect((ui.getByRole('button', {name:'Detect again'}) as HTMLButtonElement).disabled).toBe(true)
  await act(async () => finish(wb.setup))
  choose('Check connections')
  await waitFor(() => expect(within(panel).queryByRole('alert')).toBeNull())
  expect(within(panel).getByText('Available')).toBeTruthy()
  expect(call.mock.calls.filter(([,args]) => (args as {action:string}).action === 'bootstrap')).toHaveLength(2)
})

it('keeps external tool diagnostics private while showing recovery steps', async () => {
  call.mockImplementation(async (_cmd, args) => {
    if ((args as {action:string}).action === 'agent_status') return {
      installed: true, loggedIn: false, error: 'private login diagnostic',
      mcpInstalled: true, mcpError: 'private bridge diagnostic',
    }
    return null
  })
  const ui = render(<Preferences/>)
  fireEvent.click(ui.getByRole('button', {name: 'Connections'}))
  expect(await ui.findByText(/Check the Codex client/)).toBeTruthy()
  expect(ui.getByText(/Check the MCP environment/)).toBeTruthy()
  expect(ui.container.textContent).not.toContain('private')
})
