<template>
  <div>
    <div class="status-card">
      <div class="status-indicator" :class="{ running: engineStore.isRunning }">
        {{ engineStore.isRunning ? '▶' : '⏹' }}
      </div>
      <div class="status-info">
        <div class="status-title">{{ statusLabel }}</div>
        <div v-if="engineStore.errorMessage" class="status-sub status-error">
          {{ engineStore.errorMessage }}
          <button class="link-btn" @click="engineStore.clearError()">✕</button>
        </div>
        <div v-else class="status-sub">Gummy 实时识别 · {{ t(`engine.${engineStore.status}`) }}</div>
      </div>
      <button
        v-if="!engineStore.isRunning && !engineStore.isBusy"
        data-testid="btn-start"
        class="btn btn-primary"
        @click="engineStore.start()"
      >
        ▶ {{ t('engine.start') }}
      </button>
      <button
        v-else-if="engineStore.isRunning"
        data-testid="btn-stop"
        class="btn btn-secondary"
        @click="engineStore.stop()"
      >
        ⏹ {{ t('engine.stop') }}
      </button>
      <button v-else class="btn btn-secondary" disabled>
        {{ t(`engine.${engineStore.status}`) }}
      </button>
    </div>

    <div class="config-row">
      <div class="config-card">
        <div class="config-label">{{ t('audio.source') }}</div>
        <select v-model="configStore.config.audio_source" @change="configStore.save()">
          <option value="system_output">{{ t('audio.system') }}</option>
          <option value="microphone">{{ t('audio.mic') }}</option>
        </select>
      </div>
      <div class="config-card">
        <div class="config-label">{{ t('lang.source') }}</div>
        <select v-model="configStore.config.source_language" @change="configStore.save()">
          <option :value="null">{{ t('lang.auto') }}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
          <option value="ja">日本語</option>
          <option value="ko">한국어</option>
        </select>
      </div>
      <div class="config-card">
        <div class="config-label">{{ t('lang.target') }}</div>
        <select v-model="configStore.config.target_language" @change="onTranslationChange()">
          <option value="">{{ t('lang.none') }}</option>
          <option value="zh">中文</option>
          <option value="en">English</option>
          <option value="ja">日本語</option>
          <option value="ko">한국어</option>
        </select>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import { useEngineStore } from '../../stores/engine'

const engineStore = useEngineStore()
const configStore = useConfigStore()
const { t } = useI18n()

const statusLabel = computed(() => t(`engine.${engineStore.status}`))

function onTranslationChange() {
  configStore.config.translation_enabled = configStore.config.target_language !== ''
  void configStore.save()
}
</script>

<style scoped>
.status-card {
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  padding: var(--space-3) var(--space-4);
  display: flex;
  align-items: center;
  gap: var(--space-4);
}

.status-indicator {
  width: 34px;
  height: 34px;
  border-radius: 50%;
  background: var(--ivory3);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--text-lg);
  flex-shrink: 0;
}

.status-indicator.running {
  background: rgba(120, 140, 93, 0.15);
}

.status-info {
  flex: 1;
}

.status-title {
  font-size: var(--text-lg);
  font-weight: 600;
  color: var(--slate);
}

.status-sub {
  font-size: var(--text-sm);
  color: var(--slate3);
  margin-top: 2px;
}

.status-error {
  color: var(--fig);
}

.config-row {
  display: grid;
  grid-template-columns: 1fr 1fr 1fr;
  gap: var(--space-2);
  margin-top: var(--space-3);
}

.config-card {
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  padding: var(--space-2) var(--space-3);
}

.config-label {
  font-size: var(--text-2xs);
  text-transform: uppercase;
  letter-spacing: 0.07em;
  color: var(--slate3);
  font-weight: 700;
  margin-bottom: var(--space-1);
}

.config-card select {
  background: transparent;
  border: none;
  color: var(--slate2);
  font-size: var(--text-md);
  width: 100%;
  outline: none;
  cursor: pointer;
  font-family: inherit;
}

.btn {
  display: inline-flex;
  align-items: center;
  border: none;
  cursor: pointer;
  border-radius: var(--radius-sm);
  font-size: var(--text-md);
  font-weight: 600;
  height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  transition: all 0.15s;
  font-family: inherit;
}

.btn-primary {
  background: var(--clay);
  color: #fff;
}

.btn-secondary {
  background: var(--ivory3);
  color: var(--slate2);
  border: 1px solid var(--border);
}

.btn:disabled {
  opacity: 0.5;
  cursor: default;
}

.link-btn {
  background: none;
  border: none;
  cursor: pointer;
  color: var(--slate3);
  font-size: var(--text-md);
}
</style>
