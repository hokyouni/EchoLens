// @vitest-environment jsdom

import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { beforeEach, expect, test, vi } from 'vitest'

import EngineControl from '../../control-window/views/EngineControl.vue'
import { setLang } from '../../i18n'
import { useCaptionStore } from '../../stores/caption'
import { useEngineStore } from '../../stores/engine'
import { useOverlayStore } from '../../stores/overlay'

const dashboardStorage = new Map<string, string>()
const storage = {
  getItem(key: string) {
    return dashboardStorage.get(key) ?? null
  },
  setItem(key: string, value: string) {
    dashboardStorage.set(key, value)
  },
  removeItem(key: string) {
    dashboardStorage.delete(key)
  },
  clear() {
    dashboardStorage.clear()
  },
}

beforeEach(() => {
  vi.restoreAllMocks()
  dashboardStorage.clear()
  Object.defineProperty(window, 'localStorage', {
    value: storage,
    configurable: true,
  })
  setActivePinia(createPinia())
  setLang('zh')
  vi.mocked(invoke).mockReset().mockImplementation(async (command: string) => {
    if (command === 'check_mic_permission') {
      return 'granted'
    }
    if (command === 'caption_log_get') {
      return []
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

test('blocks unsupported Windows system output capture in the UI', () => {
  const originalPlatform = navigator.platform
  Object.defineProperty(window.navigator, 'platform', {
    configurable: true,
    value: 'Win32',
  })

  const wrapper = mount(EngineControl)

  expect(wrapper.text()).toContain('Windows 不支持系统输出音频采集')
  expect(wrapper.get('[data-testid="btn-start"]').attributes('disabled')).toBeDefined()
  expect(wrapper.get('option[value="system_output"]').attributes('disabled')).toBeDefined()

  Object.defineProperty(window.navigator, 'platform', {
    configurable: true,
    value: originalPlatform,
  })
})

test('renders new dashboard widgets with caption and translation summaries', () => {
  const captionStore = useCaptionStore()
  captionStore.updateFromEvent({
    sentence_id: 1,
    text: '最新字幕内容',
    translation: 'Latest caption',
    begin_time: 0,
    end_time: 1,
    sentence_end: true,
  })

  const wrapper = mount(EngineControl)

  expect(wrapper.text()).toContain('识别状态')
  expect(wrapper.text()).toContain('会话健康度')
  expect(wrapper.text()).toContain('字幕浮层')
  expect(wrapper.text()).toContain('最近字幕')
  expect(wrapper.text()).toContain('翻译状态')
  expect(wrapper.text()).toContain('最新字幕内容')
  expect(wrapper.text()).toContain('Latest caption')
  expect(wrapper.text()).toContain('English')
})

test('wide widgets use dense span classes for the dashboard grid', () => {
  const wrapper = mount(EngineControl)

  expect(wrapper.find('.hero-card--span-8').exists()).toBe(true)
  expect(wrapper.get('[data-widget-id="engine_status"]').classes()).toContain('metric-card--span-6')
  expect(wrapper.get('[data-widget-id="session_health"]').classes()).toContain('metric-card--span-6')
  expect(wrapper.get('[data-widget-id="overlay_status"]').classes()).toContain('metric-card--span-3')
})

test('customize mode removes and re-adds widgets through persisted layout', async () => {
  const wrapper = mount(EngineControl)

  await wrapper.find('.dashboard-toolbar .btn-outlined').trigger('click')
  await wrapper.find('[data-widget-id="translation_status"] .widget-remove').trigger('click')

  const afterRemove = JSON.parse(window.localStorage.getItem('echolens-dashboard-layout') ?? '[]')
  expect(afterRemove).not.toContain('translation_status')

  const addCard = wrapper.findAll('.add-widget-card').find(card => card.text().includes('翻译状态'))
  expect(addCard).toBeTruthy()

  await addCard!.trigger('click')

  const afterAdd = JSON.parse(window.localStorage.getItem('echolens-dashboard-layout') ?? '[]')
  expect(afterAdd).toContain('translation_status')
})

test('dragging widgets reorders the persisted layout in customize mode', async () => {
  const wrapper = mount(EngineControl)

  await wrapper.find('.dashboard-toolbar .btn-outlined').trigger('click')

  const cards = wrapper.findAll('[data-widget-id]')
  const sourceCard = cards.find(card => card.attributes('data-widget-id') === 'source_language')
  const targetCard = cards.find(card => card.attributes('data-widget-id') === 'engine_status')

  expect(sourceCard).toBeTruthy()
  expect(targetCard).toBeTruthy()

  const dataTransfer = {
    effectAllowed: 'all',
    setData: vi.fn(),
  }

  await sourceCard!.trigger('dragstart', { dataTransfer })
  await targetCard!.trigger('dragenter')
  await targetCard!.trigger('drop')

  const layout = JSON.parse(window.localStorage.getItem('echolens-dashboard-layout') ?? '[]')
  expect(layout[0]).toBe('source_language')
})
