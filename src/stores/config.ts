import { invoke } from '@tauri-apps/api/core'
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { ref } from 'vue'

import { setLang, type Lang } from '../i18n'
import type { AppConfig, CaptionPosition, CaptionStyle } from '../types'
import { DEFAULT_CAPTION_STYLE } from '../types'

const DEFAULT_CONFIG: AppConfig = {
  audio_source: 'system_output',
  macos_audio_backend: 'screen_capture_kit',
  source_language: null,
  translation_enabled: false,
  target_language: 'en',
  caption_style: { ...DEFAULT_CAPTION_STYLE },
  ui_language: 'zh',
  chunk_ms: 100,
  vad_enabled: false,
  max_end_silence_ms: 800,
}

function normalizeLang(lang: string): Lang {
  if (lang === 'en' || lang === 'ja' || lang === 'zh') {
    return lang
  }

  return 'zh'
}

export const useConfigStore = defineStore('config', () => {
  const config = ref<AppConfig>({
    ...DEFAULT_CONFIG,
    caption_style: { ...DEFAULT_CAPTION_STYLE },
  })
  const hasApiKey = ref(false)
  const keyError = ref<string | null>(null)
  const initialized = ref(false)
  const loaded = ref(false)
  const unlisteners: UnlistenFn[] = []

  function normalizeError(error: unknown) {
    return error instanceof Error ? error.message : String(error)
  }

  function applyConfig(nextConfig: AppConfig) {
    config.value = {
      ...DEFAULT_CONFIG,
      ...nextConfig,
      caption_style: {
        ...DEFAULT_CAPTION_STYLE,
        ...nextConfig.caption_style,
      },
    }
    setLang(normalizeLang(config.value.ui_language))
  }

  async function refreshApiKeyStatus() {
    keyError.value = null

    try {
      hasApiKey.value = await invoke<boolean>('key_status')
    } catch (error) {
      hasApiKey.value = false
      keyError.value = normalizeError(error)
    }
  }

  async function load() {
    applyConfig(await invoke<AppConfig>('config_get'))
    loaded.value = true
    await refreshApiKeyStatus()
  }

  async function save() {
    await invoke('config_set', { config: config.value })
    await emit<AppConfig>('config:update', config.value)
    await emit<CaptionPosition>('overlay:position-sync', config.value.caption_style.position)
  }

  async function updateCaptionStyle(style: Partial<CaptionStyle>) {
    config.value.caption_style = {
      ...config.value.caption_style,
      ...style,
    }

    await emit('style:update', config.value.caption_style)
  }

  async function setApiKey(key: string) {
    keyError.value = null

    try {
      await invoke('key_set', { key })
      await refreshApiKeyStatus()
    } catch (error) {
      hasApiKey.value = false
      keyError.value = normalizeError(error)
    }
  }

  async function deleteApiKey() {
    keyError.value = null

    try {
      await invoke('key_delete')
      hasApiKey.value = false
    } catch (error) {
      keyError.value = normalizeError(error)
    }
  }

  async function init() {
    if (initialized.value) {
      return
    }

    initialized.value = true

    const unlisten = await listen<CaptionStyle>('style:update', (event) => {
      config.value.caption_style = {
        ...config.value.caption_style,
        ...event.payload,
      }
    })
    unlisteners.push(unlisten)

    const unlistenConfig = await listen<AppConfig>('config:update', (event) => {
      applyConfig(event.payload)
      loaded.value = true
    })
    unlisteners.push(unlistenConfig)
  }

  function cleanup() {
    unlisteners.forEach((fn) => fn())
    unlisteners.length = 0
    initialized.value = false
  }

  return {
    config,
    hasApiKey,
    keyError,
    loaded,
    load,
    save,
    updateCaptionStyle,
    setApiKey,
    deleteApiKey,
    refreshApiKeyStatus,
    init,
    cleanup,
  }
})
