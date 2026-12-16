import type { ReactNode } from 'react'
import { Switch } from '@/components/liquid-glass/controls/Switch'
import { wb } from './core'
import { accentColor, resolvedTheme } from './theme'

export function Row({title,note,children}:{title:string;note?:ReactNode;children:ReactNode}) {
  return <div className="wb-row"><div><b>{title}</b>{note&&<div className="wb-note">{note}</div>}</div>{children}</div>
}
export function Toggle({label,note,checked,change}:{label:string;note?:string;checked:boolean;change:(checked:boolean)=>void}) {
  return <Row title={label} note={note}><Switch theme={resolvedTheme(wb.prefs)} color={accentColor(wb.prefs)} label={label} checked={checked} onChange={change}/></Row>
}
