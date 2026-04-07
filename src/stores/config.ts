import { invoke } from '@tauri-apps/api/core'
import { emit, listen } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { ref } from 'vue'

import { setLang, type Lang } from '../i18n'
import type { AppConfig, CaptionStyle } from '../types'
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

export const useConfigStore = defineStore('config', () => {
  const config = ref<AppConfig>({
    ...DEFAULT_CONFIG,
    caption_style: { ...DEFAULT_CAPTION_STYLE },
  })
  const hasApiKey = ref(false)
  const keyError = ref<string | null>(null)
  const initialized = ref(false)

  async function load() {
    config.value = await invoke<AppConfig>('config_get')
    hasApiKey.value = await invoke<boolean>('key_status')
    setLang(config.value.ui_language as Lang)
  }

  async function save() {
    await invoke('config_set', { config: config.value })
    await emit('style:update', config.value.caption_style)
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
      hasApiKey.value = await invoke<boolean>('key_status')
    } catch (err) {
      keyError.value = err instanceof Error ? err.message : String(err)
    }
  }

  async function deleteApiKey() {
    keyError.value = null
    try {
      await invoke('key_delete')
      hasApiKey.value = false
    } catch (err) {
      keyError.value = err instanceof Error ? err.message : String(err)
    }
  }

  async function init() {
    if (initialized.value) {
      return
    }

    initialized.value = true

    await listen<CaptionStyle>('style:update', (event) => {
      config.value.caption_style = {
        ...config.value.caption_style,
        ...event.payload,
      }
    })
  }

  return {
    config,
    hasApiKey,
    keyError,
    load,
    save,
    updateCaptionStyle,
    setApiKey,
    deleteApiKey,
    init,
  }
})
