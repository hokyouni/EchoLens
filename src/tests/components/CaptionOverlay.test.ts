// @vitest-environment jsdom

import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi, type Mock } from 'vitest'

import CaptionOverlay from '../../caption-window/CaptionOverlay.vue'
import { useCaptionStore } from '../../stores/caption'
import { useOverlayStore } from '../../stores/overlay'

beforeEach(() => setActivePinia(createPinia()))

test('shows current sentence text', () => {
  const store = useCaptionStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'Hello world',
    translation: '',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)

  expect(wrapper.text()).toContain('Hello world')
})

test('shows previous caption text', () => {
  const store = useCaptionStore()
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

  expect(wrapper.find('.caption-previous').text()).toContain('First sentence')
  expect(wrapper.find('.caption-current').text()).toContain('Second sentence')
})

test('shows nothing when current is null', () => {
  const wrapper = mount(CaptionOverlay)

  expect(wrapper.find('.caption-current').exists()).toBe(false)
  expect(wrapper.find('.caption-previous').exists()).toBe(false)
})

test('registers move and resize listeners so the rail stays attached', async () => {
  const { getCurrentWindow } = await import('@tauri-apps/api/window')

  mount(CaptionOverlay)

  const windowHandle = getCurrentWindow()
  expect(windowHandle.onMoved).toHaveBeenCalled()
  expect(windowHandle.onResized).toHaveBeenCalled()
})

test('syncs rail bounds on mount using the current window geometry', async () => {
  const overlayStore = useOverlayStore()
  const spy = vi.spyOn(overlayStore, 'syncRailBounds').mockResolvedValue()

  mount(CaptionOverlay)
  await flushPromises()

  expect(spy).toHaveBeenCalledWith({
    x: 120,
    y: 260,
    width: 640,
    height: 180,
  })
})

test('starts dragging and resize dragging from overlay handles', async () => {
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const wrapper = mount(CaptionOverlay)
  const windowHandle = getCurrentWindow()

  await wrapper.find('.caption-body').trigger('mousedown')
  await wrapper.find('.resize-left').trigger('mousedown')
  await wrapper.find('.resize-right').trigger('mousedown')

  expect(windowHandle.startDragging).toHaveBeenCalled()
  expect(windowHandle.startResizeDragging).toHaveBeenCalledWith('West')
  expect(windowHandle.startResizeDragging).toHaveBeenCalledWith('East')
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
