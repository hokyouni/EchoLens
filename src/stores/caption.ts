import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { ref } from 'vue'

import type { CaptionItem } from '../types'

function findLastSentenceIndex(log: CaptionItem[], sentenceId: number) {
  for (let index = log.length - 1; index >= 0; index -= 1) {
    if (log[index].sentence_id === sentenceId) {
      return index
    }
  }

  return -1
}

function findPreviousCompleteSentence(log: CaptionItem[], sentenceId: number) {
  for (let index = log.length - 1; index >= 0; index -= 1) {
    const item = log[index]

    if (item.sentence_id < sentenceId && item.sentence_end) {
      return item
    }
  }

  return null
}

export const useCaptionStore = defineStore('caption', () => {
  const log = ref<CaptionItem[]>([])
  const current = ref<CaptionItem | null>(null)
  const previous = ref<CaptionItem | null>(null)
  const initialized = ref(false)

  function updateFromEvent(item: CaptionItem) {
    const existingIndex = findLastSentenceIndex(log.value, item.sentence_id)
    const isNewSentence = existingIndex < 0

    if (isNewSentence) {
      log.value.push(item)
    } else {
      log.value[existingIndex] = item
    }

    current.value = item

    if (isNewSentence || item.sentence_end) {
      previous.value = findPreviousCompleteSentence(log.value, item.sentence_id)
    }
  }

  async function clear() {
    await invoke('caption_log_clear')
    log.value = []
    current.value = null
    previous.value = null
  }

  async function exportSrt() {
    return invoke<string>('caption_export_srt')
  }

  async function exportJson() {
    return invoke<string>('caption_export_json')
  }

  async function init() {
    if (initialized.value) {
      return
    }

    initialized.value = true

    await listen<CaptionItem>('caption:update', (event) => {
      updateFromEvent(event.payload)
    })
  }

  return {
    log,
    current,
    previous,
    updateFromEvent,
    clear,
    exportSrt,
    exportJson,
    init,
  }
})
