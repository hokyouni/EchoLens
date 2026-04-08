import { getCurrentWindow } from '@tauri-apps/api/window'
import { WebviewWindow } from '@tauri-apps/api/webviewWindow'

import type { CaptionPosition } from '../types'

declare global {
  interface Window {
    __TAURI__?: unknown
  }
}

/**
 * Get the caption overlay window instance
 */
export async function getCaptionWindow() {
  try {
    // Check if we're in a Tauri context
    if (typeof window.__TAURI__ === 'undefined') {
      return null
    }

    const captionWindow = await WebviewWindow.getByLabel('caption')
    return captionWindow || null
  } catch {
    return null
  }
}

/**
 * Show the caption overlay window
 */
export async function showCaptionWindow() {
  try {
    const win = await getCaptionWindow()
    if (win) {
      await win.show()
      await win.setFocus()
    }
  } catch (error) {
    console.error('Failed to show caption window:', error)
  }
}

/**
 * Hide the caption overlay window
 */
export async function hideCaptionWindow() {
  try {
    const win = await getCaptionWindow()
    if (win) {
      await win.hide()
    }
  } catch (error) {
    console.error('Failed to hide caption window:', error)
  }
}

/**
 * Focus the control window
 */
export async function focusControlWindow() {
  try {
    const controlWindow = await WebviewWindow.getByLabel('main')
    if (controlWindow) {
      await controlWindow.show()
      await controlWindow.setFocus()
    }
  } catch (error) {
    console.error('Failed to focus control window:', error)
  }
}

/**
 * Read the current caption window position as a floating CaptionPosition
 */
export async function readCurrentCaptionWindowPosition(): Promise<CaptionPosition> {
  try {
    const position = await getCurrentWindow().outerPosition()
    return { type: 'floating', x: position.x, y: position.y }
  } catch {
    return { type: 'floating', x: 0, y: 0 }
  }
}

/**
 * Sync the caption window to a given position config
 */
export async function syncCurrentCaptionWindowPosition(position: CaptionPosition): Promise<void> {
  try {
    if (typeof window.__TAURI__ === 'undefined') {
      return
    }

    const windowHandle = getCurrentWindow()

    if (position.type === 'floating') {
      const { PhysicalPosition } = await import('@tauri-apps/api/window')
      await windowHandle.setPosition(new PhysicalPosition(position.x, position.y))
    }
    // Dock modes (top_dock, bottom_dock) rely on native window placement
    // and are handled separately by the backend / window setup
  } catch (error) {
    console.error('Failed to sync caption window position:', error)
  }
}
