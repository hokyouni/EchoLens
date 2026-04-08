// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test } from 'vitest'

import CaptionOverlay from '../../caption-window/CaptionOverlay.vue'
import { useCaptionStore } from '../../stores/caption'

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

test('pin button calls set_caption_ignore_cursor command', async () => {
  const { invoke } = await import('@tauri-apps/api/core')

  const wrapper = mount(CaptionOverlay)
  // Pin button shows "◉" when pinned, "○" when not pinned
  const pinBtn = wrapper.findAll('.rail-btn').find(btn => btn.text() === '○')
  await pinBtn?.trigger('click')

  // Wait for any pending promises
  await new Promise(resolve => setTimeout(resolve, 0))

  expect(invoke).toHaveBeenCalledWith('set_caption_ignore_cursor', { ignore: true })
})
