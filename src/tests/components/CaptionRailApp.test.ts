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
