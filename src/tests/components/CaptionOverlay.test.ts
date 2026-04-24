// @vitest-environment jsdom

import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi, type Mock } from 'vitest'

import { setLang } from '../../i18n'
import CaptionOverlay from '../../caption-window/CaptionOverlay.vue'
import { focusControlWindow } from '../../shared/captionWindow'
import { useAdaptiveStore } from '../../stores/adaptive'
import { useConfigStore } from '../../stores/config'
import { useEngineStore } from '../../stores/engine'
import { useOverlayStore } from '../../stores/overlay'

beforeEach(() => {
  setActivePinia(createPinia())
  setLang('zh')
  vi.clearAllMocks()
})

test('shows current sentence text', async () => {
  const store = useAdaptiveStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'Hello world',
    translation: '',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)
  await flushPromises()

  expect(wrapper.text()).toContain('Hello world')
})

test('shows previous caption text', async () => {
  const store = useAdaptiveStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'First sentence',
    translation: '',
    begin_time: 0,
    end_time: 0,
    sentence_end: true,
  })
  store.updateFromEvent({
    sentence_id: 2,
    text: 'Second sentence',
    translation: '',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)
  await flushPromises()
  const entries = wrapper.findAll('.caption-entry')

  expect(entries).toHaveLength(2)
  expect(entries[0].text()).toContain('First sentence')
  expect(entries[0].classes()).toContain('caption-entry-history')
  expect(entries[1].text()).toContain('Second sentence')
  expect(entries[1].classes()).not.toContain('caption-entry-history')
})

test('shows only the most recent configured caption entries', async () => {
  const configStore = useConfigStore()
  configStore.config.caption_style.line_count = 3
  const store = useAdaptiveStore()

  for (let sentenceId = 1; sentenceId <= 4; sentenceId += 1) {
    store.updateFromEvent({
      sentence_id: sentenceId,
      text: `Sentence ${sentenceId}`,
      translation: '',
      begin_time: 0,
      end_time: 0,
      sentence_end: sentenceId < 4,
    })
  }

  const wrapper = mount(CaptionOverlay)
  await flushPromises()
  const entries = wrapper.findAll('.caption-entry')

  expect(entries).toHaveLength(3)
  expect(wrapper.text()).not.toContain('Sentence 1')
  expect(entries[0].text()).toContain('Sentence 2')
  expect(entries[2].text()).toContain('Sentence 4')
})

test('uses no-wrap when active_source_rows is 1', async () => {
  const configStore = useConfigStore()
  configStore.config.caption_style.line_break = true
  configStore.config.caption_style.active_source_rows = 1
  const store = useAdaptiveStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'A very long sentence that should keep following the latest recognized tail instead of wrapping to multiple visual rows in the overlay window',
    translation: '应当持续跟随最新尾部内容而不是换行撑高窗口',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)
  await flushPromises()

  const lines = wrapper.findAll('.caption-line')
  expect(lines).toHaveLength(2)
  expect(lines[0].classes()).toContain('caption-line-nowrap')
  expect(lines[1].classes()).toContain('caption-line-nowrap')
})

test('uses bounded multiline when active_source_rows > 1 and line_break is true', async () => {
  const configStore = useConfigStore()
  configStore.config.caption_style.line_break = true
  configStore.config.caption_style.active_source_rows = 2
  configStore.config.caption_style.active_translation_rows = 1
  const store = useAdaptiveStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'A very long sentence that should wrap within bounded rows and keep the latest lines visible',
    translation: '长句应在有限行内换行并始终显示最新内容',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)
  await flushPromises()

  const lines = wrapper.findAll('.caption-line')
  expect(lines).toHaveLength(2)
  // Not nowrap — multiline bounded mode
  expect(lines[0].classes()).not.toContain('caption-line-nowrap')
  expect(lines[1].classes()).not.toContain('caption-line-nowrap')
  // Both have viewport styles with max-height
  const sourceStyle = lines[0].attributes('style') ?? ''
  const transStyle = lines[1].attributes('style') ?? ''
  expect(sourceStyle).toContain('max-height')
  expect(transStyle).toContain('max-height')
})

test('uses no-wrap caption lines when line break is disabled', async () => {
  const configStore = useConfigStore()
  configStore.config.caption_style.line_break = false
  const store = useAdaptiveStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'A very long sentence that should stay on one line',
    translation: '一行展示',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)
  await flushPromises()

  expect(wrapper.find('.caption-line-nowrap').exists()).toBe(true)
})

test('hides the integrated toolbar while click-through is enabled', () => {
  const overlayStore = useOverlayStore()
  overlayStore.state.click_through = true

  const wrapper = mount(CaptionOverlay)

  expect(wrapper.find('.caption-toolbar').classes()).toContain('toolbar-hidden')
})

test('shows a waiting placeholder while the engine is running without captions', () => {
  setLang('en')
  const engineStore = useEngineStore()
  engineStore.status = 'running'
  const wrapper = mount(CaptionOverlay)

  expect(wrapper.find('.caption-empty').text()).toContain('Listening for speech')
})


test('registers move and resize listeners so overlay bounds stay current', async () => {
  const { getCurrentWindow } = await import('@tauri-apps/api/window')

  mount(CaptionOverlay)

  const windowHandle = getCurrentWindow()
  expect(windowHandle.onMoved).toHaveBeenCalled()
  expect(windowHandle.onResized).toHaveBeenCalled()
})

test('syncs bounds on mount using the current window geometry', async () => {
  const overlayStore = useOverlayStore()
  const spy = vi.spyOn(overlayStore, 'syncBounds').mockResolvedValue()

  mount(CaptionOverlay)
  await flushPromises()

  expect(spy).toHaveBeenCalledWith({
    x: 120,
    y: 260,
    width: 640,
    height: 180,
  })
})

test('restores a saved floating position after config load', async () => {
  const configStore = useConfigStore()
  configStore.loaded = true
  configStore.config.caption_style.position = { type: 'floating', x: 320, y: 420 }
  const { getCurrentWindow } = await import('@tauri-apps/api/window')

  mount(CaptionOverlay)
  await flushPromises()

  const windowHandle = getCurrentWindow()
  expect(windowHandle.setPosition).toHaveBeenCalledWith(
    expect.objectContaining({ x: 320, y: 420 }),
  )
})

test('defers backend bounds sync until user resize ends', async () => {
  const overlayStore = useOverlayStore()
  const syncSpy = vi.spyOn(overlayStore, 'syncBounds').mockResolvedValue()
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const wrapper = mount(CaptionOverlay)
  await flushPromises()
  syncSpy.mockClear()

  const windowHandle = getCurrentWindow() as ReturnType<typeof getCurrentWindow> & {
    onResized: Mock
  }
  const resizedHandler = windowHandle.onResized.mock.calls[0][0] as () => Promise<void>

  await wrapper.find('.resize-left').trigger('mousedown')
  await resizedHandler()
  expect(syncSpy).not.toHaveBeenCalled()

  document.dispatchEvent(new MouseEvent('mouseup'))
  await flushPromises()

  expect(syncSpy).toHaveBeenCalledTimes(1)
})

test('persists a moved floating position after the debounce window', async () => {
  vi.useFakeTimers()
  const configStore = useConfigStore()
  configStore.loaded = true
  const saveSpy = vi.spyOn(configStore, 'save').mockResolvedValue()
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const wrapper = mount(CaptionOverlay)
  await flushPromises()
  saveSpy.mockClear()

  const windowHandle = getCurrentWindow() as ReturnType<typeof getCurrentWindow> & {
    onMoved: Mock
    outerPosition: Mock
  }
  windowHandle.outerPosition.mockResolvedValue({ x: 420, y: 300 })
  const movedHandler = windowHandle.onMoved.mock.calls[0][0] as () => Promise<void>

  await movedHandler()
  await vi.advanceTimersByTimeAsync(240)
  await flushPromises()

  expect(configStore.config.caption_style.position).toEqual({
    type: 'floating',
    x: 420,
    y: 300,
  })
  expect(saveSpy).toHaveBeenCalledTimes(1)

  wrapper.unmount()
  vi.useRealTimers()
})

test('starts dragging from the caption body and resizes from both edges', async () => {
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const wrapper = mount(CaptionOverlay)
  const windowHandle = getCurrentWindow()

  await wrapper.find('.caption-copy').trigger('mousedown', { button: 0 })
  await wrapper.find('.resize-left').trigger('mousedown')
  await wrapper.find('.resize-right').trigger('mousedown')

  expect(windowHandle.startDragging).toHaveBeenCalledTimes(1)
  expect(windowHandle.startResizeDragging).toHaveBeenCalledWith('West')
  expect(windowHandle.startResizeDragging).toHaveBeenCalledWith('East')
})

test('keeps the integrated toolbar inside the caption shell', () => {
  const wrapper = mount(CaptionOverlay)

  expect(wrapper.find('.caption-copy').exists()).toBe(true)
  expect(wrapper.find('.caption-toolbar').exists()).toBe(true)
})

test('overlay toolbar buttons forward to overlay actions and settings focus', async () => {
  const overlayStore = useOverlayStore()
  const hideSpy = vi.spyOn(overlayStore, 'hide').mockResolvedValue()
  const clickThroughSpy = vi.spyOn(overlayStore, 'setClickThrough').mockResolvedValue()
  const alwaysOnTopSpy = vi.spyOn(overlayStore, 'setAlwaysOnTop').mockResolvedValue()
  const wrapper = mount(CaptionOverlay)

  await wrapper.find('[data-testid="overlay-hide"]').trigger('click')
  await wrapper.find('[data-testid="overlay-settings"]').trigger('click')
  await wrapper.find('[data-testid="overlay-click-through"]').trigger('click')
  await wrapper.find('[data-testid="overlay-topmost"]').trigger('click')

  expect(hideSpy).toHaveBeenCalledWith('user')
  expect(vi.mocked(focusControlWindow)).toHaveBeenCalledTimes(1)
  expect(clickThroughSpy).toHaveBeenCalledWith(true)
  expect(alwaysOnTopSpy).toHaveBeenCalledWith(false)
})

test('cleans up async listener registrations after unmount', async () => {
  let resolveMoved!: (cleanup: () => void) => void
  let resolveResized!: (cleanup: () => void) => void
  const movedCleanup = vi.fn()
  const resizedCleanup = vi.fn()
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const windowHandle = getCurrentWindow() as ReturnType<typeof getCurrentWindow> & {
    onMoved: Mock
    onResized: Mock
  }

  windowHandle.onMoved.mockReturnValueOnce(new Promise((resolve) => {
    resolveMoved = resolve
  }))
  windowHandle.onResized.mockReturnValueOnce(new Promise((resolve) => {
    resolveResized = resolve
  }))

  const wrapper = mount(CaptionOverlay)

  wrapper.unmount()
  resolveMoved(movedCleanup)
  resolveResized(resizedCleanup)
  await Promise.resolve()
  await Promise.resolve()

  expect(movedCleanup).toHaveBeenCalledTimes(1)
  expect(resizedCleanup).toHaveBeenCalledTimes(1)
})
