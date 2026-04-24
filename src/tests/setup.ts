import { vi } from 'vitest'
import type { CaptionItem } from '../types'

const defaultConfig = {
  audio_source: 'system_output',
  macos_audio_backend: 'screen_capture_kit',
  source_language: null,
  translation_enabled: false,
  target_language: 'en',
  caption_style: {},
  ui_language: 'zh',
  chunk_ms: 100,
  vad_enabled: false,
  max_end_silence_ms: 800,
}

const defaultOverlayState = {
  visible: false,
  manual_hidden_this_run: false,
  click_through: false,
  always_on_top: true,
  visible_on_all_workspaces_requested: true,
  fullscreen_assist_active: false,
  engine_starting: false,
  engine_running: false,
  caption_bounds: null,
  caption_rail_bounds: null,
  last_action: null,
  last_error: null,
}

const defaultCaptionLog: CaptionItem[] = []

// jsdom does not implement ResizeObserver
class ResizeObserverMock {
  observe = vi.fn()
  unobserve = vi.fn()
  disconnect = vi.fn()
}
vi.stubGlobal('ResizeObserver', ResizeObserverMock)

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(async (command: string) => {
    if (command === 'config_get') {
      return defaultConfig
    }
    if (command === 'key_status') {
      return false
    }
    if (command === 'overlay_get_state') {
      return defaultOverlayState
    }
    if (command === 'check_mic_permission') {
      return 'granted'
    }
    if (command === 'caption_log_get') {
      return defaultCaptionLog
    }

    return null
  }),
}))

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
  emit: vi.fn(),
}))

const mockWindowHandle = {
  isAlwaysOnTop: vi.fn().mockResolvedValue(true),
  isVisible: vi.fn().mockResolvedValue(false),
  show: vi.fn().mockResolvedValue(undefined),
  hide: vi.fn().mockResolvedValue(undefined),
  setFocus: vi.fn().mockResolvedValue(undefined),
  setAlwaysOnTop: vi.fn().mockResolvedValue(undefined),
  setIgnoreCursorEvents: vi.fn().mockResolvedValue(undefined),
  startDragging: vi.fn().mockResolvedValue(undefined),
  startResizeDragging: vi.fn().mockResolvedValue(undefined),
  onMoved: vi.fn().mockResolvedValue(() => {}),
  onResized: vi.fn().mockResolvedValue(() => {}),
  outerPosition: vi.fn().mockResolvedValue({ x: 120, y: 260 }),
  outerSize: vi.fn().mockResolvedValue({ width: 640, height: 180 }),
  innerSize: vi.fn().mockResolvedValue({ width: 800, height: 200 }),
  setSize: vi.fn().mockResolvedValue(undefined),
  setPosition: vi.fn().mockResolvedValue(undefined),
}

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: vi.fn(() => mockWindowHandle),
}))

class PhysicalSizeMock {
  width: number
  height: number

  constructor(width: number, height: number) {
    this.width = width
    this.height = height
  }
}

class PhysicalPositionMock {
  x: number
  y: number

  constructor(x: number, y: number) {
    this.x = x
    this.y = y
  }
}

vi.mock('@tauri-apps/api/dpi', () => ({
  PhysicalSize: PhysicalSizeMock,
  PhysicalPosition: PhysicalPositionMock,
}))

vi.mock('../shared/captionWindow', () => ({
  getCaptionWindow: vi.fn().mockResolvedValue(null),
  showCaptionWindow: vi.fn().mockResolvedValue(undefined),
  hideCaptionWindow: vi.fn().mockResolvedValue(undefined),
  focusControlWindow: vi.fn().mockResolvedValue(undefined),
  readCurrentCaptionWindowPosition: vi.fn().mockResolvedValue({ type: 'floating', x: 0, y: 0 }),
  syncCurrentCaptionWindowPosition: vi.fn().mockResolvedValue(undefined),
}))
