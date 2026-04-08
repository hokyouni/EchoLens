import { listen } from '@tauri-apps/api/event'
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

    await listen<LogEntry>('debug:log', (event) => {
      addLog(event.payload)
    })

    await listen<number>('audio:level', (event) => {
      audioLevel.value = event.payload
    })
  }

  return {
    logs,
    audioLevel,
    addLog,
    clearLogs,
    init,
  }
})
