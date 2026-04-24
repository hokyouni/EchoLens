<template>
  <div class="debug-page">
    <section class="page-header">
      <div>
        <span class="eyebrow">{{ t('nav.debug') }}</span>
        <h1 class="page-title">{{ t('debug.title') }}</h1>
      </div>
      <div class="log-actions">
        <button class="btn-outlined" @click="debugStore.clearLogs">
          <M3Icon name="delete" :size="18" />
          <span>{{ t('debug.clear') }}</span>
        </button>
        <button class="btn-tonal" @click="copyAll">
          <M3Icon name="content_copy" :size="18" />
          <span>{{ t('debug.copyAll') }}</span>
        </button>
      </div>
    </section>

    <section class="debug-grid">
      <section class="overlay-surface">
        <div class="panel-head">
          <h2 class="panel-title">{{ t('debug.overlayTitle') }}</h2>
        </div>
        <div class="overlay-grid">
          <div class="overlay-item">
            <span class="overlay-label">visible</span>
            <strong class="overlay-value">{{ overlayStore.state.visible }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">manual_hidden</span>
            <strong class="overlay-value">{{ overlayStore.state.manual_hidden_this_run }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">click_through</span>
            <strong class="overlay-value">{{ overlayStore.state.click_through }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">always_on_top</span>
            <strong class="overlay-value">{{ overlayStore.state.always_on_top }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">engine_starting</span>
            <strong class="overlay-value">{{ overlayStore.state.engine_starting }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">engine_running</span>
            <strong class="overlay-value">{{ overlayStore.state.engine_running }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">last_action</span>
            <strong class="overlay-value">{{ overlayStore.state.last_action ?? 'null' }}</strong>
          </div>
          <div class="overlay-item">
            <span class="overlay-label">last_error</span>
            <strong class="overlay-value error">{{ overlayStore.state.last_error ?? 'null' }}</strong>
          </div>
        </div>
        <div v-if="overlayStore.events.length > 0" class="overlay-events">
          <div v-for="event in overlayStore.events" :key="`${event.ts}-${event.action}`" class="overlay-event">
            <span class="event-time">{{ new Date(event.ts).toLocaleTimeString() }}</span>
            <span class="event-action">{{ event.action }}</span>
            <span v-if="event.error" class="event-error">{{ event.error }}</span>
          </div>
        </div>
      </section>

      <section class="log-surface">
        <header class="log-header">
          <div class="log-filters">
            <button
              v-for="level in LEVELS"
              :key="level"
              class="filter-btn"
              :class="{ active: levelFilter === level }"
              @click="levelFilter = level"
            >
              {{ level === 'all' ? t('debug.all') : level }}
            </button>
          </div>
        </header>
        <div class="log-body">
          <div v-if="filteredLogs.length === 0" class="log-empty">
            <M3Icon name="terminal" :size="48" />
            <p>{{ t('debug.empty') || 'No debug logs yet.' }}</p>
          </div>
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
      </section>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useDebugStore } from '../../stores/debug'
import { useI18n } from '../../i18n'
import { useOverlayStore } from '../../stores/overlay'
import M3Icon from '../icons/M3Icon.vue'

const debugStore = useDebugStore()
const overlayStore = useOverlayStore()
const { t } = useI18n()

function isTauriRuntimeAvailable() {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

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
  navigator.clipboard.writeText(text).catch(() => {})
}

onMounted(() => {
  if (!isTauriRuntimeAvailable()) {
    return
  }

  debugStore.init()
})
</script>

<style scoped>
.debug-page {
  display: flex;
  flex-direction: column;
  height: 100%;
  gap: var(--space-4);
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.eyebrow {
  display: block;
  margin-bottom: 6px;
  font-size: var(--text-2xs);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--md-sys-color-on-surface-variant);
}

.page-title,
.panel-title {
  margin: 0;
  color: var(--md-sys-color-on-surface);
}

.page-title {
  font-size: clamp(28px, 3vw, 34px);
  line-height: 1.05;
  font-weight: 700;
}

.debug-grid {
  display: grid;
  grid-template-columns: minmax(300px, 0.72fr) minmax(0, 1.28fr);
  gap: var(--space-4);
  min-height: 0;
  flex: 1;
}

.overlay-surface,
.log-surface {
  display: flex;
  flex-direction: column;
  border-radius: 22px;
  background: var(--panel-strong);
  border: 1px solid var(--line);
  box-shadow: var(--elevation-1);
}

.overlay-surface {
  gap: var(--space-4);
  padding: var(--space-5);
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.overlay-grid {
  display: grid;
  gap: var(--space-3);
  grid-template-columns: repeat(auto-fit, minmax(128px, 1fr));
}

.overlay-item {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px 14px;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.5);
}

.overlay-label,
.event-time,
.log-time {
  font-size: var(--text-xs);
  color: var(--md-sys-color-on-surface-variant);
}

.overlay-value {
  font-size: var(--text-sm);
  font-weight: 700;
  color: var(--md-sys-color-on-surface);
  font-family: var(--font-mono);
}

.overlay-value.error,
.event-error,
.log-error {
  color: var(--md-sys-color-error);
}

.overlay-events {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding-top: var(--space-3);
  border-top: 1px solid var(--line);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
}

.overlay-event {
  display: flex;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.event-action {
  color: var(--md-sys-color-primary);
}

.log-header {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-4) var(--space-5);
  border-bottom: 1px solid var(--line);
}

.log-filters,
.log-actions {
  display: flex;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.filter-btn,
.btn-tonal,
.btn-outlined {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  min-height: 38px;
  padding: 0 14px;
  border-radius: 14px;
  border: none;
  font-family: inherit;
  font-size: var(--text-sm);
  font-weight: 700;
  cursor: pointer;
}

.filter-btn {
  background: rgba(255, 255, 255, 0.52);
  color: var(--md-sys-color-on-surface-variant);
}

.filter-btn.active {
  background: color-mix(in srgb, var(--md-sys-color-primary-container) 72%, white);
  color: var(--md-sys-color-primary);
}

.btn-tonal {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.btn-outlined {
  background: rgba(255, 255, 255, 0.5);
  border: 1px solid var(--line-strong);
  color: var(--md-sys-color-primary);
}

.log-body {
  flex: 1;
  overflow-y: auto;
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  padding: var(--space-4) var(--space-5);
}

.log-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--space-2);
  height: 100%;
  color: var(--md-sys-color-on-surface-variant);
}

.log-empty p {
  margin: 0;
}

.log-entry {
  padding: 10px 0;
  display: flex;
  gap: var(--space-2);
  border-bottom: 1px solid color-mix(in srgb, var(--line) 72%, transparent);
}

.log-info { color: var(--md-sys-color-on-surface-variant); }
.log-warn { color: var(--md-sys-color-tertiary); }

.log-level {
  flex-shrink: 0;
  width: 56px;
}

.log-msg {
  flex: 1;
  word-break: break-word;
}

@media (max-width: 980px) {
  .debug-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 720px) {
  .page-header {
    flex-direction: column;
    align-items: flex-start;
  }
}
</style>
