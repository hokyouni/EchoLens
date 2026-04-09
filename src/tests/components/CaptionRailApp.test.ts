// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi } from 'vitest'

import CaptionRailApp from '../../caption-window/CaptionRailApp.vue'
import { focusControlWindow } from '../../shared/captionWindow'
import { useOverlayStore } from '../../stores/overlay'

beforeEach(() => setActivePinia(createPinia()))

test('hide button calls overlay hide with user reason', async () => {
  const store = useOverlayStore()
  const spy = vi.spyOn(store, 'hide').mockResolvedValue()
  const wrapper = mount(CaptionRailApp)

  await wrapper.find('[data-testid="rail-hide"]').trigger('click')

  expect(spy).toHaveBeenCalledWith('user')
})

test('settings button focuses the control window', async () => {
  const wrapper = mount(CaptionRailApp)

  await wrapper.find('[data-testid="rail-settings"]').trigger('click')

  expect(vi.mocked(focusControlWindow)).toHaveBeenCalled()
})

test('click-through button toggles overlay click-through state', async () => {
  const store = useOverlayStore()
  store.state.click_through = false
  const spy = vi.spyOn(store, 'setClickThrough').mockResolvedValue()
  const wrapper = mount(CaptionRailApp)

  await wrapper.find('[data-testid="rail-click-through"]').trigger('click')

  expect(spy).toHaveBeenCalledWith(true)
})

test('always-on-top button toggles overlay topmost state', async () => {
  const store = useOverlayStore()
  store.state.always_on_top = true
  const spy = vi.spyOn(store, 'setAlwaysOnTop').mockResolvedValue()
  const wrapper = mount(CaptionRailApp)

  await wrapper.find('[data-testid="rail-topmost"]').trigger('click')

  expect(spy).toHaveBeenCalledWith(false)
})
