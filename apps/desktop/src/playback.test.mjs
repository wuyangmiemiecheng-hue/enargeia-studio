import { it, afterEach, expect, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { wb, blank } from './core'
import { subscribeView } from './playback'

vi.mock('@tauri-apps/api/core', async original => ({ ...await original(), invoke: vi.fn() }))
const enc = new TextEncoder()
const queue = [], shown = [], off = []
function surface(t, frame, view, generation) {
  const packet = new Uint8Array(652)
  new Uint32Array(packet.buffer,0,4).set([generation,1,1,frame])
  const put = (at,value) => packet.set(enc.encode(value),at)
  put(16,'WB03')
  new DataView(packet.buffer).setUint32(20,t.version,true)
  put(24,t.instance); put(72,t.camera); put(328,view)
  new Uint32Array(packet.buffer,336,2).set([t.epoch,t.request])
  put(344,t.project);put(392,t.cameraId)
  packet[648]=frame
  return packet
}
function reply({frame,ticket},wrong={}) {
  const gen=ticket.request*2
  const parts=[
    enc.encode(JSON.stringify({frame,ticket,generation:gen,pose:{camera:ticket.camera,lens:frame+1}})),
    ...(ticket.mode==='dual'?[surface(ticket,frame,'scene',gen+1)]:[]),
    surface({...ticket,...wrong},frame,'camera',gen+2),
  ]
  const buf=new Uint8Array(parts.reduce((n,p)=>n+p.length+4,0))
  let offset=0
  for(const p of parts){
    new DataView(buf.buffer).setUint32(offset,p.length,true)
    buf.set(p,offset+4)
    offset+=4+p.length
  }
  return buf.buffer
}
function setup(dual=true) {
  wb.doc=blank(); wb.doc.page=dual?'animation':'camera'
  wb.mode=wb.viewMode;wb.project={id:'111'}
  wb.scene={instance:'abc',version:9,camera:'Shot.01',cameraId:'cam',frame:1,start:1,end:120,fps:24}
  wb.playing=true
  for(const view of dual?['scene','camera']:['camera']){
    let gen=0
    off.push(subscribeView(view,{generation:()=>gen,paint:image=>{
      shown.push([view,image.frame,image.data[0]])
      gen=image.gen
    }}))
  }
  invoke.mockImplementation((name,args)=>{
    if(name==='present')return new Promise((resolve,reject)=>queue.push({resolve,reject,args}))
    if(args.action==='state')return Promise.resolve({...wb.scene})
    return Promise.resolve({})
  })
}
async function finish(wrong) {
  const q=queue.shift()
  q.resolve(reply(q.args,wrong))
  await new Promise(done=>setTimeout(done,0))
}
afterEach(()=>{
  wb.clearProject()
  while(off.length)off.pop()()
  queue.length=shown.length=0
  vi.clearAllMocks()
})
it('presents 24 late evaluations with both real packet headers, never advances the UI ahead of pixels',async()=>{
  setup()
  wb.seek(2,true)
  for(let f=3; f<=26; f++){
    wb.seek(f,true)
    expect(queue).toHaveLength(1)
    await finish()
    expect(shown.slice(-2)).toEqual([['scene',f-1,f-1],['camera',f-1,f-1]])
    expect(wb.scene.frame).toBe(f-1)
    expect(wb.scene.lens).toBe(f)
  }
  expect(shown).toHaveLength(48)
  wb.pause()
  await finish()
  expect(queue[0].args.frame).toBe(25)
  await finish()
  await wb.align()
  expect(wb.scene.frame).toBe(25)
})
it('merges 10000 targets, rejects cancelled drag replies, and never waits for an inactive canvas',async()=>{
  setup(false)
  wb.seek(2,true)
  for(let n=0;n<10000;n++)wb.seek(3+n%90,true)
  expect(queue).toHaveLength(1)
  wb.seek(60);wb.seek(64)
  await finish()
  expect(shown).toHaveLength(0)
  expect(queue[0].args.frame).toBe(64)
  await finish()
  expect(shown).toEqual([['camera',64,64]])
})
it.each([{cameraId:'other'},{instance:'late'},{version:99},{camera:'B'},{epoch:0},{request:0},{project:'222'}])('rejects whole pair for stale right half %j',async(wrong)=>{
  setup()
  wb.seek(55)
  await finish(wrong)
  expect(shown).toHaveLength(0)
  expect(wb.stall).toMatch(/binding/)
  await expect(wb.readCapture('camera')).rejects.toBeTruthy()
  wb.seek(55);await finish()
  expect(wb.scene.frame).toBe(55)
})
it('does not paint a late reply after closing the project',async()=>{
  setup()
  wb.seek(48)
  wb.clearProject()
  await finish()
  expect(shown).toHaveLength(0)
})


it('preserves the last and first frame even when a partial start misses a deadline',async()=>{
  setup()
  wb.playing=false
  wb.scene.frame=118
  wb.doc.loop=true
  wb.prefs.playbackMode='smooth'
  wb.toggle()
  wb.stream.origin-=180
  await finish()
  expect(queue[0].args.frame).toBe(120)
  const prior=queue[0].args.ticket.epoch
  await finish()
  await vi.waitFor(()=>expect(queue[0]?.args.frame).toBe(1))
  expect(queue[0].args.ticket.epoch).toBeGreaterThan(prior)
  await finish()
  await vi.waitFor(()=>expect(queue.length).toBe(1))
  expect(shown.filter(([v])=>v==='camera').map(([,f])=>f)).toEqual([118,120,1])
  wb.pause()
  await finish()
  await finish()
  await wb.align()
})
it('retries one lost buffer with a new request, never loops on a dead link',async()=>{
  setup()
  wb.playing=false
  wb.toggle()
  const first=queue.shift()
  first.reject(Error('Timed out waiting for matching views'))
  await vi.waitFor(()=>expect(queue.length).toBe(1))
  const next=queue.shift()
  expect(next.args.ticket.request).toBeGreaterThan(first.args.ticket.request)
  expect(next.args.frame).toBe(first.args.frame)
  next.reject(Error('Timed out waiting for matching views'))
  await vi.waitFor(()=>expect(wb.playing).toBe(false))
  expect(shown).toHaveLength(0)
  expect(queue.length).toBe(0)
})
