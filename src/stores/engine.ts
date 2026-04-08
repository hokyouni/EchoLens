import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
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
  const unlisteners: UnlistenFn[] = []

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
      errorMessage.value = normalizeError(error)
    }
  }

  async function stop() {
    clearError()

    try {
      await invoke('engine_stop')
    } catch (error) {
      errorMessage.value = normalizeError(error)
    }
  }

  async function init() {
    if (initialized.value) {
      return
    }

    initialized.value = true

    const unlisten1 = await listen<string>('engine:status', (event) => {
      setStatus(event.payload as EngineStatus)
    })
    unlisteners.push(unlisten1)

    const unlisten2 = await listen<string>('engine:error', (event) => {
      errorMessage.value = event.payload
    })
    unlisteners.push(unlisten2)

    try {
      setStatus(await invoke<EngineStatus>('engine_status'))
    } catch (error) {
      errorMessage.value = normalizeError(error)
    }
  }

  function cleanup() {
    unlisteners.forEach((fn) => fn())
    unlisteners.length = 0
    initialized.value = false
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
    cleanup,
  }
})
