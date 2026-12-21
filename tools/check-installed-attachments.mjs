// Windows opt-in test. Requires the installed executable, tauri-driver and a
// matching Edge driver. Uses only generated files. Never starts an Agent turn.
import assert from 'node:assert/strict'
import { createHash, randomBytes, randomUUID } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs'
import { basename, join, resolve } from 'node:path'
import { spawn } from 'node:child_process'
import { setTimeout as sleep } from 'node:timers/promises'
import { createServer } from 'node:net'

assert.equal(process.platform, 'win32')
const [exe, driver, edge] = process.argv.slice(2).map(p => realpathSync(p))
assert.equal(basename(exe).toLowerCase(), 'enargeia.exe')
assert.ok(driver && edge)
const run = randomUUID()
const root = resolve(process.env.LOCALAPPDATA, 'studio.enargeia.desktop', 'TestRuns', run)
assert.ok(!existsSync(root))
const dir = resolve('tmp', 'installed-' + run)
mkdirSync(dir, { recursive: true })
const folder = join(dir, 'boards')
const input = join(dir, 'sample.unknown')
const bytes = randomBytes(4096)
writeFileSync(input, bytes)
for (const sub of ['甲', '乙']) {
  mkdirSync(join(folder, sub), { recursive: true })
  writeFileSync(join(folder, sub, 'notes.txt'), 'Board ' + sub)
}
async function availablePort() {
  const socket = createServer()
  await new Promise((ok, fail) => socket.once('error', fail).listen(0, '127.0.0.1', ok))
  const { port } = socket.address()
  await new Promise(ok => socket.close(ok))
  return port
}
const port = await availablePort()
const service = spawn(driver, [
  '--port', String(port), '--native-port', String(await availablePort()), '--native-driver', edge,
], { windowsHide: true, env: { ...process.env, WEBVIEW2_USER_DATA_FOLDER: join(dir, 'webview') } })
let session = ''
async function request(path, body) {
  const res = await fetch('http://127.0.0.1:' + port + '/session' + session + path, {
    method: body ? 'POST' : 'DELETE',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
    signal: AbortSignal.timeout(60000),
  })
  const { value } = await res.json()
  if (!res.ok) throw Error(value.message)
  return value
}
const js = (script, ...args) => request('/execute/sync', { script, args })
async function rpc(action, args = {}) {
  return js("return window.__TAURI_INTERNALS__.invoke('workbench', {action:arguments[0], args:arguments[1]})", action, args)
}
async function until(condition) {
  const end = Date.now() + 45000
  while (Date.now() < end) {
    if (await condition()) return
    await sleep(120)
  }
  throw Error('Timed out waiting for the installed application')
}
try {
  await sleep(1500)
  assert.equal(service.exitCode, null)
  const response = await request('', { capabilities: { alwaysMatch: {
    'tauri:options': { application: exe, args: ['--test-library=' + run] },
  } } })
  assert.ok(response.sessionId)
  session = '/' + response.sessionId
  await until(() => js("return !!window.__TAURI_INTERNALS__ && !document.querySelector('#bw-intro') && !!document.querySelector('.composer textarea')"))
  assert.ok(existsSync(join(root, 'index.sqlite3')))
  const boot = await rpc('bootstrap')
  assert.equal(boot.testRun, run)
  assert.equal(boot.projects.length, 0)
  await js("document.querySelector('[role=dialog] button:is([aria-label=Close],[aria-label=关闭])')?.click()")
  await until(() => js("return !document.querySelector('[role=dialog]')"))
  // Enter through the app's drop listener. Test Explorer/OLE separately.
  await js("return window.__TAURI_INTERNALS__.invoke('plugin:event|emit_to',{target:{kind:'Window',label:'main'},event:'tauri://drag-drop',payload:{paths:arguments[0],position:{x:100,y:300}}})", [folder, input])
  await until(() => js("return document.querySelectorAll('.ref-card[data-reference-state=ready]').length === 2"))
  let chat, project
  await until(async () => {
    const { id, doc } = await rpc('chat_space')
    project = id
    chat = doc?.sessions?.find(c => c.id === doc.active)
    return chat?.assets?.length === 2
  })
  const scope = { project, session: chat.id }
  assert.equal(chat.history.length, 0)
  const group = chat.assets.find(a => a.name === 'boards')
  const file = chat.assets.find(a => a.name === 'sample.unknown')
  const key = { ...scope, refId: group.reference.refId }
  const { items } = await rpc('ref_list', key)
  assert.equal(items.length, 2)
  for (const sub of ['甲', '乙']) {
    const entry = items.find(x => x.name === sub + '/notes.txt')
    const doc = await rpc('ref_read', { ...key, member: entry.id, mode: 'text' })
    assert.equal(doc.text.trim(), 'Board ' + sub)
  }
  const raw = { ...scope, refId: file.reference.refId, mode: 'bytes', offset: 83, limit: 22 }
  const range = await rpc('ref_read', raw)
  assert.equal(range.hex.toLowerCase(), bytes.subarray(83, 105).toString('hex'))
  await assert.rejects(rpc('ref_read', { ...raw, session: randomUUID() }))
  await rpc('ref_revoke', raw)
  await assert.rejects(rpc('ref_read', raw))
  console.log('PASS', run, createHash('sha256').update(readFileSync(exe)).digest('hex'))
} finally {
  if (session) await request('').catch(() => {})
  service.kill()
}
