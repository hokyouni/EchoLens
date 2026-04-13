// @vitest-environment jsdom

import { invoke } from '@tauri-apps/api/core'
import { emit } from '@tauri-apps/api/event'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi } from 'vitest'

import CaptionStyleEditor from '../../control-window/views/CaptionStyleEditor.vue'
import { setLang } from '../../i18n'
import { useConfigStore } from '../../stores/config'

beforeEach(() => {
  setActivePinia(createPinia())
  setLang('zh')
  vi.mocked(invoke).mockClear()
  vi.mocked(emit).mockClear()
})

test('renders the style editor labels from the active locale dictionary', () => {
  setLang('en')
  const store = useConfigStore()
  // Set blur > 0 so the warning text is rendered
  store.config.caption_style.blur_radius = 4

  const wrapper = mount(CaptionStyleEditor)

  expect(wrapper.text()).toContain('Caption Style')
  expect(wrapper.text()).toContain('Font size')
  expect(wrapper.text()).toContain('Show previous line')
  expect(wrapper.text()).toContain('Blur increases GPU workload')
})

test('renders the style editor without preset chips', () => {
  const wrapper = mount(CaptionStyleEditor)

  expect(wrapper.text()).toContain('字幕样式')
  expect(wrapper.findAll('[data-preset]')).toHaveLength(0)
  expect(wrapper.find('.stage-app').exists()).toBe(false)
})

test('slider input updates preview without persisting config immediately', async () => {
  const wrapper = mount(CaptionStyleEditor)
  const slider = wrapper.find('input[type="range"]')

  await slider.setValue(2.6)
  vi.mocked(invoke).mockClear()
  vi.mocked(emit).mockClear()

  ;(slider.element as HTMLInputElement).value = '2.7'
  await slider.trigger('input')

  expect(emit).toHaveBeenCalledWith('style:update', expect.objectContaining({ font_size: 2.7 }))
  expect(invoke).not.toHaveBeenCalledWith('config_set', expect.anything())
})

test('slider change persists the previewed config', async () => {
  const wrapper = mount(CaptionStyleEditor)
  const slider = wrapper.find('input[type="range"]')

  ;(slider.element as HTMLInputElement).value = '2.7'
  await slider.trigger('input')
  vi.mocked(invoke).mockClear()

  await slider.trigger('change')

  expect(invoke).toHaveBeenCalledWith('config_set', {
    config: expect.objectContaining({
      caption_style: expect.objectContaining({ font_size: 2.7 }),
    }),
  })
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
  // Toggle buttons instead of checkboxes - click the third toggle (line_break)
  const toggles = wrapper.findAll('.toggle-switch')
  await toggles[2].trigger('click')

  expect(store.config.caption_style.line_count).toBe(4)
  expect(store.config.caption_style.line_break).toBe(false)
})

test('shows GPU warning when blur > 0', () => {
  setLang('en')
  const store = useConfigStore()
  store.config.caption_style.blur_radius = 8

  const wrapper = mount(CaptionStyleEditor)

  // v-if renders the perf-note when blur > 0
  expect(wrapper.find('.perf-note').exists()).toBe(true)
  expect(wrapper.text()).toContain('Blur increases GPU workload')
})
