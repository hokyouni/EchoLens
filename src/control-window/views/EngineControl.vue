<template>
  <div class="dashboard-page">
    <header class="page-header">
      <div>
        <span class="page-kicker">{{ t('nav.control') }}</span>
        <h1 class="page-title">{{ heroTitle }}</h1>
        <p class="page-subtitle">{{ heroSubtitle }}</p>
      </div>
      <div class="page-status">
        <span class="status-chip" :class="engineStore.status">
          <M3Icon :name="statusIcon" :size="14" />
          <span>{{ t(`engine.${engineStore.status}`) }}</span>
        </span>
        <div v-if="engineStore.isRunning" class="vu-meter">
          <span v-for="i in 5" :key="i" class="vu-bar" :class="{ active: i <= vuLevel + 1 }" />
        </div>
      </div>
    </header>

    <section class="dashboard-toolbar">
      <button class="btn-outlined" @click="toggleCustomizeMode()">
        <M3Icon :name="customizeMode ? 'check' : 'edit'" :size="16" />
        <span>{{ customizeMode ? t('control.finishCustomize') : t('control.customizeDashboard') }}</span>
      </button>
      <button v-if="customizeMode" class="btn-outlined" @click="resetLayout()">
        <M3Icon name="replay" :size="16" />
        <span>{{ t('control.resetDashboard') }}</span>
      </button>
      <span v-if="customizeMode" class="toolbar-note">{{ t('control.customizeHint') }}</span>
    </section>

    <section class="dashboard-grid" :class="{ 'customize-mode': customizeMode }">
      <article class="hero-card hero-card--wide hero-card--span-8">
        <div class="card-head">
          <span class="card-kicker">{{ t('control.readyToStart') }}</span>
        </div>

        <div class="hero-main">
          <div class="hero-copy">
            <h2 class="hero-title">{{ heroTitle }}</h2>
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
              <M3Icon name="play_arrow" :size="18" />
              <span>{{ t('engine.start') }}</span>
            </button>
            <button
              v-else-if="engineStore.isRunning"
              data-testid="btn-stop"
              class="btn-tonal"
              @click="engineStore.stop()"
            >
              <M3Icon name="stop" :size="18" />
              <span>{{ t('engine.stop') }}</span>
            </button>
            <button v-else class="btn-tonal" disabled>
              <M3Icon name="hourglass_empty" :size="18" />
              <span>{{ t(`engine.${engineStore.status}`) }}</span>
            </button>
            <button data-testid="btn-overlay-toggle" class="btn-outlined" @click="toggleCaptionWindow()">
              <M3Icon :name="overlayStore.visible ? 'visibility_off' : 'visibility'" :size="18" />
              <span>{{ overlayToggleLabel }}</span>
            </button>
          </div>
        </div>

        <div v-if="engineStore.errorMessage" class="hero-alert error">
          <M3Icon name="error" :size="16" />
          <span class="alert-text">{{ engineStore.errorMessage }}</span>
          <button class="ghost-btn" @click="engineStore.clearError()">{{ t('common.close') }}</button>
        </div>
        <div v-else-if="micPermission === 'denied'" class="hero-alert warning">
          <M3Icon name="warning" :size="16" />
          <span class="alert-text">{{ t('mic.permissionDenied') }}</span>
        </div>
        <div v-else-if="showWindowsSystemAudioWarning" class="hero-alert warning">
          <M3Icon name="warning" :size="16" />
          <span class="alert-text">{{ t('windows.systemAudioNotSupported') }}</span>
        </div>
      </article>

      <article class="hero-card hero-card--side hero-card--span-4">
        <div class="card-head">
          <span class="card-kicker">{{ t('audio.source') }}</span>
          <M3Icon name="graphic_eq" :size="16" />
        </div>
        <div class="side-stack">
          <label class="field-label">{{ t('audio.source') }}</label>
          <select v-model="configStore.config.audio_source" class="control-select" @change="configStore.save()">
            <option value="system_output" :disabled="isWindows">
              {{ isWindows ? `${t('audio.system')} · ${t('common.unsupported')}` : t('audio.system') }}
            </option>
            <option value="microphone">{{ t('audio.mic') }}</option>
          </select>

          <div class="audio-level-row">
            <span class="audio-level-label">{{ t('control.audioMeterLabel') }}</span>
            <span class="audio-level-value">{{ audioLevelPercent }}</span>
          </div>
          <div class="audio-level-bar">
            <div class="audio-level-fill" :style="{ width: audioLevelPercent }" />
          </div>

          <div class="readiness-chip" :class="{ ready: audioSourceReady }">
            <M3Icon :name="audioSourceReady ? 'check_circle' : 'error'" :size="16" />
            <span>{{ audioSourceSummary }}</span>
          </div>
        </div>
      </article>

      <template v-for="widgetId in dashboardLayout" :key="widgetId">
        <article
          class="metric-card metric-card--editable"
          :class="[
            widgetClass(widgetId),
            { 'metric-card--dragging': draggedWidgetId === widgetId },
          ]"
          :draggable="customizeMode"
          :data-widget-id="widgetId"
          @dragstart="handleDragStart(widgetId, $event)"
          @dragenter.prevent="handleDragEnter(widgetId)"
          @dragover.prevent="handleDragOver(widgetId)"
          @drop.prevent="handleDrop(widgetId)"
          @dragend="handleDragEnd()"
        >
          <button v-if="customizeMode" class="widget-remove" :aria-label="t('control.removeWidget')" @click="removeWidget(widgetId)">
            <M3Icon name="close" :size="14" />
          </button>
          <button
            v-if="customizeMode"
            class="widget-drag-handle"
            type="button"
            :aria-label="t('control.dragWidget')"
          >
            <M3Icon name="drag_indicator" :size="16" />
          </button>
          <div v-if="customizeMode && dragTargetWidgetId === widgetId && draggedWidgetId !== widgetId" class="drop-indicator"></div>

          <template v-if="widgetId === 'source_language'">
            <span class="card-kicker">{{ t('lang.source') }}</span>
            <h3 class="metric-title">{{ t('lang.source') }}</h3>
            <select v-model="configStore.config.source_language" class="control-select" @change="configStore.save()">
              <option :value="null">{{ t('lang.auto') }}</option>
              <option value="zh">中文</option>
              <option value="en">English</option>
              <option value="ja">日本語</option>
              <option value="ko">한국어</option>
            </select>
          </template>

          <template v-else-if="widgetId === 'target_language'">
            <span class="card-kicker">{{ t('lang.target') }}</span>
            <h3 class="metric-title">{{ t('lang.target') }}</h3>
            <select v-model="configStore.config.target_language" class="control-select" @change="onTranslationChange()">
              <option value="">{{ t('lang.none') }}</option>
              <option value="zh">中文</option>
              <option value="en">English</option>
              <option value="ja">日本語</option>
              <option value="ko">한국어</option>
            </select>
          </template>

          <template v-else-if="widgetId === 'api_key'">
            <span class="card-kicker">API Key</span>
            <h3 class="metric-title">{{ configStore.hasApiKey ? t('common.ready') : t('common.notConfigured') }}</h3>
            <div class="metric-stack">
              <div class="readiness-chip" :class="{ ready: configStore.hasApiKey }">
                <M3Icon :name="configStore.hasApiKey ? 'check_circle' : 'error'" :size="16" />
                <span>API Key {{ configStore.hasApiKey ? t('common.ready') : t('common.notConfigured') }}</span>
              </div>
              <div class="metric-stat-grid">
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('control.permissionCardTitle') }}</span>
                  <strong class="metric-stat-value">{{ micPermissionLabel }}</strong>
                </div>
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('control.sessionScoreTitle') }}</span>
                  <strong class="metric-stat-value">{{ sessionHealthScore }}</strong>
                </div>
              </div>
            </div>
          </template>

          <template v-else-if="widgetId === 'audio'">
            <span class="card-kicker">{{ t('audio.source') }}</span>
            <h3 class="metric-title">{{ audioSourceReady ? t('common.ready') : t('common.notConfigured') }}</h3>
            <div class="metric-stack">
              <div class="readiness-chip" :class="{ ready: audioSourceReady }">
                <M3Icon :name="audioSourceReady ? 'check_circle' : 'error'" :size="16" />
                <span>{{ audioSourceSummary }}</span>
              </div>
              <div class="metric-stat-grid">
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('settings.macBackend') }}</span>
                  <strong class="metric-stat-value">{{ audioBackendLabel }}</strong>
                </div>
                <div class="metric-stat-item">
                  <span class="metric-stat-label">VAD</span>
                  <strong class="metric-stat-value">{{ vadStateLabel }}</strong>
                </div>
              </div>
            </div>
          </template>

          <template v-else-if="widgetId === 'engine_status'">
            <span class="card-kicker">{{ t('control.engineWidgetTitle') }}</span>
            <div class="engine-header">
              <h3 class="metric-title">{{ t(`engine.${engineStore.status}`) }}</h3>
              <span class="status-dot" :class="engineStore.status" />
            </div>
            <div class="metric-stack">
              <div class="readiness-chip" :class="{ ready: engineStore.isRunning }">
                <M3Icon :name="engineStore.isRunning ? 'check_circle' : engineStore.isBusy ? 'hourglass_empty' : 'pause_circle'" :size="16" />
                <span>{{ engineStatusDetail }}</span>
              </div>
              <div class="engine-stats-row">
                <div class="engine-stat">
                  <span class="engine-stat-value">{{ captionCount }}</span>
                  <span class="engine-stat-label">{{ t('control.captionCountLabel') }}</span>
                </div>
                <div class="engine-stat">
                  <span class="engine-stat-value">{{ audioLevelPercent }}</span>
                  <span class="engine-stat-label">{{ t('control.audioMeterLabel') }}</span>
                </div>
                <div class="engine-stat">
                  <span class="engine-stat-value" :class="{ 'text-primary': translationEnabled }">{{ translationEnabled ? 'ON' : 'OFF' }}</span>
                  <span class="engine-stat-label">{{ t('control.translationWidgetTitle') }}</span>
                </div>
              </div>
              <p class="metric-copy">{{ engineStatusDescription }}</p>
            </div>
          </template>

          <template v-else-if="widgetId === 'session_health'">
            <span class="card-kicker">{{ t('control.sessionHealthTitle') }}</span>
            <h3 class="metric-title">{{ sessionHealthTitle }}</h3>
            <div class="metric-stack">
              <div class="health-bar-wrap">
                <div class="health-bar-track">
                  <div
                    class="health-bar-fill"
                    :class="sessionHealthToneClass"
                    :style="{ width: sessionHealthScore }"
                  />
                </div>
                <span class="health-bar-label">{{ sessionHealthScore }}</span>
              </div>
              <div class="health-checks">
                <div class="health-check" :class="{ pass: configStore.hasApiKey }">
                  <M3Icon :name="configStore.hasApiKey ? 'check_circle' : 'radio_button_unchecked'" :size="14" />
                  <span>API</span>
                </div>
                <div class="health-check" :class="{ pass: audioSourceReady }">
                  <M3Icon :name="audioSourceReady ? 'check_circle' : 'radio_button_unchecked'" :size="14" />
                  <span>{{ t('audio.source') }}</span>
                </div>
                <div class="health-check" :class="{ pass: micPermission === 'granted' }">
                  <M3Icon :name="micPermission === 'granted' ? 'check_circle' : 'radio_button_unchecked'" :size="14" />
                  <span>{{ t('control.permissionCardTitle') }}</span>
                </div>
                <div class="health-check" :class="{ pass: overlayStore.visible }">
                  <M3Icon :name="overlayStore.visible ? 'check_circle' : 'radio_button_unchecked'" :size="14" />
                  <span>{{ t('control.overlayWidgetTitle') }}</span>
                </div>
              </div>
              <p class="metric-copy">{{ sessionHealthDescription }}</p>
            </div>
          </template>

          <template v-else-if="widgetId === 'overlay_status'">
            <span class="card-kicker">{{ t('control.overlayWidgetTitle') }}</span>
            <h3 class="metric-title">{{ overlayVisibilityTitle }}</h3>
            <div class="metric-stack">
              <div class="readiness-chip" :class="{ ready: overlayStore.visible }">
                <M3Icon :name="overlayStore.visible ? 'visibility' : 'visibility_off'" :size="16" />
                <span>{{ overlayVisibilityDetail }}</span>
              </div>
              <div class="metric-stat-grid">
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('control.windowModeTitle') }}</span>
                  <strong class="metric-stat-value">{{ overlayWindowModeLabel }}</strong>
                </div>
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('control.overlayActionTitle') }}</span>
                  <strong class="metric-stat-value metric-stat-value--mono">{{ overlayLastActionLabel }}</strong>
                </div>
              </div>
              <p class="metric-copy">{{ overlayBehaviorDescription }}</p>
            </div>
          </template>

          <template v-else-if="widgetId === 'recent_caption'">
            <span class="card-kicker">{{ t('control.captionWidgetTitle') }}</span>
            <p class="caption-text">{{ latestCaption || t('control.captionWaitingTitle') }}</p>
            <p v-if="latestTranslation" class="caption-translation">{{ latestTranslation }}</p>
            <div class="caption-stats-row">
              <span class="caption-count">{{ captionCount }} {{ t('control.captionCountLabel') }}</span>
              <span v-if="latestTranslation" class="caption-badge">{{ t('common.ready') }}</span>
            </div>
          </template>

          <template v-else-if="widgetId === 'translation_status'">
            <span class="card-kicker">{{ t('control.translationWidgetTitle') }}</span>
            <h3 class="metric-title">{{ translationTitle }}</h3>
            <div class="metric-stack">
              <div class="readiness-chip" :class="{ ready: translationEnabled }">
                <M3Icon :name="translationEnabled ? 'translate' : 'block'" :size="16" />
                <span>{{ translationDetail }}</span>
              </div>
              <div class="metric-stat-grid">
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('control.sourceLanguageTitle') }}</span>
                  <strong class="metric-stat-value">{{ sourceLanguageLabel }}</strong>
                </div>
                <div class="metric-stat-item">
                  <span class="metric-stat-label">{{ t('control.targetLanguageTitle') }}</span>
                  <strong class="metric-stat-value">{{ translationTargetLabel(configStore.config.target_language) }}</strong>
                </div>
              </div>
              <p class="metric-copy">{{ translationDescription }}</p>
            </div>
          </template>
        </article>
      </template>

      <button
        v-if="customizeMode && availableWidgets.length > 0"
        v-for="widgetId in availableWidgets"
        :key="`add-${widgetId}`"
        class="add-widget-card"
        @click="addWidget(widgetId)"
      >
        <M3Icon name="add" :size="16" />
        <span>{{ widgetTitle(widgetId) }}</span>
      </button>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'

import { invoke } from '@tauri-apps/api/core'

import { useI18n } from '../../i18n'
import { useCaptionStore } from '../../stores/caption'
import { useConfigStore } from '../../stores/config'
import { useDebugStore } from '../../stores/debug'
import { useEngineStore } from '../../stores/engine'
import { useOverlayStore } from '../../stores/overlay'
import {
  DASHBOARD_WIDGET_IDS,
  getDashboardLayout,
  getDashboardWidgetSpans,
  onDashboardLayoutChange,
  onDashboardSpansChange,
  resetDashboardLayout,
  setDashboardLayout,
  type DashboardWidgetId,
  type DashboardWidgetSpan,
} from '../dashboard-layout'
import M3Icon from '../icons/M3Icon.vue'

const engineStore = useEngineStore()
const configStore = useConfigStore()
const debugStore = useDebugStore()
const overlayStore = useOverlayStore()
const captionStore = useCaptionStore()
const { t } = useI18n()

const micPermission = ref<'granted' | 'denied' | 'not_determined'>('granted')
const customizeMode = ref(false)
const dashboardLayout = ref<DashboardWidgetId[]>(getDashboardLayout())
const draggedWidgetId = ref<DashboardWidgetId | null>(null)
const dragTargetWidgetId = ref<DashboardWidgetId | null>(null)
const widgetSpans = ref<Record<DashboardWidgetId, DashboardWidgetSpan>>(getDashboardWidgetSpans())
let stopListeningLayout: (() => void) | null = null
let stopListeningSpans: (() => void) | null = null

const isWindows = navigator.platform.toLowerCase().includes('win')
const isMacos = navigator.platform.toLowerCase().includes('mac')

function isTauriRuntimeAvailable() {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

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

const availableWidgets = computed(() => {
  return DASHBOARD_WIDGET_IDS.filter(id => !dashboardLayout.value.includes(id))
})

const translationEnabled = computed(() => configStore.config.translation_enabled)
const captionCount = computed(() => captionStore.log.filter(item => item.sentence_end).length)
const latestCaption = computed(() => captionStore.current?.text?.trim() ?? '')
const latestTranslation = computed(() => captionStore.current?.translation?.trim() ?? '')
const audioLevelPercent = computed(() => `${Math.round(debugStore.audioLevel * 100)}%`)
const audioBackendLabel = computed(() => {
  if (!isMacos) {
    return t('audio.source')
  }

  return configStore.config.macos_audio_backend === 'black_hole'
    ? t('settings.blackhole')
    : t('settings.sckit')
})
const vadStateLabel = computed(() => {
  return configStore.config.vad_enabled ? t('common.ready') : t('common.hidden')
})
const micPermissionLabel = computed(() => {
  switch (micPermission.value) {
    case 'granted':
      return t('common.ready')
    case 'denied':
      return t('common.notConfigured')
    default:
      return t('engine.starting')
  }
})
const sourceLanguageLabel = computed(() => {
  return configStore.config.source_language
    ? translationTargetLabel(configStore.config.source_language)
    : t('lang.auto')
})
const overlayWindowModeLabel = computed(() => {
  return overlayStore.state.click_through ? t('control.overlayPassThroughTitle') : t('control.overlayInteractiveTitle')
})
const overlayLastActionLabel = computed(() => {
  return overlayStore.state.last_action ?? 'idle'
})
const sessionHealthScoreValue = computed(() => {
  let score = 25

  if (configStore.hasApiKey) score += 25
  if (audioSourceReady.value) score += 20
  if (micPermission.value !== 'denied') score += 10
  if (translationEnabled.value) score += 10
  if (overlayStore.visible) score += 10

  return score
})
const sessionHealthScore = computed(() => `${sessionHealthScoreValue.value}%`)
const sessionHealthToneClass = computed(() => {
  if (sessionHealthScoreValue.value >= 80) return 'tone-good'
  if (sessionHealthScoreValue.value >= 55) return 'tone-mid'
  return 'tone-low'
})
const sessionHealthTitle = computed(() => {
  if (sessionHealthScoreValue.value >= 80) {
    return t('control.sessionHealthStrong')
  }
  if (sessionHealthScoreValue.value >= 55) {
    return t('control.sessionHealthWarm')
  }
  return t('control.sessionHealthNeedsWork')
})
const sessionHealthDescription = computed(() => {
  if (!configStore.hasApiKey) {
    return t('control.sessionHealthMissingKey')
  }
  if (!audioSourceReady.value) {
    return t('control.sessionHealthAudioWarning')
  }
  if (micPermission.value === 'denied') {
    return t('control.sessionHealthMicWarning')
  }
  return t('control.sessionHealthHealthyCopy')
})
const engineStatusDetail = computed(() => {
  if (engineStore.isRunning) {
    return t('control.engineStatusActive')
  }
  if (engineStore.isBusy) {
    return t('control.engineStatusTransition')
  }
  return t('control.engineStatusIdle')
})
const engineStatusDescription = computed(() => {
  if (engineStore.isRunning) {
    return t('control.engineStatusRunningCopy')
  }
  if (engineStore.errorMessage) {
    return engineStore.errorMessage
  }
  return t('control.engineStatusIdleCopy')
})
const overlayVisibilityTitle = computed(() => {
  return overlayStore.visible ? t('common.visible') : t('common.hidden')
})
const overlayVisibilityDetail = computed(() => {
  if (overlayStore.visible) {
    return t('control.overlayVisibleCopy')
  }
  if (overlayStore.state.manual_hidden_this_run) {
    return t('control.overlayManualHiddenCopy')
  }
  return t('control.overlayHiddenCopy')
})
const overlayBehaviorDescription = computed(() => {
  if (overlayStore.state.last_error) {
    return overlayStore.state.last_error
  }
  if (overlayStore.state.click_through) {
    return t('control.overlayClickThroughCopy')
  }
  return t('control.overlayInteractiveCopy')
})
const translationTitle = computed(() => {
  if (!translationEnabled.value) {
    return t('control.translationDisabledTitle')
  }
  return translationTargetLabel(configStore.config.target_language)
})
const translationDetail = computed(() => {
  if (!translationEnabled.value) {
    return t('control.translationDisabledCopy')
  }
  return t('control.translationEnabledCopy')
})
const translationDescription = computed(() => {
  if (!translationEnabled.value) {
    return t('control.translationDisabledHint')
  }
  return t('control.translationEnabledHint').replace('{target}', translationTargetLabel(configStore.config.target_language))
})

function translationTargetLabel(target: string | null) {
  switch (target) {
    case 'zh':
      return '中文'
    case 'en':
      return 'English'
    case 'ja':
      return '日本語'
    case 'ko':
      return '한국어'
    default:
      return t('lang.none')
  }
}

function widgetTitle(widgetId: DashboardWidgetId) {
  switch (widgetId) {
    case 'audio':
      return t('audio.source')
    case 'source_language':
      return t('lang.source')
    case 'target_language':
      return t('lang.target')
    case 'api_key':
      return 'API Key'
    case 'engine_status':
      return t('control.engineWidgetTitle')
    case 'session_health':
      return t('control.sessionHealthTitle')
    case 'overlay_status':
      return t('control.overlayWidgetTitle')
    case 'recent_caption':
      return t('control.captionWidgetTitle')
    case 'translation_status':
      return t('control.translationWidgetTitle')
  }
}

function widgetClass(widgetId: DashboardWidgetId) {
  const span = widgetSpans.value[widgetId] ?? 3
  return `metric-card--span-${span}`
}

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

function syncLayout(nextLayout: DashboardWidgetId[]) {
  dashboardLayout.value = [...nextLayout]
}

function syncSpans(nextSpans: Record<DashboardWidgetId, DashboardWidgetSpan>) {
  widgetSpans.value = { ...nextSpans }
}

function toggleCustomizeMode() {
  customizeMode.value = !customizeMode.value
  if (!customizeMode.value) {
    handleDragEnd()
  }
}

function removeWidget(widgetId: DashboardWidgetId) {
  setDashboardLayout(dashboardLayout.value.filter(id => id !== widgetId))
}

function addWidget(widgetId: DashboardWidgetId) {
  setDashboardLayout([...dashboardLayout.value, widgetId])
}

function resetLayout() {
  resetDashboardLayout()
}

function reorderLayout(fromId: DashboardWidgetId, toId: DashboardWidgetId) {
  if (fromId === toId) {
    return
  }

  const nextLayout = [...dashboardLayout.value]
  const fromIndex = nextLayout.indexOf(fromId)
  const toIndex = nextLayout.indexOf(toId)

  if (fromIndex < 0 || toIndex < 0) {
    return
  }

  const [moved] = nextLayout.splice(fromIndex, 1)
  nextLayout.splice(toIndex, 0, moved)
  setDashboardLayout(nextLayout)
}

function handleDragStart(widgetId: DashboardWidgetId, event: DragEvent) {
  if (!customizeMode.value) {
    return
  }

  draggedWidgetId.value = widgetId
  dragTargetWidgetId.value = widgetId

  if (event.dataTransfer) {
    event.dataTransfer.effectAllowed = 'move'
    event.dataTransfer.setData('text/plain', widgetId)
  }
}

function handleDragEnter(widgetId: DashboardWidgetId) {
  if (!customizeMode.value || !draggedWidgetId.value || draggedWidgetId.value === widgetId) {
    return
  }

  dragTargetWidgetId.value = widgetId
}

function handleDragOver(widgetId: DashboardWidgetId) {
  if (!customizeMode.value || !draggedWidgetId.value || draggedWidgetId.value === widgetId) {
    return
  }

  dragTargetWidgetId.value = widgetId
}

function handleDrop(widgetId: DashboardWidgetId) {
  if (!customizeMode.value || !draggedWidgetId.value) {
    return
  }

  reorderLayout(draggedWidgetId.value, widgetId)
  handleDragEnd()
}

function handleDragEnd() {
  draggedWidgetId.value = null
  dragTargetWidgetId.value = null
}

onMounted(async () => {
  stopListeningLayout = onDashboardLayoutChange(syncLayout)
  stopListeningSpans = onDashboardSpansChange(syncSpans)
  syncLayout(getDashboardLayout())
  syncSpans(getDashboardWidgetSpans())

  if (!isTauriRuntimeAvailable()) {
    return
  }

  await Promise.all([
    debugStore.init(),
    captionStore.init(),
  ])

  try {
    micPermission.value = await invoke<string>('check_mic_permission') as 'granted' | 'denied' | 'not_determined'
  } catch {
    micPermission.value = 'granted'
  }
})

onUnmounted(() => {
  stopListeningLayout?.()
  stopListeningLayout = null
  stopListeningSpans?.()
  stopListeningSpans = null
})
</script>

<style scoped>
.dashboard-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  width: 100%;
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.page-kicker,
.card-kicker {
  display: block;
  font-size: var(--text-2xs);
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--md-sys-color-on-surface-variant);
}

.card-kicker {
  margin-bottom: 4px;
}

.page-title,
.hero-title,
.metric-title {
  margin: 0;
  color: var(--md-sys-color-on-surface);
}

.page-title {
  font-size: 28px;
  line-height: 1.1;
  font-weight: 700;
}

.page-subtitle,
.hero-subtitle,
.toolbar-note {
  margin: 6px 0 0;
  color: var(--md-sys-color-on-surface-variant);
  line-height: 1.5;
  font-size: var(--text-sm);
}

.page-status,
.dashboard-toolbar {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.status-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  min-height: 28px;
  padding: 0 10px;
  border-radius: 999px;
  font-size: var(--text-xs);
  font-weight: 600;
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
}

.status-chip.running {
  color: var(--md-sys-color-primary);
  background: var(--md-sys-color-primary-container);
}

.status-chip.starting,
.status-chip.stopping {
  background: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
}

.vu-meter {
  display: flex;
  gap: 2px;
  padding: 0 2px;
}

.vu-bar {
  width: 4px;
  height: 14px;
  background: var(--md-sys-color-outline-variant);
  border-radius: 2px;
  transition: background 0.1s ease;
}

.vu-bar.active {
  background: var(--md-sys-color-primary);
}

.dashboard-grid {
  display: grid;
  grid-template-columns: repeat(12, minmax(0, 1fr));
  gap: var(--space-3);
}

.hero-card,
.metric-card,
.add-widget-card {
  border-radius: 12px;
  border: 1px solid var(--line);
  background: var(--panel-strong);
}

.hero-card {
  padding: var(--space-4);
}

.hero-card--span-8 {
  grid-column: span 8;
}

.hero-card--span-4 {
  grid-column: span 4;
}

.hero-card--wide,
.hero-card--side,
.hero-main,
.hero-copy,
.side-stack,
.metric-stack {
  display: flex;
  flex-direction: column;
}

.hero-card--wide,
.hero-card--side,
.hero-main,
.side-stack,
.metric-stack {
  gap: var(--space-3);
}

.metric-stack {
  gap: var(--space-2);
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
}

.hero-copy {
  min-width: 0;
}

.hero-title {
  font-size: 24px;
  line-height: 1.1;
  font-weight: 700;
}

.hero-actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.btn-filled,
.btn-tonal,
.btn-outlined {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 36px;
  padding: 0 14px;
  border-radius: 10px;
  border: none;
  font-family: inherit;
  font-size: var(--text-sm);
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease;
}

.btn-filled {
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
}

.btn-filled:hover:enabled {
  opacity: 0.9;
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
  opacity: 0.85;
}

.btn-outlined {
  background: transparent;
  border: 1px solid var(--line-strong);
  color: var(--md-sys-color-on-surface-variant);
}

.btn-outlined:hover {
  background: var(--md-sys-color-surface-container-high);
}

.ghost-btn {
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font-size: var(--text-xs);
  padding: 0 var(--space-1);
}

.hero-alert,
.readiness-chip {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  border-radius: 8px;
  font-size: var(--text-xs);
  padding: 8px 10px;
}

.hero-alert {
  padding: 10px 12px;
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

.field-label {
  font-size: var(--text-xs);
  font-weight: 600;
  color: var(--md-sys-color-on-surface-variant);
}

.metric-copy {
  margin: 0;
  font-size: var(--text-xs);
  line-height: 1.5;
  color: var(--md-sys-color-on-surface-variant);
}

.control-select {
  min-height: 36px;
  padding: 0 12px;
  border-radius: 10px;
  border: 1px solid var(--line-strong);
  background: var(--panel);
  color: var(--md-sys-color-on-surface);
  font-size: var(--text-sm);
  font-family: inherit;
  cursor: pointer;
  transition: border-color 0.15s ease;
}

.control-select:hover {
  border-color: var(--md-sys-color-outline);
}

.control-select:focus {
  outline: 2px solid color-mix(in srgb, var(--md-sys-color-primary) 30%, transparent);
  outline-offset: 1px;
}

.metric-card {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-3);
  overflow: hidden;
}

.metric-card--editable {
  min-height: 150px;
}

.metric-card--span-6 {
  grid-column: span 6;
}

.metric-card--span-12 {
  grid-column: span 12;
}

.metric-card--span-3,
.add-widget-card {
  grid-column: span 3;
}

.metric-card--dragging {
  opacity: 0.4;
}

.customize-mode .metric-card--editable {
  cursor: grab;
}

.customize-mode .metric-card--editable:active {
  cursor: grabbing;
}

.metric-title {
  font-size: 18px;
  line-height: 1.2;
  font-weight: 700;
}

.readiness-chip {
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
}

.readiness-chip.ready {
  color: var(--md-sys-color-primary);
  background: var(--md-sys-color-primary-container);
}

.metric-stat-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: var(--space-2);
}

.metric-stat-item {
  padding: 8px 10px;
  border-radius: 8px;
  background: var(--md-sys-color-surface-container);
}

.metric-stat-value {
  display: block;
  margin-top: 4px;
  color: var(--md-sys-color-on-surface);
  font-size: var(--text-sm);
  line-height: 1.4;
  font-weight: 600;
}

.metric-stat-value--mono {
  font-family: var(--font-mono);
}

.metric-stat-label {
  font-size: var(--text-2xs);
  font-weight: 600;
  color: var(--md-sys-color-on-surface-variant);
}

/* Audio level */
.audio-level-row {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
}

.audio-level-label {
  font-size: var(--text-xs);
  color: var(--md-sys-color-on-surface-variant);
}

.audio-level-value {
  font-size: var(--text-lg);
  font-weight: 700;
  color: var(--md-sys-color-on-surface);
  font-variant-numeric: tabular-nums;
}

.audio-level-bar {
  height: 4px;
  background: var(--md-sys-color-surface-container-highest);
  border-radius: 2px;
  overflow: hidden;
}

.audio-level-fill {
  height: 100%;
  background: var(--md-sys-color-primary);
  border-radius: 2px;
  transition: width 0.1s ease;
}

/* Health bar */
.health-bar-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
}

.health-bar-track {
  flex: 1;
  height: 6px;
  background: var(--md-sys-color-surface-container-highest);
  border-radius: 3px;
  overflow: hidden;
}

.health-bar-fill {
  height: 100%;
  border-radius: 3px;
  transition: width 0.3s ease;
}

.health-bar-fill.tone-good {
  background: var(--md-sys-color-primary);
}

.health-bar-fill.tone-mid {
  background: var(--md-sys-color-tertiary);
}

.health-bar-fill.tone-low {
  background: var(--md-sys-color-error);
}

.health-bar-label {
  font-size: var(--text-xs);
  font-weight: 700;
  color: var(--md-sys-color-on-surface);
  font-variant-numeric: tabular-nums;
  min-width: 36px;
  text-align: right;
}

.health-checks {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 6px;
}

.health-check {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 6px 8px;
  border-radius: 6px;
  font-size: var(--text-xs);
  color: var(--md-sys-color-on-surface-variant);
  background: var(--md-sys-color-surface-container);
}

.health-check.pass {
  color: var(--md-sys-color-primary);
  background: var(--md-sys-color-primary-container);
}

/* Engine stats */
.engine-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: var(--md-sys-color-outline-variant);
}

.status-dot.running {
  background: var(--md-sys-color-primary);
}

.status-dot.starting,
.status-dot.stopping {
  background: var(--md-sys-color-tertiary);
}

.engine-stats-row {
  display: flex;
  gap: var(--space-3);
}

.engine-stat {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.engine-stat-value {
  font-size: 18px;
  font-weight: 700;
  color: var(--md-sys-color-on-surface);
  font-variant-numeric: tabular-nums;
}

.engine-stat-value.text-primary {
  color: var(--md-sys-color-primary);
}

.engine-stat-label {
  font-size: var(--text-2xs);
  color: var(--md-sys-color-on-surface-variant);
}

/* Caption */
.caption-text {
  margin: 0;
  font-size: var(--text-md);
  line-height: 1.4;
  color: var(--md-sys-color-on-surface);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.caption-translation {
  margin: 0;
  font-size: var(--text-xs);
  line-height: 1.4;
  color: var(--md-sys-color-on-surface-variant);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  padding-top: 6px;
  border-top: 1px solid var(--line);
}

.caption-stats-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
}

.caption-count {
  font-size: var(--text-xs);
  color: var(--md-sys-color-on-surface-variant);
}

.caption-badge {
  font-size: var(--text-2xs);
  font-weight: 600;
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-primary);
}

/* Widget controls */
.widget-remove,
.widget-drag-handle {
  position: absolute;
  top: 8px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border: none;
  border-radius: 999px;
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
  cursor: pointer;
}

.widget-remove {
  right: 8px;
}

.widget-remove:hover {
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-error);
}

.widget-drag-handle {
  right: 36px;
  cursor: grab;
}

.drop-indicator {
  position: absolute;
  inset: 6px;
  border: 2px dashed var(--md-sys-color-primary);
  border-radius: 10px;
  pointer-events: none;
}

.add-widget-card {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 100px;
  padding: var(--space-3);
  border-style: dashed;
  color: var(--md-sys-color-on-surface-variant);
  cursor: pointer;
  transition: background 0.15s ease;
}

.add-widget-card:hover {
  background: var(--md-sys-color-surface-container-high);
}

@media (max-width: 1180px) {
  .dashboard-grid {
    grid-template-columns: repeat(8, minmax(0, 1fr));
  }

  .hero-card--span-8,
  .metric-card--span-6,
  .metric-card--span-12 {
    grid-column: span 8;
  }

  .hero-card--span-4,
  .metric-card--span-3,
  .add-widget-card {
    grid-column: span 4;
  }
}

@media (max-width: 720px) {
  .page-header,
  .page-status {
    flex-direction: column;
    align-items: flex-start;
  }

  .dashboard-grid,
  .metric-stat-grid {
    grid-template-columns: 1fr;
  }

  .hero-card--span-8,
  .hero-card--span-4,
  .metric-card--span-12,
  .metric-card--span-6,
  .metric-card--span-3,
  .add-widget-card {
    grid-column: span 1;
  }

  .hero-actions {
    width: 100%;
  }

  .hero-actions button,
  .dashboard-toolbar .btn-outlined {
    flex: 1 1 100%;
  }
}
</style>
