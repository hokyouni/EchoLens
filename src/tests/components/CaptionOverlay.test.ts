// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test } from 'vitest'

import CaptionOverlay from '../../caption-window/CaptionOverlay.vue'
import { useCaptionStore } from '../../stores/caption'
import { useEngineStore } from '../../stores/engine'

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

test('shows translation when present', () => {
  const store = useCaptionStore()
  store.updateFromEvent({
    sentence_id: 1,
    text: 'Bonjour',
    translation: 'Hello',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
  })

  const wrapper = mount(CaptionOverlay)

  expect(wrapper.text()).toContain('Hello')
})

test('shows a waiting placeholder while running before the first caption arrives', () => {
  const engineStore = useEngineStore()
  engineStore.setStatus('running')

  const wrapper = mount(CaptionOverlay)

  expect(wrapper.find('[data-testid="caption-placeholder"]').exists()).toBe(true)
})

test('shows nothing when current is null and engine is stopped', () => {
  const wrapper = mount(CaptionOverlay)

  expect(wrapper.find('.caption-main').exists()).toBe(false)
})

test('pin button calls setIgnoreCursorEvents', async () => {
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const windowHandle = getCurrentWindow()

  const wrapper = mount(CaptionOverlay)
  await wrapper.find('[data-testid="btn-pin"]').trigger('click')

  expect(windowHandle.setIgnoreCursorEvents).toHaveBeenCalledWith(true)
})
