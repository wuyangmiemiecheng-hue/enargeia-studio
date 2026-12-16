import type {Prefs} from './types'

export const accents = {
  blue: '#2469f5',
  violet: '#7852db',
  green: '#008269',
  amber: '#bb550c',
  rose: '#c53d72',
} as const

export const accentColor = (prefs: Prefs) => accents[prefs.accent ?? 'blue'] || accents.blue
export function resolvedTheme(prefs: Prefs) {
  if (prefs.theme === 'system') {
    return window.matchMedia?.('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
  }
  return prefs.theme === 'light' ? 'light' : 'dark'
}

export function applyAppearance(prefs: Prefs) {
  const root = document.documentElement
  root.dataset.theme = resolvedTheme(prefs)
  root.classList.toggle('dark', root.dataset.theme === 'dark')
  root.dataset.glass = prefs.glass === false ? 'solid' : 'liquid'
  root.style.setProperty('--wb-color', accentColor(prefs))
}
