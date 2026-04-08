import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface LogEntry {
  level: 'info' | 'warn' | 'error'
  msg: string
  ts: number
}

export const useDebugStore = defineStore('debug', () => {
  const logs = ref<LogEntry[]>([])
  const audioLevel = ref(0)
  const initialized = ref(false)
  const unlisteners: UnlistenFn[] = []

  const MAX_LOGS = 500

  function addLog(entry: LogEntry) {
    logs.value.push(entry)
    if (logs.value.length > MAX_LOGS) {
      logs.value.shift()
    }
  }

  function clearLogs() {
    logs.value = []
  }

  async function init() {
    if (initialized.value) return
    initialized.value = true

    const unlisten1 = await listen<LogEntry>('debug:log', (event) => {
      addLog(event.payload)
    })
    unlisteners.push(unlisten1)

    const unlisten2 = await listen<number>('audio:level', (event) => {
      audioLevel.value = event.payload
    })
    unlisteners.push(unlisten2)
  }

  function cleanup() {
    unlisteners.forEach((fn) => fn())
    unlisteners.length = 0
    initialized.value = false
  }

  return {
    logs,
    audioLevel,
    addLog,
    clearLogs,
    init,
    cleanup,
  }
})
