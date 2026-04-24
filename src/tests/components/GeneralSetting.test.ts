// @vitest-environment jsdom

import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, expect, test, vi } from 'vitest'

import ControlApp from '../../control-window/ControlApp.vue'
import GeneralSetting from '../../control-window/views/GeneralSetting.vue'
import SidebarNav from '../../control-window/layout/SidebarNav.vue'
import { setLang } from '../../i18n'
import { useConfigStore } from '../../stores/config'

const themeStorage = new Map<string, string>()
const storage = {
  getItem(key: string) {
    return themeStorage.get(key) ?? null
  },
  setItem(key: string, value: string) {
    themeStorage.set(key, value)
  },
  removeItem(key: string) {
    themeStorage.delete(key)
  },
  clear() {
    themeStorage.clear()
  },
}

beforeEach(() => {
  themeStorage.clear()
  Object.defineProperty(window, 'localStorage', {
    value: storage,
    configurable: true,
  })
  setActivePinia(createPinia())
  setLang('zh')
  vi.mocked(invoke).mockClear()
  vi.mocked(listen).mockClear()
})

test('control app skips tauri startup hooks in a plain browser mount', async () => {
  mount(ControlApp, {
    global: {
      mocks: {
        $route: { path: '/general' },
      },
      stubs: {
        RouterView: {
          template: '<slot :Component="\'div\'" />',
        },
        Transition: false,
      },
    },
  })

  await Promise.resolve()

  expect(vi.mocked(listen)).not.toHaveBeenCalled()
  expect(vi.mocked(invoke)).not.toHaveBeenCalledWith('config_get')
  expect(vi.mocked(invoke)).not.toHaveBeenCalledWith('engine_status')
  expect(vi.mocked(invoke)).not.toHaveBeenCalledWith('caption_log_get')
  expect(vi.mocked(invoke)).not.toHaveBeenCalledWith('overlay_get_state')
})

test('renders immersive theme swatches without legacy compact toggle row', () => {
  const wrapper = mount(GeneralSetting)

  expect(wrapper.findAll('.swatch-card')).toHaveLength(7)
  expect(wrapper.findAll('.mode-chip')).toHaveLength(2)
  expect(wrapper.find('.toggle-btn').exists()).toBe(false)
})

test('clicking a preset swatch updates the theme preview value', async () => {
  const wrapper = mount(GeneralSetting)
  const harborSwatch = wrapper.findAll('.swatch-card').find(card => card.text().includes('Harbor'))

  expect(harborSwatch).toBeTruthy()
  await harborSwatch!.trigger('click')

  expect(wrapper.text()).toContain('#5372b8')
  expect(storage.getItem('echolens-theme')).toContain('#5372b8')
})

test('reset theme restores the default seed and light mode', async () => {
  storage.setItem('echolens-theme', JSON.stringify({ seed: '#5372b8', dark: true }))
  const wrapper = mount(GeneralSetting)

  await wrapper.get('.ghost-action').trigger('click')

  expect(storage.getItem('echolens-theme')).toContain('#c86433')
  expect(storage.getItem('echolens-theme')).toContain('false')
})

test('sidebar nav no longer renders the brand mark or status dot', () => {
  const wrapper = mount(SidebarNav, {
    global: {
      stubs: {
        RouterLink: {
          props: ['to'],
          template: '<a :href="typeof to === \'string\' ? to : to.path"><slot /></a>',
        },
      },
    },
  })

  expect(wrapper.find('.brand-mark').exists()).toBe(false)
  expect(wrapper.find('.status-dot').exists()).toBe(false)
  expect(wrapper.find('.titlebar-spacer').attributes('data-tauri-drag-region')).toBeDefined()
})

test('language chips still update persisted config', async () => {
  const store = useConfigStore()
  const wrapper = mount(GeneralSetting)

  const englishChip = wrapper.findAll('.lang-chip').find(chip => chip.text() === 'English')
  expect(englishChip).toBeTruthy()

  await englishChip!.trigger('click')

  expect(store.config.ui_language).toBe('en')
  expect(vi.mocked(invoke)).toHaveBeenCalledWith('config_set', expect.objectContaining({
    config: expect.objectContaining({ ui_language: 'en' }),
  }))
})
