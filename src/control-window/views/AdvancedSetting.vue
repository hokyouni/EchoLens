<template>
  <div class="advanced-page">
    <!-- Hero Card -->
    <section class="hero-surface">
      <span class="eyebrow">{{ t('settings.advanced') }}</span>
      <h1 class="hero-title">{{ t('advancedView.heroTitle') }}</h1>
      <p class="hero-subtitle">{{ t('advancedView.heroDescription') }}</p>
    </section>

    <!-- Settings Grid -->
    <section class="settings-grid">
      <!-- Stream Settings Card -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('advancedView.stream') }}</span>
        <h2 class="panel-title">{{ t('settings.chunkMs') }}</h2>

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
          <span class="range-value">{{ configStore.config.chunk_ms }}ms</span>
        </div>
        <p class="panel-note">{{ t('advancedView.chunkDescription') }}</p>
      </article>

      <!-- VAD Filter Card -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('advancedView.filter') }}</span>
        <h2 class="panel-title">{{ t('settings.vad') }}</h2>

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

      <!-- macOS Backend Card -->
      <article v-if="isMacos" class="panel-card">
        <span class="panel-kicker">{{ t('advancedView.macos') }}</span>
        <h2 class="panel-title">{{ t('settings.macBackend') }}</h2>

        <div class="field">
          <label class="field-label">{{ t('advancedView.audioBackend') }}</label>
          <select v-model="configStore.config.macos_audio_backend" class="control-select" @change="configStore.save()">
            <option value="screen_capture_kit">{{ t('settings.sckit') }}</option>
            <option value="black_hole">{{ t('settings.blackhole') }}</option>
          </select>
        </div>
        <p class="panel-note">{{ t('advancedView.macDescription') }}</p>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'

const configStore = useConfigStore()
const { t } = useI18n()
const isMacos = navigator.platform.toLowerCase().includes('mac')

function toggleVad() {
  configStore.config.vad_enabled = !configStore.config.vad_enabled
  void configStore.save()
}
</script>

<style scoped>
.advanced-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

/* ── Hero Surface ── */
.hero-surface {
  padding: var(--space-6);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.eyebrow,
.panel-kicker {
  display: block;
  font-size: var(--text-2xs);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--md-sys-color-on-surface-variant);
  margin-bottom: var(--space-1);
}

.hero-title,
.panel-title {
  margin: 0 0 var(--space-1);
  font-size: var(--text-xl);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.hero-subtitle,
.panel-note {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
  line-height: 1.6;
}

/* ── Settings Grid ── */
.settings-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-5);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

/* ── Range Controls ── */
.range-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.range-label {
  min-width: 80px;
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
}

.range-input {
  flex: 1;
  accent-color: var(--md-sys-color-primary);
}

.range-value {
  min-width: 72px;
  text-align: right;
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--md-sys-color-primary);
}

/* ── Toggle Switch ── */
.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.toggle-label {
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface);
}

.toggle-switch {
  position: relative;
  width: 52px;
  height: 32px;
  border: none;
  border-radius: 999px;
  background: var(--md-sys-color-surface-variant);
  cursor: pointer;
  transition: background 0.2s ease;
}

.toggle-switch:hover {
  background: color-mix(in srgb, var(--md-sys-color-surface-variant) 90%, var(--md-sys-color-on-surface));
}

.toggle-switch.active {
  background: var(--md-sys-color-primary);
}

.toggle-thumb {
  position: absolute;
  top: 4px;
  left: 4px;
  width: 24px;
  height: 24px;
  border-radius: 999px;
  background: var(--md-sys-color-outline);
  transition: transform 0.2s ease, background 0.2s ease;
}

.toggle-switch.active .toggle-thumb {
  transform: translateX(20px);
  background: var(--md-sys-color-on-primary);
}

/* ── Form Controls ── */
.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.field-label {
  font-size: var(--text-sm);
  font-weight: 500;
  color: var(--md-sys-color-on-surface-variant);
}

.control-select {
  min-height: var(--input-h-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--md-sys-color-outline);
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
  cursor: pointer;
  transition: border-color 0.15s ease;
}

.control-select:hover {
  border-color: var(--md-sys-color-on-surface);
}

.control-select:focus {
  outline: 2px solid var(--md-sys-color-primary);
  outline-offset: 2px;
}

/* ── Responsive ── */
@media (max-width: 600px) {
  .settings-grid {
    grid-template-columns: 1fr;
  }

  .range-row {
    flex-wrap: wrap;
  }

  .range-label {
    width: 100%;
  }
}
</style>
