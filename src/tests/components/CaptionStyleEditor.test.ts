// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test } from 'vitest'

import CaptionStyleEditor from '../../control-window/views/CaptionStyleEditor.vue'
import { useConfigStore } from '../../stores/config'

beforeEach(() => setActivePinia(createPinia()))

test('renders the style editor without preset chips', () => {
  const wrapper = mount(CaptionStyleEditor)

  expect(wrapper.text()).toContain('字幕样式')
  expect(wrapper.findAll('[data-preset]')).toHaveLength(0)
  expect(wrapper.find('.stage-app').exists()).toBe(false)
})

test('changing a style control updates config', async () => {
  const store = useConfigStore()
  const wrapper = mount(CaptionStyleEditor)

  await wrapper.find('input[type="range"]').setValue(2.6)

  expect(store.config.caption_style.font_size).toBe(2.6)
})

test('window presentation controls update recent line count and wrapping', async () => {
  const store = useConfigStore()
  const wrapper = mount(CaptionStyleEditor)

  await wrapper.find('select').setValue('4')
  await wrapper.findAll('input[type="checkbox"]')[2].setValue(false)

  expect(store.config.caption_style.line_count).toBe(4)
  expect(store.config.caption_style.line_break).toBe(false)
})

test('shows GPU warning when blur > 0', () => {
  const store = useConfigStore()
  store.config.caption_style.blur_radius = 8

  const wrapper = mount(CaptionStyleEditor)

  expect(wrapper.find('.perf-note').classes()).toContain('visible')
})
