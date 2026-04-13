<template>
  <div class="dashboard">
    <!-- Hero Status Surface -->
    <section class="hero-surface">
      <div class="hero-header">
        <span class="status-chip" :class="engineStore.status">
          <M3Icon :name="statusIcon" :size="16" />
          <span>{{ t(`engine.${engineStore.status}`) }}</span>
        </span>
        <div v-if="engineStore.isRunning" class="vu-meter">
          <span v-for="i in 5" :key="i" class="vu-bar" :class="{ active: i <= vuLevel + 1 }" />
        </div>
      </div>

      <div class="hero-body">
        <div class="hero-info">
          <h1 class="hero-title">{{ heroTitle }}</h1>
          <p class="hero-subtitle">{{ heroSubtitle }}</p>
        </div>
        <div class="hero-actions">
          <button
            v-if="!engineStore.isRunning && !engineStore.isBusy"
            data-testid="btn-start"
            class="btn-filled"
            :disabled="startBlockedByUnsupportedAudio"
            @click="engineStore.start()"
          >
            <M3Icon name="play_arrow" :size="20" />
            <span>{{ t('engine.start') }}</span>
          </button>
          <button
            v-else-if="engineStore.isRunning"
            data-testid="btn-stop"
            class="btn-tonal"
            @click="engineStore.stop()"
          >
            <M3Icon name="stop" :size="20" />
            <span>{{ t('engine.stop') }}</span>
          </button>
          <button v-else class="btn-tonal" disabled>
            <M3Icon name="hourglass_empty" :size="20" />
            <span>{{ t(`engine.${engineStore.status}`) }}</span>
          </button>
          <button data-testid="btn-overlay-toggle" class="btn-outlined" @click="toggleCaptionWindow()">
            <M3Icon :name="overlayStore.visible ? 'visibility_off' : 'visibility'" :size="20" />
            <span>{{ overlayToggleLabel }}</span>
          </button>
        </div>
      </div>

      <!-- Blocked / Error State -->
      <div v-if="engineStore.errorMessage" class="hero-alert error">
        <M3Icon name="error" :size="20" />
        <span class="alert-text">{{ engineStore.errorMessage }}</span>
        <button class="ghost-btn" @click="engineStore.clearError()">{{ t('common.close') }}</button>
      </div>
      <div v-else-if="micPermission === 'denied'" class="hero-alert warning">
        <M3Icon name="warning" :size="20" />
        <span class="alert-text">{{ t('mic.permissionDenied') }}</span>
      </div>
      <div v-else-if="showWindowsSystemAudioWarning" class="hero-alert warning">
        <M3Icon name="warning" :size="20" />
        <span class="alert-text">{{ t('windows.systemAudioNotSupported') }}</span>
      </div>
    </section>

    <!-- Runtime Controls Row -->
    <section class="controls-row">
      <div class="control-card">
        <label class="control-label">{{ t('audio.source') }}</label>
        <select v-model="configStore.config.audio_source" class="control-select" @change="configStore.save()">
          <option value="system_output" :disabled="isWindows">
            {{ isWindows ? `${t('audio.system')} · ${t('common.unsupported')}` : t('audio.system') }}
          </option>
          <option value="microphone">{{ t('audio.mic') }}</option>
        </select>
      </div>
      <div class="control-card">
        <label class="control-label">{{ t('lang.source') }}</label>
        <select v-model="configStore.config.source_language" class="control-select" @change="configStore.save()">
          <option :value="null">{{ t('lang.auto') }}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
          <option value="ja">日本語</option>
          <option value="ko">한국어</option>
        </select>
      </div>
      <div class="control-card">
        <label class="control-label">{{ t('lang.target') }}</label>
        <select v-model="configStore.config.target_language" class="control-select" @change="onTranslationChange()">
          <option value="">{{ t('lang.none') }}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
          <option value="ja">日本語</option>
          <option value="ko">한국어</option>
        </select>
      </div>
    </section>

    <!-- Readiness Row -->
    <section class="readiness-row">
      <div class="readiness-chip" :class="{ ready: configStore.hasApiKey }">
        <M3Icon :name="configStore.hasApiKey ? 'check_circle' : 'error'" :size="18" />
        <span>API Key {{ configStore.hasApiKey ? t('common.ready') : t('common.notConfigured') }}</span>
      </div>
      <div class="readiness-chip" :class="{ ready: audioSourceReady }">
        <M3Icon :name="audioSourceReady ? 'check_circle' : 'error'" :size="18" />
        <span>{{ audioSourceSummary }}</span>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'

import { invoke } from '@tauri-apps/api/core'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import { useDebugStore } from '../../stores/debug'
import { useEngineStore } from '../../stores/engine'
import { useOverlayStore } from '../../stores/overlay'
import M3Icon from '../icons/M3Icon.vue'

const engineStore = useEngineStore()
const configStore = useConfigStore()
const debugStore = useDebugStore()
const overlayStore = useOverlayStore()
const { t } = useI18n()

const micPermission = ref<'granted' | 'denied' | 'not_determined'>('granted')

const isWindows = navigator.platform.toLowerCase().includes('win')
const isMacos = navigator.platform.toLowerCase().includes('mac')

const showWindowsSystemAudioWarning = computed(() => {
  return isWindows && configStore.config.audio_source === 'system_output'
})

const startBlockedByUnsupportedAudio = computed(() => showWindowsSystemAudioWarning.value)

const audioSourceReady = computed(() => {
  if (showWindowsSystemAudioWarning.value) {
    return false
  }

  if (configStore.config.audio_source === 'microphone') {
    return true
  }

  if (isMacos) {
    return configStore.config.macos_audio_backend === 'screen_capture_kit'
  }

  return true
})

const audioSourceSummary = computed(() => {
  if (configStore.config.audio_source === 'microphone') {
    return t('control.audioReadyMicrophone')
  }

  if (showWindowsSystemAudioWarning.value) {
    return `${t('audio.system')} · ${t('common.unsupported')}`
  }

  if (isMacos) {
    const backendLabel = configStore.config.macos_audio_backend === 'black_hole'
      ? t('settings.blackhole')
      : t('settings.sckit')
    return `${t('control.audioReadySystem')} · ${backendLabel}`
  }

  return t('control.audioReadySystem')
})

const vuLevel = computed(() => {
  const level = debugStore.audioLevel
  if (level < 0.1) return 0
  if (level < 0.25) return 1
  if (level < 0.5) return 2
  if (level < 0.75) return 3
  return 4
})

const overlayToggleLabel = computed(() => {
  return overlayStore.visible ? t('control.hideCaptionWindow') : t('control.showCaptionWindow')
})

const statusIcon = computed(() => {
  switch (engineStore.status) {
    case 'running':
      return 'check_circle'
    case 'starting':
    case 'stopping':
      return 'hourglass_empty'
    default:
      return 'stop'
  }
})

const heroTitle = computed(() => {
  if (engineStore.isRunning) {
    return t('engine.running')
  }
  if (engineStore.isBusy) {
    return t(`engine.${engineStore.status}`)
  }
  if (!configStore.hasApiKey) {
    return t('control.notReady')
  }
  if (startBlockedByUnsupportedAudio.value) {
    return t('control.notReady')
  }
  return t('control.readyToStart')
})

const heroSubtitle = computed(() => {
  if (engineStore.isRunning) {
    return t('control.runningSubtitle')
  }
  if (!configStore.hasApiKey) {
    return t('control.missingApiKey')
  }
  if (startBlockedByUnsupportedAudio.value) {
    return t('windows.systemAudioNotSupported')
  }
  return t('control.readySubtitle')
})

function onTranslationChange() {
  configStore.config.translation_enabled = configStore.config.target_language !== ''
  void configStore.save()
}

async function toggleCaptionWindow() {
  if (overlayStore.visible) {
    await overlayStore.hide('user')
  } else {
    await overlayStore.show('user')
  }
}

onMounted(async () => {
  await debugStore.init()
  try {
    micPermission.value = await invoke<string>('check_mic_permission') as 'granted' | 'denied' | 'not_determined'
  } catch {
    micPermission.value = 'granted'
  }
})
</script>

<style scoped>
.dashboard {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  width: 100%;
}

/* ── Hero Status Surface ── */
.hero-surface {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  padding: var(--space-5);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.hero-header {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.status-chip {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  min-height: 32px;
  padding: 0 var(--space-3);
  border-radius: 999px;
  font-size: var(--text-sm);
  font-weight: 600;
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.status-chip.running {
  background: color-mix(in srgb, #5b7652 14%, transparent);
  color: #5b7652;
}

.status-chip.stopped {
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-outline);
}

.status-chip.starting,
.status-chip.stopping {
  background: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
}

.vu-meter {
  display: flex;
  gap: 2px;
}

.vu-bar {
  width: 6px;
  height: 16px;
  background: var(--md-sys-color-outline-variant);
  border-radius: 2px;
  transition: background 0.1s ease;
}

.vu-bar.active {
  background: var(--md-sys-color-primary);
}

.hero-body {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  flex-wrap: wrap;
}

.hero-info {
  flex: 1;
  min-width: 200px;
}

.hero-title {
  margin: 0 0 var(--space-1);
  font-size: var(--text-xl);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.hero-subtitle {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
}

.hero-actions {
  display: flex;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.btn-filled,
.btn-tonal,
.btn-outlined {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: var(--radius-md);
  border: none;
  font-family: inherit;
  font-size: var(--text-sm);
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease, box-shadow 0.15s ease;
}

.btn-filled {
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
  box-shadow: var(--elevation-1);
}

.btn-filled:hover:enabled {
  box-shadow: var(--elevation-2);
}

.btn-filled:disabled {
  opacity: 0.5;
  cursor: default;
}

.btn-tonal {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.btn-tonal:hover {
  background: color-mix(in srgb, var(--md-sys-color-secondary-container) 90%, var(--md-sys-color-on-secondary-container));
}

.btn-outlined {
  background: transparent;
  border: 1px solid var(--md-sys-color-outline);
  color: var(--md-sys-color-primary);
}

.btn-outlined:hover {
  background: var(--state-hover);
}

.ghost-btn {
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font-size: var(--text-sm);
  padding: 0 var(--space-2);
}

.hero-alert {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius-md);
  font-size: var(--text-sm);
}

.hero-alert.error {
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}

.hero-alert.warning {
  background: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
}

.alert-text {
  flex: 1;
}

/* ── Controls Row ── */
.controls-row {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--space-3);
}

.control-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-4);
  border-radius: var(--radius-lg);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.control-label {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--md-sys-color-on-surface-variant);
}

.control-select {
  min-height: var(--input-h-md);
  padding: 0 var(--input-px);
  border-radius: var(--radius-md);
  border: 1px solid var(--md-sys-color-outline);
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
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

/* ── Readiness Row ── */
.readiness-row {
  display: flex;
  gap: var(--space-3);
  flex-wrap: wrap;
  padding: var(--space-4);
  border-radius: var(--radius-lg);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.readiness-chip {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  background: var(--md-sys-color-surface-container-high);
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
  flex: 1;
  min-width: 160px;
}

.readiness-chip.ready {
  background: color-mix(in srgb, #5b7652 12%, transparent);
  color: var(--md-sys-color-on-surface);
}

/* ── Responsive ── */
@media (max-width: 840px) {
  .controls-row {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 600px) {
  .controls-row {
    grid-template-columns: 1fr;
  }

  .hero-body {
    flex-direction: column;
    align-items: flex-start;
  }

  .hero-actions {
    width: 100%;
  }

  .hero-actions button {
    flex: 1;
    justify-content: center;
  }
}
</style>
