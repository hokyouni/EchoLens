// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi } from 'vitest'

import CaptionRailApp from '../../caption-window/CaptionRailApp.vue'
import { focusControlWindow } from '../../shared/captionWindow'
import { useOverlayStore } from '../../stores/overlay'

beforeEach(() => setActivePinia(createPinia()))

test('rail buttons forward to overlay actions and control window focus', async () => {
  const overlayStore = useOverlayStore()
  const hideSpy = vi.spyOn(overlayStore, 'hide').mockResolvedValue()
  const clickThroughSpy = vi.spyOn(overlayStore, 'setClickThrough').mockResolvedValue()
  const alwaysOnTopSpy = vi.spyOn(overlayStore, 'setAlwaysOnTop').mockResolvedValue()
  const wrapper = mount(CaptionRailApp)

  await wrapper.find('[data-testid="rail-hide"]').trigger('click')
  await wrapper.find('[data-testid="rail-settings"]').trigger('click')
  await wrapper.find('[data-testid="rail-click-through"]').trigger('click')
  await wrapper.find('[data-testid="rail-topmost"]').trigger('click')

  expect(hideSpy).toHaveBeenCalledWith('user')
  expect(vi.mocked(focusControlWindow)).toHaveBeenCalledTimes(1)
  expect(clickThroughSpy).toHaveBeenCalledWith(true)
  expect(alwaysOnTopSpy).toHaveBeenCalledWith(false)
})
