<template>
  <div class="advanced-page">
    <section class="hero-card">
      <div>
        <div class="eyebrow">ADVANCED</div>
        <h1>采样、VAD 与平台后端</h1>
        <p>把调性能、控延迟和 macOS 音频后端这些不常改但关键的参数集中起来。</p>
      </div>
    </section>

    <section class="advanced-grid">
      <article class="panel-card">
        <div class="panel-kicker">STREAM</div>
        <h2>{{ t('settings.chunkMs') }}</h2>
        <div class="range-row">
          <input
            v-model.number="configStore.config.chunk_ms"
            type="range"
            min="50"
            max="500"
            step="50"
            @change="configStore.save()"
          />
          <strong>{{ configStore.config.chunk_ms }}ms</strong>
        </div>
        <p>值越小，实时性越好；值越大，上传频率越低。默认 100ms。</p>
      </article>

      <article class="panel-card">
        <div class="panel-kicker">FILTER</div>
        <h2>{{ t('settings.vad') }}</h2>
        <label class="toggle-row">
          <span>静音时不上传音频帧，减少 API 调用量。</span>
          <input v-model="configStore.config.vad_enabled" type="checkbox" @change="configStore.save()" />
        </label>
      </article>

      <article v-if="isMacos" class="panel-card">
        <div class="panel-kicker">MACOS</div>
        <h2>{{ t('settings.macBackend') }}</h2>
        <label class="field">
          <span>音频后端</span>
          <select v-model="configStore.config.macos_audio_backend" @change="configStore.save()">
            <option value="screen_capture_kit">{{ t('settings.sckit') }}</option>
            <option value="black_hole">{{ t('settings.blackhole') }}</option>
          </select>
        </label>
        <p>ScreenCaptureKit 更原生；BlackHole 更适合你已经配好虚拟声卡的场景。</p>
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
</script>

<style scoped>
.advanced-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

.hero-card,
.panel-card {
  border-radius: var(--radius-xl);
  border: 1px solid var(--line);
  background: var(--panel);
  box-shadow: var(--elevation-2);
  backdrop-filter: blur(16px);
}

.hero-card {
  padding: var(--space-6);
}

.eyebrow,
.panel-kicker {
  font-size: var(--text-2xs);
  font-weight: 800;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: var(--muted-soft);
}

.hero-card h1,
.panel-card h2 {
  margin: var(--space-1) 0 var(--space-2);
  color: var(--ink);
}

.hero-card p,
.panel-card p {
  margin: 0;
  color: var(--muted);
  line-height: 1.7;
}

.advanced-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-5);
}

.range-row,
.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.range-row input[type='range'] {
  flex: 1;
}

.range-row strong {
  min-width: 72px;
  text-align: right;
  color: var(--accent-strong);
}

.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.field span {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--ink-soft);
}

.field select {
  min-height: var(--input-h-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.88);
  color: var(--ink);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
}
</style>
