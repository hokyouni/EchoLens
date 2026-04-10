import { invoke } from '@tauri-apps/api/core'

/**
 * Focus the control window
 */
export async function focusControlWindow() {
  await invoke('window_focus_control')
}
