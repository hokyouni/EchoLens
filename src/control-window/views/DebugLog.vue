<template>
  <div class="debug-page">
    <!-- Overlay State Surface -->
    <section class="overlay-surface">
      <h2 class="overlay-title">{{ t('debug.overlayTitle') }}</h2>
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

    <!-- Debug Log Surface -->
    <section class="log-surface">
      <header class="log-header">
        <h1 class="log-title">{{ t('debug.title') }}</h1>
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
  </div>
</template>

<script setup lang="ts">
import { onMounted, computed, ref } from 'vue'
import { useDebugStore } from '../../stores/debug'
import { useI18n } from '../../i18n'
import { useOverlayStore } from '../../stores/overlay'
import M3Icon from '../icons/M3Icon.vue'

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

<style scoped>
.debug-page {
  display: flex;
  flex-direction: column;
  height: 100%;
  gap: var(--space-4);
}

/* ── Overlay State Surface ── */
.overlay-surface {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-4);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.overlay-title {
  margin: 0;
  font-size: var(--text-md);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.overlay-grid {
  display: grid;
  gap: var(--space-2);
  grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
}

.overlay-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.overlay-label {
  font-size: var(--text-xs);
  color: var(--md-sys-color-on-surface-variant);
}

.overlay-value {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
  font-family: var(--font-mono);
}

.overlay-value.error {
  color: var(--md-sys-color-error);
}

.overlay-events {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  padding-top: var(--space-2);
  border-top: 1px solid var(--md-sys-color-outline-variant);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
}

.overlay-event {
  display: flex;
  gap: var(--space-2);
  color: var(--md-sys-color-on-surface-variant);
}

.event-time {
  color: var(--md-sys-color-outline);
}

.event-action {
  color: var(--md-sys-color-primary);
}

.event-error {
  color: var(--md-sys-color-error);
}

/* ── Log Surface ── */
.log-surface {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.log-header {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-4);
  border-bottom: 1px solid var(--md-sys-color-outline-variant);
}

.log-title {
  margin: 0;
  font-size: var(--text-md);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.log-filters {
  display: flex;
  gap: var(--space-1);
  flex: 1;
}

.filter-btn {
  padding: var(--space-1) var(--space-3);
  border-radius: 999px;
  border: 1px solid var(--md-sys-color-outline-variant);
  background: transparent;
  color: var(--md-sys-color-on-surface-variant);
  cursor: pointer;
  font-size: var(--text-xs);
  font-family: inherit;
  text-transform: capitalize;
  transition: background 0.15s ease, border-color 0.15s ease;
}

.filter-btn:hover {
  background: var(--state-hover);
}

.filter-btn.active {
  background: var(--md-sys-color-primary);
  border-color: transparent;
  color: var(--md-sys-color-on-primary);
}

.log-actions {
  display: flex;
  gap: var(--space-2);
}

.btn-tonal,
.btn-outlined {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  min-height: var(--btn-h-sm);
  padding: 0 var(--btn-px-sm);
  border-radius: var(--radius-md);
  border: none;
  font-family: inherit;
  font-size: var(--text-xs);
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease;
}

.btn-tonal {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.btn-outlined {
  background: transparent;
  border: 1px solid var(--md-sys-color-outline);
  color: var(--md-sys-color-primary);
}

.btn-outlined:hover {
  background: var(--state-hover);
}

.log-body {
  flex: 1;
  overflow-y: auto;
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  background: var(--md-sys-color-surface-container-highest);
  padding: var(--space-3);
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
  padding: var(--space-1) 0;
  display: flex;
  gap: var(--space-2);
}

.log-info { color: var(--md-sys-color-on-surface-variant); }
.log-warn { color: var(--md-sys-color-tertiary); }
.log-error { color: var(--md-sys-color-error); }

.log-time {
  color: var(--md-sys-color-outline);
  flex-shrink: 0;
}

.log-level {
  flex-shrink: 0;
  width: 50px;
}

.log-msg {
  flex: 1;
  word-break: break-word;
}

/* ── Responsive ── */
@media (max-width: 840px) {
  .log-header {
    flex-wrap: wrap;
  }

  .log-actions {
    width: 100%;
    justify-content: flex-end;
  }
}
</style>
