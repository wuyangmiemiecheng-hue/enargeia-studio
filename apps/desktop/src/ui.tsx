import { GlassButton as Btn } from '@/components/liquid-glass'
import {
  GlassDropdownMenu as Menu,
  GlassDropdownMenuContent as MenuBody,
  GlassDropdownMenuItem as Item,
  GlassDropdownMenuTrigger as Trigger,
} from '@/components/liquid-glass/glass-dropdown-menu'
const paths = {
  info: 'M12 11v6M12 7v.1 M22 12a10 10 0 1 0-20 0 10 10 0 1 0 20 0',
  play: 'M4 5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2ZM10 8l6 4-6 4Z',
  dark: 'M20.5 14.2A9 9 0 0 1 9.8 3.5a9 9 0 1 0 10.7 10.7Z',
  link: 'M13 4h7v7m0-7L10 14M9 5H5a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h13a1 1 0 0 0 1-1v-4',
  db: 'M4 6C4 1 20 1 20 6V18C20 23 4 23 4 18ZM4 6C4 11 20 11 20 6M4 12C4 17 20 17 20 12',
  mark: 'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0M7 3.34 12 12h10M2 12h5l5 8.66m0-17.32L7 12m5 0 5 8.66M17 3.34 12 12',
  box: 'm12 2 9 5v10l-9 5-9-5V7l9-5ZM3 7l9 5 9-5m-9 5v10',
  cam: 'M3 6h12v12H3z M15 10l6-4v12l-6-4z',
  film: 'M2 10h20v10H2z M2 10 1 5l20-4 1 5-20 4ZM6 4l4 4m3-6 4 4',
  output: 'M5 12v8h14v-8M12 15V2m-5 5 5-5 5 5',
  folder: 'M3 5h7l2 3h9v12H3z',
  down: 'm6 9 6 6 6-6',
  right: 'm9 5 7 7-7 7',
  up: 'M12 20V4m-7 7 7-7 7 7',
  setup:
    'M3 6h3m4 0h11m-18 12h11m4 0h3M6 6a2 2 0 1 1 4 0 2 2 0 0 1-4 0Zm8 12a2 2 0 1 1 4 0 2 2 0 1 1-4 0ZM3 12h8m4 0h6m-10 0a2 2 0 1 1 4 0 2 2 0 1 1-4 0Z',
  chat: 'M3 4h18v13H9l-6 4zM8 9h8m-8 4h5',
  collapse: 'M2 4h20v16H2z M9 4v16m8-11-3 3 3 3',
  plus: 'M4 12h16M12 4v16',
  lock: 'M5 10h14v11H5z M8 10V7a4 4 0 1 1 8 0v3m-4 4v3',
  cross: 'm6 6 12 12M6 18 18 6',
  panels: 'M3 4h18v16H3z M12 4v16',
  compare: 'M4 8h16m-4-4 4 4-4 4M20 16H4m4 4-4-4 4-4',
  frame: 'M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6m5-3h8',
  select: 'M3 3h5m4 0h3m4 0h2v2M3 8v3m0 4v5h5M12 11l10 4-4 2-2 5-4-11Z',
  grid: 'M3 3h18v18H3z M9 3v18m6-18v18M3 9h18M3 15h18',
  eye: 'M2 12Q12-4 22 12 12 28 2 12Zm7 0a3 3 0 1 0 6 0 3 3 0 0 0-6 0Z',
  move: 'M2 12h20m-10-10v20M5 9l-3 3 3 3m4-10 3-3 3 3m4 4 3 3-3 3M9 19l3 3 3-3',
  del: 'M3 6h18m-15 0 1 15h10l1-15M9 6V3h6v3m-5 4v7m4-7v7',
  undo: 'M9 4 3 10l6 6M3 10h12a6 6 0 0 1 0 12',
  pick: 'M4 3 20 10l-7 2 5 6-2 2-6-5-2 6z',
  check: 'm4 12 5 5L20 6',
  stop: 'M6 6h12v12H6z',
  shade: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 3v18m3-16v14m3-12v10',
  glass: 'M4 9h16l-3-5H7L4 9Zm0 0 8 12 8-12M9 9l3 12 3-12-3-5-3 5',
  orbit: 'M19 4C14 1 9 5 5 9S0 19 4 21c5 2 10-2 14-6s6-9 1-11Z M12 8a4 4 0 1 0 .01 0',
}
export type Glyph = keyof typeof paths
export const I = ({ n }: { n: Glyph }) => (
  <svg
    viewBox="0 0 24 24"
    width="17"
    height="17"
    strokeWidth="1.8"
    stroke="currentColor"
    fill="none"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
  >
    <path d={paths[n]} />
  </svg>
)
export const blue = 'bg-blue-600 text-white'
export const slate = 'bg-[#363c46] text-white'
export const red = 'bg-rose-600 text-white'
export function IB({
  n,
  onClick,
  label,
  small = false,
  active = false,
  disabled = false,
}: {
  n: Glyph
  onClick: () => void
  label: string
  small?: boolean
  active?: boolean
  disabled?: boolean
}) {
  return (
    <Btn
      aria-label={label}
      title={label}
      onClick={onClick}
      disabled={disabled}
      size={small ? 'sm' : 'md'}
      material="tinted"
      className={(small ? 'w-8 !px-0 ' : 'w-10 !px-0 ') + (active ? blue : slate)}
      icon={<I n={n} />}
    />
  )
}
export function Drop({
  n,
  label,
  items,
  choose,
  align = 'end',
  value = -1,
}: {
  n?: Glyph
  label: string
  items: string[]
  choose: (i: number) => void
  align?: 'start' | 'end'
  value?: number
}) {
  return (
    <Menu>
      <Trigger>
        {n && <I n={n} />}
        {label}
        <I n="down" />
      </Trigger>
      <MenuBody align={align}>
        {items.map((s, i) => (
          <Item key={s} onSelect={() => choose(i)}>
            {s}
            {i === value && <I n="check" />}
          </Item>
        ))}
      </MenuBody>
    </Menu>
  )
}
export const F = (n: number) => 'F' + String(n).padStart(3, '0')
export const clamp = (n: number, a: number, b: number) => Math.max(a, Math.min(b, n))

import type { ReactNode } from 'react'
export function B({
  children,
  click,
  primary = false,
  danger = false,
  disabled = false,
  small = false,
  title,
}: {
  children: ReactNode
  click: () => unknown
  primary?: boolean
  danger?: boolean
  disabled?: boolean
  small?: boolean
  title?: string
}) {
  return (
    <Btn
      title={title}
      size={small ? 'sm' : 'md'}
      material="tinted"
      className={primary ? blue : danger ? red : slate}
      onClick={() => {
        click()
      }}
      disabled={disabled}
    >
      {children}
    </Btn>
  )
}
