// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test } from 'vitest'

import { setLang } from '../../i18n'
import DebugLog from '../../control-window/views/DebugLog.vue'
import { useOverlayStore } from '../../stores/overlay'

beforeEach(() => {
  setActivePinia(createPinia())
  setLang('zh')
})

test('renders the latest overlay error in the debug snapshot', () => {
  const overlayStore = useOverlayStore()
  overlayStore.state.last_error = 'rail_sync_failed'

  const wrapper = mount(DebugLog)

  expect(wrapper.text()).toContain('rail_sync_failed')
})

test('renders overlay snapshot flags and recent overlay events', () => {
  const overlayStore = useOverlayStore()
  overlayStore.state.visible = true
  overlayStore.state.manual_hidden_this_run = true
  overlayStore.state.click_through = true
  overlayStore.state.always_on_top = false
  overlayStore.state.engine_starting = true
  overlayStore.state.engine_running = true
  overlayStore.state.last_action = 'overlay_hide:user'
  overlayStore.events = [
    { action: 'overlay_hide:user', ts: 1710000000000, error: 'rail_sync_failed' },
    { action: 'overlay_show:user', ts: 1710000001000, error: null },
  ]

  const wrapper = mount(DebugLog)

  expect(wrapper.text()).toContain('Overlay 调试')
  expect(wrapper.text()).toContain('visible')
  expect(wrapper.text()).toContain('true')
  // Label shortened from 'manual_hidden_this_run' to 'manual_hidden'
  expect(wrapper.text()).toContain('manual_hidden')
  expect(wrapper.text()).toContain('click_through')
  expect(wrapper.text()).toContain('always_on_top')
  expect(wrapper.text()).toContain('engine_starting')
  expect(wrapper.text()).toContain('overlay_hide:user')
  expect(wrapper.text()).toContain('overlay_show:user')
  expect(wrapper.text()).toContain('rail_sync_failed')
})
