<template>
  <div class="advanced-page">
    <section class="page-header">
      <div>
        <span class="eyebrow">{{ t('settings.advanced') }}</span>
        <h1 class="page-title">{{ t('advancedView.heroTitle') }}</h1>
        <p class="page-subtitle">{{ t('advancedView.heroDescription') }}</p>
      </div>
    </section>

    <section class="settings-grid">
      <article class="panel-card panel-card--wide">
        <div class="panel-head">
          <div>
            <span class="panel-kicker">{{ t('advancedView.stream') }}</span>
            <h2 class="panel-title">{{ t('settings.chunkMs') }}</h2>
          </div>
          <span class="panel-value">{{ configStore.config.chunk_ms }}ms</span>
        </div>

        <div class="range-row">
          <span class="range-label">{{ t('settings.chunkMs') }}</span>
          <input
            v-model.number="configStore.config.chunk_ms"
            type="range"
            class="range-input"
            min="50"
            max="500"
            step="50"
            @change="configStore.save()"
          />
        </div>
        <p class="panel-note">{{ t('advancedView.chunkDescription') }}</p>
      </article>

      <article class="panel-card">
        <div class="panel-head">
          <div>
            <span class="panel-kicker">{{ t('advancedView.filter') }}</span>
            <h2 class="panel-title">{{ t('settings.vad') }}</h2>
          </div>
        </div>

        <div class="toggle-row">
          <span class="toggle-label">{{ t('advancedView.vadDescription') }}</span>
          <button
            class="toggle-switch"
            :class="{ active: configStore.config.vad_enabled }"
            :aria-pressed="configStore.config.vad_enabled"
            @click="toggleVad()"
          >
            <span class="toggle-thumb" />
          </button>
        </div>
      </article>

      <article v-if="isMacos" class="panel-card">
        <div class="panel-head">
          <div>
            <span class="panel-kicker">{{ t('advancedView.macos') }}</span>
            <h2 class="panel-title">{{ t('settings.macBackend') }}</h2>
          </div>
        </div>

        <div class="field">
          <label class="field-label">{{ t('advancedView.audioBackend') }}</label>
          <select v-model="configStore.config.macos_audio_backend" class="control-select" @change="configStore.save()">
            <option value="screen_capture_kit">{{ t('settings.sckit') }}</option>
            <option value="black_hole">{{ t('settings.blackhole') }}</option>
          </select>
        </div>
        <p class="panel-note">{{ t('advancedView.macDescription') }}</p>
      </article>

      <article class="panel-card panel-card--wide">
        <div class="panel-head">
          <div>
            <span class="panel-kicker">{{ t('advancedView.adaptiveTitle') }}</span>
            <h2 class="panel-title">{{ t('advancedView.adaptiveTitle') }}</h2>
          </div>
          <span class="latency-badge" :class="latencyBadgeClass">{{ latencyLabel }}</span>
        </div>

        <div class="toggle-row">
          <span class="toggle-label">{{ t('advancedView.adaptiveDescription') }}</span>
          <button
            class="toggle-switch"
            :class="{ active: adaptiveStore.enabled }"
            :aria-pressed="adaptiveStore.enabled"
            @click="toggleAdaptive()"
          >
            <span class="toggle-thumb" />
          </button>
        </div>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, ref } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { useI18n } from '../../i18n'
import { useAdaptiveStore } from '../../stores/adaptive'
import { useConfigStore } from '../../stores/config'
import type { LatencyMetrics } from '../../types'

const configStore = useConfigStore()
const adaptiveStore = useAdaptiveStore()
const { t } = useI18n()
const isMacos = navigator.platform.toLowerCase().includes('mac')

const latencyQuality = ref<string | null>(null)

function toggleVad() {
  configStore.config.vad_enabled = !configStore.config.vad_enabled
  void configStore.save()
}

function toggleAdaptive() {
  adaptiveStore.enabled = !adaptiveStore.enabled
}

const latencyLabel = computed(() => {
  const q = latencyQuality.value
  if (!q) return t('advancedView.latencyNoData')
  const map: Record<string, string> = {
    excellent: t('advancedView.latencyExcellent'),
    good: t('advancedView.latencyGood'),
    degraded: t('advancedView.latencyDegraded'),
    poor: t('advancedView.latencyPoor'),
  }
  return map[q] ?? t('advancedView.latencyNoData')
})

const latencyBadgeClass = computed(() => {
  const q = latencyQuality.value
  if (!q) return 'latency-badge--none'
  return `latency-badge--${q}`
})

let unlisten: UnlistenFn | null = null
listen<LatencyMetrics>('latency:metrics', (event) => {
  latencyQuality.value = event.payload.quality
}).then((fn) => { unlisten = fn })

onUnmounted(() => {
  unlisten?.()
})
</script>

<style scoped>
.advanced-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.eyebrow,
.panel-kicker {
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

.page-subtitle,
.panel-note {
  margin: 8px 0 0;
  font-size: var(--text-sm);
  line-height: 1.65;
  color: var(--md-sys-color-on-surface-variant);
}

.settings-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  padding: var(--space-5);
  border-radius: 22px;
  background: var(--panel-strong);
  border: 1px solid var(--line);
  box-shadow: var(--elevation-1);
}

.panel-card--wide {
  grid-column: span 2;
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-3);
}

.panel-value {
  display: inline-flex;
  align-items: center;
  min-height: 32px;
  padding: 0 12px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--md-sys-color-primary-container) 72%, white);
  color: var(--md-sys-color-primary);
  font-size: var(--text-sm);
  font-weight: 700;
}

.range-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.range-label,
.toggle-label,
.field-label {
  font-size: var(--text-sm);
  font-weight: 700;
  color: var(--md-sys-color-on-surface-variant);
}

.range-label {
  min-width: 92px;
}

.range-input {
  flex: 1;
  accent-color: var(--md-sys-color-primary);
}

.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.toggle-switch {
  position: relative;
  width: 54px;
  height: 32px;
  border: none;
  border-radius: 999px;
  background: rgba(100, 77, 79, 0.16);
  cursor: pointer;
  transition: background 0.2s ease;
}

.toggle-switch.active {
  background: color-mix(in srgb, var(--md-sys-color-primary) 72%, white);
}

.toggle-thumb {
  position: absolute;
  top: 4px;
  left: 4px;
  width: 24px;
  height: 24px;
  border-radius: 999px;
  background: #ffffff;
  box-shadow: 0 2px 10px rgba(49, 24, 27, 0.16);
  transition: transform 0.2s ease;
}

.toggle-switch.active .toggle-thumb {
  transform: translateX(22px);
}

.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.control-select {
  min-height: var(--input-h-md);
  border-radius: 14px;
  border: 1px solid var(--line-strong);
  background: rgba(255, 255, 255, 0.72);
  color: var(--md-sys-color-on-surface);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
  cursor: pointer;
}

.control-select:focus {
  outline: 2px solid color-mix(in srgb, var(--md-sys-color-primary) 32%, transparent);
  outline-offset: 1px;
}

.latency-badge {
  display: inline-flex;
  align-items: center;
  min-height: 32px;
  padding: 0 12px;
  border-radius: 999px;
  font-size: var(--text-sm);
  font-weight: 700;
  white-space: nowrap;
}

.latency-badge--none {
  background: rgba(128, 128, 128, 0.16);
  color: var(--md-sys-color-on-surface-variant);
}

.latency-badge--excellent {
  background: color-mix(in srgb, #4caf50 20%, transparent);
  color: #2e7d32;
}

.latency-badge--good {
  background: color-mix(in srgb, #2196f3 20%, transparent);
  color: #1565c0;
}

.latency-badge--degraded {
  background: color-mix(in srgb, #ff9800 20%, transparent);
  color: #e65100;
}

.latency-badge--poor {
  background: color-mix(in srgb, #f44336 20%, transparent);
  color: #b71c1c;
}

@media (max-width: 860px) {
  .settings-grid {
    grid-template-columns: 1fr;
  }

  .panel-card--wide {
    grid-column: span 1;
  }
}

@media (max-width: 640px) {
  .range-row,
  .toggle-row,
  .panel-head {
    flex-direction: column;
    align-items: flex-start;
  }

  .range-label {
    min-width: 0;
  }
}
</style>
