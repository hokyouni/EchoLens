import { WebviewWindow } from '@tauri-apps/api/webviewWindow'

/**
 * Focus the control window
 */
export async function focusControlWindow() {
  try {
    const controlWindow = await WebviewWindow.getByLabel('control')
    if (controlWindow) {
      await controlWindow.show()
      await controlWindow.setFocus()
    }
  } catch {
    // Silently fail
  }
}
