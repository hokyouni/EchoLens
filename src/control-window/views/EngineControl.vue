<template>
  <div class="dashboard">
    <section class="status-bar">
      <div class="status-left">
        <span class="status-pill" :class="engineStore.status">{{ t(`engine.${engineStore.status}`) }}</span>
        <span class="status-note">API Key {{ configStore.hasApiKey ? '已就绪' : '未配置' }}</span>
        <span class="status-note">字幕窗 {{ overlayStore.visible ? '已显示' : '已隐藏' }}</span>
        <div v-if="engineStore.isRunning" class="vu-meter">
          <span v-for="i in 5" :key="i" class="vu-bar" :class="{ active: i <= vuLevel + 1 }"></span>
        </div>
      </div>
      <div class="status-actions">
        <button
          v-if="!engineStore.isRunning && !engineStore.isBusy"
          data-testid="btn-start"
          class="btn-primary"
          @click="startEngine()"
        >
          ▶ {{ t('engine.start') }}
        </button>
        <button
          v-else-if="engineStore.isRunning"
          data-testid="btn-stop"
          class="btn-secondary"
          @click="engineStore.stop()"
        >
          ⏹ {{ t('engine.stop') }}
        </button>
        <button v-else class="btn-secondary" disabled>
          {{ t(`engine.${engineStore.status}`) }}
        </button>
        <button data-testid="btn-overlay-toggle" class="btn-secondary" @click="toggleCaptionWindow()">
          {{ overlayToggleLabel }}
        </button>
      </div>

      <div v-if="engineStore.errorMessage" class="error-banner">
        <span>{{ engineStore.errorMessage }}</span>
        <button class="ghost-btn" @click="engineStore.clearError()">关闭</button>
      </div>
    </section>

    <div v-if="micPermission === 'denied'" class="mic-banner">
      <span>{{ t('mic.permissionDenied') }}</span>
    </div>

    <div v-if="showScreenRecordingDeniedBanner" class="mic-banner permission-banner">
      <span>{{ t('screenRecording.denied') }}</span>
      <div class="banner-actions">
        <button
          data-testid="btn-request-screen-recording"
          class="ghost-btn"
          :disabled="screenRecordingBusy"
          @click="requestScreenRecordingPermission()"
        >
          {{ t('screenRecording.request') }}
        </button>
        <button class="ghost-btn" :disabled="screenRecordingBusy" @click="refreshScreenRecordingPermission()">
          {{ t('screenRecording.refresh') }}
        </button>
      </div>
    </div>

    <div v-if="showScreenRecordingRestartBanner" class="mic-banner permission-banner">
      <span>{{ t('screenRecording.restartRequired') }}</span>
      <div class="banner-actions">
        <button
          data-testid="btn-restart-app"
          class="ghost-btn"
          :disabled="screenRecordingBusy"
          @click="restartApp()"
        >
          {{ t('screenRecording.restart') }}
        </button>
        <button class="ghost-btn" :disabled="screenRecordingBusy" @click="refreshScreenRecordingPermission()">
          {{ t('screenRecording.refresh') }}
        </button>
      </div>
    </div>

    <div v-if="showWindowsSystemAudioWarning" class="mic-banner">
      <span>{{ t('windows.systemAudioNotSupported') }}</span>
    </div>

    <section class="config-row">
      <div class="config-card">
        <span class="config-label">音频来源</span>
        <select v-model="configStore.config.audio_source" @change="configStore.save()">
          <option value="system_output">{{ t('audio.system') }}</option>
          <option value="microphone">{{ t('audio.mic') }}</option>
        </select>
      </div>
      <div class="config-card">
        <span class="config-label">识别语言</span>
        <select v-model="configStore.config.source_language" @change="configStore.save()">
          <option :value="null">{{ t('lang.auto') }}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
          <option value="ja">日本語</option>
          <option value="ko">한국어</option>
        </select>
      </div>
      <div class="config-card">
        <span class="config-label">翻译目标</span>
        <select v-model="configStore.config.target_language" @change="onTranslationChange()">
          <option value="">{{ t('lang.none') }}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
          <option value="ja">日本語</option>
          <option value="ko">한국어</option>
        </select>
      </div>
    </section>

    <section class="readiness-row">
      <div class="check-item" :class="{ ok: configStore.hasApiKey }">
        <span class="check-icon">{{ configStore.hasApiKey ? '✓' : '△' }}</span>
        <span>API Key {{ configStore.hasApiKey ? '已就绪' : '未配置' }}</span>
      </div>
      <div
        class="check-item"
        :class="{ ok: audioCaptureReady }"
      >
        <span class="check-icon">{{ audioCaptureReady ? '✓' : '△' }}</span>
        <span>{{ audioCaptureLabel }}</span>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'

import { invoke } from '@tauri-apps/api/core'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import { useDebugStore } from '../../stores/debug'
import { useEngineStore } from '../../stores/engine'
import { useOverlayStore } from '../../stores/overlay'
import type { ScreenRecordingPermissionStatus } from '../../types'

const engineStore = useEngineStore()
const configStore = useConfigStore()
const debugStore = useDebugStore()
const overlayStore = useOverlayStore()
const { t } = useI18n()

const micPermission = ref<'granted' | 'denied' | 'not_determined'>('granted')
const screenRecordingPermission = ref<ScreenRecordingPermissionStatus>('granted')
const screenRecordingBusy = ref(false)

const isWindows = navigator.platform.toLowerCase().includes('win')
const isMac = navigator.platform.toLowerCase().includes('mac')

const showWindowsSystemAudioWarning = computed(() => {
  return isWindows && configStore.config.audio_source === 'system_output'
})

const shouldManageScreenRecordingPermission = computed(() => {
  return (
    isMac
    && configStore.config.audio_source === 'system_output'
    && configStore.config.macos_audio_backend === 'screen_capture_kit'
  )
})

const showScreenRecordingDeniedBanner = computed(() => {
  return shouldManageScreenRecordingPermission.value && screenRecordingPermission.value === 'denied'
})

const showScreenRecordingRestartBanner = computed(() => {
  return shouldManageScreenRecordingPermission.value && screenRecordingPermission.value === 'restart_required'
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
  return overlayStore.visible ? '关闭字幕窗' : '显示字幕窗'
})

const audioCaptureReady = computed(() => {
  if (configStore.config.audio_source === 'microphone') {
    return micPermission.value !== 'denied'
  }

  if (isMac && configStore.config.macos_audio_backend === 'screen_capture_kit') {
    return screenRecordingPermission.value === 'granted'
  }

  return true
})

const audioCaptureLabel = computed(() => {
  if (configStore.config.audio_source === 'microphone') {
    return '麦克风输入'
  }

  if (isMac && configStore.config.macos_audio_backend === 'screen_capture_kit') {
    if (screenRecordingPermission.value === 'restart_required') {
      return '系统输出 · ScreenCaptureKit（需重启应用）'
    }

    if (screenRecordingPermission.value === 'denied') {
      return '系统输出 · ScreenCaptureKit（缺少录屏权限）'
    }
  }

  return `系统输出 · ${configStore.config.macos_audio_backend}`
})

function onTranslationChange() {
  configStore.config.translation_enabled = configStore.config.target_language !== ''
  void configStore.save()
}

async function startEngine() {
  await engineStore.start()
  await refreshScreenRecordingPermission()
}

async function toggleCaptionWindow() {
  if (overlayStore.visible) {
    await overlayStore.hide('user')
  } else {
    await overlayStore.show('user')
  }
}

async function refreshScreenRecordingPermission() {
  if (!shouldManageScreenRecordingPermission.value) {
    screenRecordingPermission.value = 'granted'
    return
  }

  try {
    screenRecordingPermission.value = await invoke<ScreenRecordingPermissionStatus>('check_screen_recording_permission')
  } catch {
    screenRecordingPermission.value = 'denied'
  }
}

async function requestScreenRecordingPermission() {
  if (!shouldManageScreenRecordingPermission.value) {
    return
  }

  screenRecordingBusy.value = true

  try {
    screenRecordingPermission.value = await invoke<ScreenRecordingPermissionStatus>('request_screen_recording_permission')
  } catch {
    screenRecordingPermission.value = 'denied'
  } finally {
    screenRecordingBusy.value = false
  }
}

async function restartApp() {
  screenRecordingBusy.value = true
  await invoke('restart_app')
}

function handleWindowFocus() {
  void refreshScreenRecordingPermission()
}

watch(
  () => [configStore.config.audio_source, configStore.config.macos_audio_backend],
  () => {
    void refreshScreenRecordingPermission()
  },
)

onMounted(async () => {
  await debugStore.init()
  try {
    micPermission.value = await invoke<string>('check_mic_permission') as 'granted' | 'denied' | 'not_determined'
  } catch {
    micPermission.value = 'granted'
  }

  await refreshScreenRecordingPermission()
  window.addEventListener('focus', handleWindowFocus)
})

onUnmounted(() => {
  window.removeEventListener('focus', handleWindowFocus)
})
</script>

<style scoped>
.dashboard {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  width: 100%;
}

/* Status Bar */
.status-bar {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  flex-wrap: wrap;
  padding: var(--space-4) var(--space-5);
  border-radius: var(--radius-lg);
  background: var(--panel);
  border: 1px solid var(--line);
  box-shadow: var(--elevation-1);
}

.status-left {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex: 1;
  flex-wrap: wrap;
}

.status-actions {
  display: flex;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.status-pill {
  display: inline-flex;
  align-items: center;
  min-height: var(--btn-h-sm);
  padding: 0 var(--btn-px-md);
  border-radius: 999px;
  font-size: var(--text-sm);
  font-weight: 700;
  background: var(--accent-soft);
  color: var(--accent-strong);
}

.status-pill.running {
  background: rgba(91, 118, 82, 0.14);
  color: var(--olive);
}

.status-pill.stopped {
  background: rgba(112, 100, 83, 0.1);
  color: var(--muted);
}

.status-note {
  display: inline-flex;
  align-items: center;
  min-height: var(--btn-h-sm);
  padding: 0 var(--btn-px-md);
  border-radius: 999px;
  font-size: var(--text-sm);
  background: rgba(255, 255, 255, 0.62);
  border: 1px solid var(--line);
  color: var(--ink-soft);
}

.permission-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  flex-wrap: wrap;
}

.banner-actions {
  display: flex;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.btn-primary,
.btn-secondary {
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: var(--radius-md);
  border: none;
  font-family: inherit;
  font-size: var(--text-sm);
  font-weight: 700;
  cursor: pointer;
  transition: background 0.15s ease;
}

.btn-primary {
  background: linear-gradient(135deg, var(--accent), var(--accent-strong));
  color: #fff;
}

.btn-primary:hover {
  background: var(--accent-strong);
}

.btn-secondary {
  background: rgba(255, 255, 255, 0.7);
  border: 1px solid var(--line);
  color: var(--ink-soft);
}

.btn-secondary:hover:enabled {
  background: var(--state-hover);
}

.btn-secondary:disabled {
  opacity: 0.5;
  cursor: default;
}

.ghost-btn {
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font-size: var(--text-sm);
}

.error-banner {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius-md);
  background: rgba(177, 78, 103, 0.08);
  border: 1px solid rgba(177, 78, 103, 0.18);
  color: var(--rose);
}

/* Config Row */
.config-row {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--space-3);
}

.config-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-4);
  border-radius: var(--radius-lg);
  background: var(--panel);
  border: 1px solid var(--line);
  box-shadow: var(--elevation-1);
}

.config-label {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--ink-soft);
}

.config-card select {
  min-height: var(--input-h-md);
  padding: 0 var(--input-px);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.88);
  color: var(--ink);
  font-size: var(--text-md);
  font-family: inherit;
}

/* Readiness Row */
.readiness-row {
  display: flex;
  gap: var(--space-3);
  flex-wrap: wrap;
  padding: var(--space-4) var(--space-5);
  border-radius: var(--radius-lg);
  background: var(--panel);
  border: 1px solid var(--line);
  box-shadow: var(--elevation-1);
}

.check-item {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  background: rgba(255, 255, 255, 0.72);
  border: 1px solid var(--line);
  font-size: var(--text-sm);
  color: var(--muted);
  flex: 1;
  min-width: 160px;
}

.check-item.ok {
  border-color: rgba(91, 118, 82, 0.2);
  background: rgba(91, 118, 82, 0.08);
  color: var(--ink-soft);
}

.check-icon {
  font-size: var(--text-md);
  flex-shrink: 0;
}

/* VU Meter */
.vu-meter {
  display: flex;
  gap: 2px;
  margin-left: 12px;
}

.vu-bar {
  width: 6px;
  height: 16px;
  background: rgba(0, 0, 0, 0.2);
  border-radius: 2px;
}

.vu-bar.active {
  background: #4ade80;
}

/* Mic Permission Banner */
.mic-banner {
  background: #fef3c7;
  color: #92400e;
  padding: 12px 16px;
  border-radius: 8px;
  font-size: var(--text-sm);
}
</style>
