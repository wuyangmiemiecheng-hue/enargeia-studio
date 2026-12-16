import fs from 'node:fs'
import {createHash} from 'node:crypto'
import assert from 'node:assert/strict'
const files=JSON.parse(fs.readFileSync('upstream-hashes.json','utf8'))
for(const [p,id] of Object.entries(files)) {
 const v=fs.readFileSync(p)
 const actual=createHash('sha1').update('blob '+v.length+'\0').update(v).digest('hex')
 assert.equal(actual,id,p)
}
console.log('Liquid Glass upstream files verified:',Object.keys(files).length)
