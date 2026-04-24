import {
  argbFromHex,
  themeFromSourceColor,
  applyTheme as m3ApplyTheme,
} from '@material/material-color-utilities'

const STORAGE_KEY = 'echolens-theme'
const THEME_EVENT = 'echolens-theme-change'
export const DEFAULT_THEME_SEED = '#c86433' // matches existing --accent warm orange

interface ThemeState {
  seed: string
  dark: boolean
}

function loadState(): ThemeState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      return {
        seed: typeof parsed.seed === 'string' ? parsed.seed : DEFAULT_THEME_SEED,
        dark: parsed.dark === true,
      }
    }
  } catch {
    // ignore corrupt storage
  }
  return { seed: DEFAULT_THEME_SEED, dark: false }
}

function saveState(state: ThemeState): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(state))
  } catch {
    // ignore quota errors
  }
}

function notifyThemeChange(state: ThemeState): void {
  window.dispatchEvent(new CustomEvent<ThemeState>(THEME_EVENT, { detail: state }))
}

let currentState = loadState()

/**
 * Generate and apply M3 theme CSS custom properties onto #control-app.
 * This is the narrow watcher: only re-runs when seed or dark actually change.
 */
export function applyThemeToRoot(seed: string = currentState.seed, dark: boolean = currentState.dark): void {
  const target = document.getElementById('control-app')

  let resolvedSeed = seed
  let argb: number
  try {
    argb = argbFromHex(seed)
  } catch {
    resolvedSeed = DEFAULT_THEME_SEED
    argb = argbFromHex(DEFAULT_THEME_SEED)
  }

  if (target) {
    const theme = themeFromSourceColor(argb)
    m3ApplyTheme(theme, { target, dark })
    target.classList.toggle('dark', dark)
  }

  // Persist user's choice even if the root is not mounted yet.
  currentState = { seed: resolvedSeed, dark }
  saveState(currentState)
  notifyThemeChange(currentState)
}

/**
 * Returns current persisted theme state for component watchers.
 */
export function getThemeState(): ThemeState {
  return { ...currentState }
}

export function onThemeChange(listener: (state: ThemeState) => void): () => void {
  const handleThemeChange = (event: Event) => {
    listener((event as CustomEvent<ThemeState>).detail)
  }

  window.addEventListener(THEME_EVENT, handleThemeChange)

  return () => {
    window.removeEventListener(THEME_EVENT, handleThemeChange)
  }
}

/**
 * Update and persist a new seed color, then apply.
 */
export function setThemeSeed(seed: string): void {
  applyThemeToRoot(seed, currentState.dark)
}

/**
 * Toggle dark mode, then apply.
 */
export function setThemeDark(dark: boolean): void {
  applyThemeToRoot(currentState.seed, dark)
}
