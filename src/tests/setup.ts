import { vi } from 'vitest'

// jsdom does not implement ResizeObserver
class ResizeObserverMock {
  observe = vi.fn()
  unobserve = vi.fn()
  disconnect = vi.fn()
}
global.ResizeObserver = ResizeObserverMock as unknown as typeof ResizeObserver

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockResolvedValue(null),
}))

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
  emit: vi.fn(),
}))

const mockWindowHandle = {
  isAlwaysOnTop: vi.fn().mockResolvedValue(true),
  setAlwaysOnTop: vi.fn().mockResolvedValue(undefined),
  innerSize: vi.fn().mockResolvedValue({ width: 800, height: 200 }),
  setSize: vi.fn().mockResolvedValue(undefined),
  onMoved: vi.fn().mockResolvedValue(() => {}),
  onResized: vi.fn().mockResolvedValue(() => {}),
  startResizeDragging: vi.fn().mockResolvedValue(undefined),
  setIgnoreCursorEvents: vi.fn().mockResolvedValue(undefined),
}

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: vi.fn(() => mockWindowHandle),
  PhysicalSize: vi.fn((w: number, h: number) => ({ width: w, height: h })),
}))

vi.mock('@tauri-apps/api/webviewWindow', () => ({
  WebviewWindow: {
    getByLabel: vi.fn().mockResolvedValue(null),
  },
}))

vi.mock('../shared/captionWindow', () => ({
  getCaptionWindow: vi.fn().mockResolvedValue(null),
  showCaptionWindow: vi.fn().mockResolvedValue(undefined),
  hideCaptionWindow: vi.fn().mockResolvedValue(undefined),
  focusControlWindow: vi.fn().mockResolvedValue(undefined),
  readCurrentCaptionWindowPosition: vi.fn().mockResolvedValue({ type: 'floating', x: 0, y: 0 }),
  syncCurrentCaptionWindowPosition: vi.fn().mockResolvedValue(undefined),
}))
