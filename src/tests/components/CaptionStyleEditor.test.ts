// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test } from 'vitest'

import CaptionStyleEditor from '../../control-window/views/CaptionStyleEditor.vue'
import { useConfigStore } from '../../stores/config'

beforeEach(() => setActivePinia(createPinia()))

test('renders preset chips', () => {
  const wrapper = mount(CaptionStyleEditor)

  expect(wrapper.text()).toContain('简约胶囊')
  expect(wrapper.text()).toContain('高对比')
})

test('applying a preset updates config', async () => {
  const store = useConfigStore()
  const wrapper = mount(CaptionStyleEditor)

  await wrapper.find('[data-preset="dark"]').trigger('click')

  expect(store.config.caption_style.bg_color).toBe('#0f0f0e')
})

test('shows GPU warning when blur > 0', () => {
  const store = useConfigStore()
  store.config.caption_style.blur_radius = 8

  const wrapper = mount(CaptionStyleEditor)

  expect(wrapper.find('.perf-note').classes()).toContain('visible')
})
