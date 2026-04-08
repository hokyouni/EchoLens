<script setup lang="ts">
import { onMounted, computed, ref } from 'vue'
import { useDebugStore } from '../../stores/debug'
import { useI18n } from '../../i18n'

const debugStore = useDebugStore()
const { t } = useI18n()

type LevelFilter = 'all' | 'info' | 'warn' | 'error'
const LEVELS: LevelFilter[] = ['all', 'info', 'warn', 'error']

const levelFilter = ref<LevelFilter>('all')

const filteredLogs = computed(() => {
  const logs = debugStore.logs.map((log) => ({
    ...log,
    time: new Date(log.ts).toLocaleTimeString(),
  }))
  if (levelFilter.value === 'all') return logs
  return logs.filter((log) => log.level === levelFilter.value)
})

function copyAll() {
  const text = filteredLogs.value
    .map((l) => `[${l.level}] ${new Date(l.ts).toISOString()}: ${l.msg}`)
    .join('\n')
  navigator.clipboard.writeText(text)
}

onMounted(() => {
  debugStore.init()
})
</script>

<template>
  <div class="debug-page">
    <header class="debug-header">
      <h1>{{ t('debug.title') }}</h1>
      <div class="debug-filters">
        <button
          v-for="level in LEVELS"
          :key="level"
          :class="{ active: levelFilter === level }"
          @click="levelFilter = level"
        >
          {{ level === 'all' ? t('debug.all') : level }}
        </button>
      </div>
      <div class="debug-actions">
        <button @click="debugStore.clearLogs">{{ t('debug.clear') }}</button>
        <button @click="copyAll">{{ t('debug.copyAll') }}</button>
      </div>
    </header>
    <div class="log-list">
      <div
        v-for="(log, i) in filteredLogs"
        :key="i"
        class="log-entry"
        :class="`log-${log.level}`"
      >
        <span class="log-time">{{ log.time }}</span>
        <span class="log-level">[{{ log.level }}]</span>
        <span class="log-msg">{{ log.msg }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.debug-page {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.debug-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.debug-header h1 {
  font-size: 1.25rem;
  font-weight: 600;
}

.debug-filters {
  display: flex;
  gap: 4px;
}

.debug-filters button {
  padding: 4px 10px;
  border-radius: 4px;
  border: 1px solid rgba(0, 0, 0, 0.1);
  background: white;
  cursor: pointer;
  font-size: 12px;
  text-transform: capitalize;
}

.debug-filters button.active {
  background: #333;
  color: white;
}

.debug-actions {
  display: flex;
  gap: 8px;
}

.debug-actions button {
  padding: 6px 12px;
  border-radius: 6px;
  border: 1px solid rgba(0, 0, 0, 0.1);
  background: white;
  cursor: pointer;
}

.log-list {
  flex: 1;
  overflow-y: auto;
  font-family: monospace;
  font-size: 12px;
  background: #1a1a1a;
  border-radius: 8px;
  padding: 12px;
}

.log-entry {
  padding: 4px 0;
  display: flex;
  gap: 8px;
}

.log-info { color: #ccc; }
.log-warn { color: #f5a623; }
.log-error { color: #ff5f56; }

.log-time {
  color: #666;
  flex-shrink: 0;
}

.log-level {
  flex-shrink: 0;
  width: 60px;
}
</style>
