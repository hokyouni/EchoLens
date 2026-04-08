import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

import type { EngineStatus } from '../types'

function normalizeError(error: unknown) {
  return error instanceof Error ? error.message : String(error)
}

export const useEngineStore = defineStore('engine', () => {
  const status = ref<EngineStatus>('stopped')
  const errorMessage = ref('')
  const initialized = ref(false)

  const isRunning = computed(() => status.value === 'running')
  const isBusy = computed(
    () => status.value === 'starting' || status.value === 'stopping',
  )

  function setStatus(nextStatus: EngineStatus) {
    status.value = nextStatus
  }

  function clearError() {
    errorMessage.value = ''
  }

  async function start() {
    clearError()

    try {
      await invoke('engine_start')
    } catch (error) {
      errorMessage.value = String(error)
    }
  }

  async function stop() {
    clearError()

    try {
      await invoke('engine_stop')
    } catch (error) {
      errorMessage.value = String(error)
    }
  }

  async function init() {
    if (initialized.value) {
      return
    }

    initialized.value = true

    await listen<string>('engine:status', (event) => {
      setStatus(event.payload as EngineStatus)
    })

    await listen<string>('engine:error', (event) => {
      errorMessage.value = event.payload
    })

    try {
      setStatus(await invoke<EngineStatus>('engine_status'))
    } catch (error) {
      errorMessage.value = normalizeError(error)
    }
  }

  return {
    status,
    errorMessage,
    isRunning,
    isBusy,
    setStatus,
    clearError,
    start,
    stop,
    init,
  }
})
