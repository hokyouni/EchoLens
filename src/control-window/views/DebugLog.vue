<script setup lang="ts">
import { onMounted, computed, ref } from 'vue'
import { useDebugStore } from '../../stores/debug'
import { useI18n } from '../../i18n'
import { useOverlayStore } from '../../stores/overlay'

const debugStore = useDebugStore()
const overlayStore = useOverlayStore()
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
    <section class="overlay-card">
      <h2>{{ t('debug.overlayTitle') }}</h2>
      <div class="overlay-grid">
        <div><span>visible</span><strong>{{ overlayStore.state.visible }}</strong></div>
        <div><span>manual_hidden_this_run</span><strong>{{ overlayStore.state.manual_hidden_this_run }}</strong></div>
        <div><span>click_through</span><strong>{{ overlayStore.state.click_through }}</strong></div>
        <div><span>always_on_top</span><strong>{{ overlayStore.state.always_on_top }}</strong></div>
        <div><span>engine_starting</span><strong>{{ overlayStore.state.engine_starting }}</strong></div>
        <div><span>engine_running</span><strong>{{ overlayStore.state.engine_running }}</strong></div>
        <div><span>last_action</span><strong>{{ overlayStore.state.last_action ?? 'null' }}</strong></div>
        <div><span>last_error</span><strong>{{ overlayStore.state.last_error ?? 'null' }}</strong></div>
      </div>
      <div class="overlay-events">
        <div v-for="event in overlayStore.events" :key="`${event.ts}-${event.action}`" class="overlay-event">
          {{ new Date(event.ts).toLocaleTimeString() }} {{ event.action }} {{ event.error ?? '' }}
        </div>
      </div>
    </section>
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
  gap: 16px;
}

.overlay-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
  border-radius: 8px;
  border: 1px solid rgba(0, 0, 0, 0.1);
  background: white;
}

.overlay-card h2 {
  margin: 0;
  font-size: 1rem;
}

.overlay-grid {
  display: grid;
  gap: 8px;
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
}

.overlay-grid div {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.overlay-grid span {
  color: #666;
  font-size: 12px;
}

.overlay-events {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-height: 24px;
  font-family: monospace;
  font-size: 12px;
}

.overlay-event {
  color: #333;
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
