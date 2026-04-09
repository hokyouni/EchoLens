// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { flushPromises } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { beforeEach, expect, test, vi } from 'vitest'

import EngineControl from '../../control-window/views/EngineControl.vue'
import { useEngineStore } from '../../stores/engine'
import { useOverlayStore } from '../../stores/overlay'

beforeEach(() => {
  vi.restoreAllMocks()
  setActivePinia(createPinia())
  vi.mocked(invoke).mockReset().mockImplementation(async (command: string) => {
    if (command === 'check_mic_permission') {
      return 'granted'
    }
    if (command === 'check_screen_recording_permission') {
      return 'granted'
    }
    return null
  })
})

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

test('shows close caption button label when overlay is visible', () => {
  const overlayStore = useOverlayStore()
  overlayStore.state.visible = true

  const wrapper = mount(EngineControl)

  expect(wrapper.text()).toContain('关闭字幕窗')
})

test('overlay toggle shows caption window with user reason when hidden', async () => {
  const overlayStore = useOverlayStore()
  const spy = vi.spyOn(overlayStore, 'show').mockResolvedValue()
  const wrapper = mount(EngineControl)

  await wrapper.get('[data-testid="btn-overlay-toggle"]').trigger('click')

  expect(spy).toHaveBeenCalledWith('user')
})

test('overlay toggle hides caption window with user reason when visible', async () => {
  const overlayStore = useOverlayStore()
  overlayStore.state.visible = true
  const spy = vi.spyOn(overlayStore, 'hide').mockResolvedValue()
  const wrapper = mount(EngineControl)

  await wrapper.get('[data-testid="btn-overlay-toggle"]').trigger('click')

  expect(spy).toHaveBeenCalledWith('user')
})

test('overlay toggle stays enabled even when the engine is stopped', () => {
  const wrapper = mount(EngineControl)

  expect(wrapper.get('[data-testid="btn-overlay-toggle"]').attributes('disabled')).toBeUndefined()
})

test('shows restart banner when screen recording permission needs relaunch on macOS', async () => {
  vi.spyOn(window.navigator, 'platform', 'get').mockReturnValue('MacIntel')
  vi.mocked(invoke).mockImplementation(async (command: string) => {
    if (command === 'check_mic_permission') {
      return 'granted'
    }
    if (command === 'check_screen_recording_permission') {
      return 'restart_required'
    }
    return null
  })

  const wrapper = mount(EngineControl)
  await flushPromises()

  expect(wrapper.text()).toContain('需要重启 EchoLens')
  expect(wrapper.get('[data-testid="btn-restart-app"]').text()).toContain('立即重启')
})

test('restart button invokes restart_app when relaunch is required', async () => {
  vi.spyOn(window.navigator, 'platform', 'get').mockReturnValue('MacIntel')
  vi.mocked(invoke).mockImplementation(async (command: string) => {
    if (command === 'check_mic_permission') {
      return 'granted'
    }
    if (command === 'check_screen_recording_permission') {
      return 'restart_required'
    }
    if (command === 'restart_app') {
      return null
    }
    return null
  })

  const wrapper = mount(EngineControl)
  await flushPromises()
  await wrapper.get('[data-testid="btn-restart-app"]').trigger('click')

  expect(invoke).toHaveBeenCalledWith('restart_app')
})
