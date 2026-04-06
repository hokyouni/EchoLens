// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi } from 'vitest'

import EngineControl from '../../control-window/views/EngineControl.vue'
import { useEngineStore } from '../../stores/engine'

beforeEach(() => setActivePinia(createPinia()))

test('shows start button when stopped', () => {
  const wrapper = mount(EngineControl)

  expect(wrapper.find('[data-testid="btn-start"]').exists()).toBe(true)
})

test('shows stop button when running', () => {
  const store = useEngineStore()
  store.setStatus('running')

  const wrapper = mount(EngineControl)

  expect(wrapper.find('[data-testid="btn-stop"]').exists()).toBe(true)
})

test('start button calls store.start', async () => {
  const store = useEngineStore()
  const spy = vi.spyOn(store, 'start').mockResolvedValue()
  const wrapper = mount(EngineControl)

  await wrapper.find('[data-testid="btn-start"]').trigger('click')

  expect(spy).toHaveBeenCalled()
})
