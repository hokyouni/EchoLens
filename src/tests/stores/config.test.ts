// @vitest-environment node

import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { emit } from '@tauri-apps/api/event'
import { beforeEach, describe, expect, test, vi } from 'vitest'

import { getLang, setLang } from '../../i18n'
import { useConfigStore } from '../../stores/config'

describe('useConfigStore — API key', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    setLang('zh')
    vi.mocked(invoke).mockReset()
    vi.mocked(emit).mockReset()
  })

  test('updateCaptionStyle updates local caption style and emits preview event without persisting', async () => {
    const store = useConfigStore()

    await store.updateCaptionStyle({ font_size: 2.4 })

    expect(store.config.caption_style.font_size).toBe(2.4)
    expect(emit).toHaveBeenCalledWith('style:update', expect.objectContaining({ font_size: 2.4 }))
    expect(invoke).not.toHaveBeenCalledWith('config_set', expect.anything())
  })

  test('save persists config and emits overlay position sync', async () => {
    const store = useConfigStore()
    store.config.caption_style.position = { type: 'floating', x: 8, y: 12 }

    await store.save()

    expect(invoke).toHaveBeenCalledWith('config_set', { config: store.config })
    expect(emit).toHaveBeenCalledWith('config:update', store.config)
    expect(emit).toHaveBeenCalledWith('overlay:position-sync', { type: 'floating', x: 8, y: 12 })
  })

  test('init applies cross-window config updates and switches locale', async () => {
    const listeners = new Map<string, (event: { payload: unknown }) => void>()
    vi.mocked(emit).mockResolvedValue(undefined)
    const { listen } = await import('@tauri-apps/api/event')
    vi.mocked(listen).mockImplementation(async (eventName, handler) => {
      listeners.set(eventName, handler as (event: { payload: unknown }) => void)
      return () => {}
    })
    const store = useConfigStore()

    await store.init()
    listeners.get('config:update')?.({
      payload: {
        audio_source: 'microphone',
        macos_audio_backend: 'screen_capture_kit',
        source_language: null,
        translation_enabled: false,
        target_language: 'en',
        caption_style: { font_size: 1.5 },
        ui_language: 'ja',
        chunk_ms: 100,
        vad_enabled: false,
        max_end_silence_ms: 800,
      },
    })

    expect(store.config.audio_source).toBe('microphone')
    expect(store.config.caption_style.font_size).toBe(1.5)
    expect(getLang()).toBe('ja')
  })

  test('setApiKey sets hasApiKey true when key_status confirms storage', async () => {
    vi.mocked(invoke)
      .mockResolvedValueOnce(undefined) // key_set
      .mockResolvedValueOnce(true)      // key_status
    const store = useConfigStore()

    await store.setApiKey('sk-test-123')

    expect(store.hasApiKey).toBe(true)
    expect(store.keyError).toBeNull()
  })

  test('setApiKey sets hasApiKey false when key_status returns false', async () => {
    vi.mocked(invoke)
      .mockResolvedValueOnce(undefined) // key_set
      .mockResolvedValueOnce(false)     // key_status
    const store = useConfigStore()

    await store.setApiKey('sk-test-123')

    expect(store.hasApiKey).toBe(false)
    expect(store.keyError).toBeNull()
  })

  test('setApiKey stores error message and does not set hasApiKey when key_set throws', async () => {
    vi.mocked(invoke).mockRejectedValueOnce(new Error('Keychain access denied'))
    const store = useConfigStore()

    await store.setApiKey('sk-test-123')

    expect(store.keyError).toBe('Keychain access denied')
    expect(store.hasApiKey).toBe(false)
  })

  test('setApiKey clears previous keyError on retry', async () => {
    vi.mocked(invoke)
      .mockRejectedValueOnce(new Error('first error'))
    const store = useConfigStore()
    await store.setApiKey('sk-test-123')
    expect(store.keyError).toBe('first error')

    vi.mocked(invoke)
      .mockResolvedValueOnce(undefined)
      .mockResolvedValueOnce(true)
    await store.setApiKey('sk-test-456')

    expect(store.keyError).toBeNull()
    expect(store.hasApiKey).toBe(true)
  })

  test('deleteApiKey sets hasApiKey false and clears keyError on success', async () => {
    vi.mocked(invoke).mockResolvedValueOnce(undefined)
    const store = useConfigStore()

    await store.deleteApiKey()

    expect(store.hasApiKey).toBe(false)
    expect(store.keyError).toBeNull()
  })

  test('deleteApiKey sets keyError when key_delete throws', async () => {
    vi.mocked(invoke).mockRejectedValueOnce(new Error('Keychain locked'))
    const store = useConfigStore()

    await store.deleteApiKey()

    expect(store.keyError).toBe('Keychain locked')
  })

  test('load keeps the app usable when key_status fails', async () => {
    vi.mocked(invoke)
      .mockResolvedValueOnce({
        audio_source: 'microphone',
        macos_audio_backend: 'screen_capture_kit',
        source_language: 'ja',
        translation_enabled: true,
        target_language: 'en',
        caption_style: { font_size: 1.3 },
        ui_language: 'en',
        chunk_ms: 200,
        vad_enabled: true,
        max_end_silence_ms: 900,
      })
      .mockRejectedValueOnce(new Error('Keychain locked'))
    const store = useConfigStore()

    await store.load()

    expect(store.config.audio_source).toBe('microphone')
    expect(store.config.caption_style.font_size).toBe(1.3)
    expect(store.hasApiKey).toBe(false)
    expect(store.keyError).toBe('Keychain locked')
  })
})
