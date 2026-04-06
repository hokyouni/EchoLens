<template>
  <div class="settings-list">
    <div class="setting-row">
      <div>
        <div class="setting-label">{{ t('settings.chunkMs') }}</div>
        <div class="setting-desc">50-500ms. 默认 100ms，影响延迟不影响识别质量。</div>
      </div>
      <div class="ctrl-inline">
        <input v-model.number="configStore.config.chunk_ms" type="range" min="50" max="500" step="50" @change="configStore.save()" />
        <span class="ctrl-val">{{ configStore.config.chunk_ms }}ms</span>
      </div>
    </div>

    <div class="setting-row">
      <div>
        <div class="setting-label">{{ t('settings.vad') }}</div>
        <div class="setting-desc">静音不发送音频帧，减少 API 用量。默认关闭。</div>
      </div>
      <input v-model="configStore.config.vad_enabled" type="checkbox" @change="configStore.save()" />
    </div>

    <div v-if="isMacos" class="setting-row">
      <div>
        <div class="setting-label">{{ t('settings.macBackend') }}</div>
        <div class="setting-desc">ScreenCaptureKit 需要 macOS 13.0+。BlackHole 为实验性备选。</div>
      </div>
      <select v-model="configStore.config.macos_audio_backend" class="setting-select" @change="configStore.save()">
        <option value="screen_capture_kit">{{ t('settings.sckit') }}</option>
        <option value="black_hole">{{ t('settings.blackhole') }}</option>
      </select>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'

const configStore = useConfigStore()
const { t } = useI18n()
const isMacos = navigator.platform.toLowerCase().includes('mac')
</script>

<style scoped>
.settings-list {
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: 9px;
  padding: 0.65rem 0.9rem;
}

.setting-label {
  font-size: 0.78rem;
  color: var(--slate2);
  font-weight: 500;
}

.setting-desc {
  font-size: 0.7rem;
  color: var(--slate3);
  margin-top: 2px;
}

.ctrl-inline {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

input[type='range'] {
  width: 120px;
  height: 4px;
  appearance: none;
  background: var(--ivory3);
  border-radius: 2px;
  outline: none;
  cursor: pointer;
}

input[type='range']::-webkit-slider-thumb {
  appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--clay);
  cursor: pointer;
}

.ctrl-val {
  font-size: 0.75rem;
  color: var(--clay);
  width: 44px;
}

.setting-select {
  background: transparent;
  border: none;
  color: var(--slate2);
  font-size: 0.8rem;
  outline: none;
  cursor: pointer;
  font-family: inherit;
}
</style>
