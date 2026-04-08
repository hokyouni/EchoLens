import { WebviewWindow } from '@tauri-apps/api/webviewWindow'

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
    const window = await getCaptionWindow()
    if (window) {
      await window.show()
      await window.setFocus()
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
    const window = await getCaptionWindow()
    if (window) {
      await window.hide()
    }
  } catch (error) {
    console.error('Failed to hide caption window:', error)
  }
}
