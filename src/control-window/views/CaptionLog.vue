<template>
  <div class="log-page">
    <!-- Hero Surface -->
    <section class="hero-surface">
      <div class="hero-content">
        <span class="eyebrow">{{ t('logView.kicker') }}</span>
        <h1 class="hero-title">{{ t('caption.log') }}</h1>
        <p class="hero-subtitle">{{ t('logView.description') }}</p>
      </div>
      <div class="hero-actions">
        <button class="btn-outlined" @click="captionStore.clear()">
          <M3Icon name="delete" :size="18" />
          <span>{{ t('caption.clear') }}</span>
        </button>
        <button class="btn-tonal" @click="doExportSrt()">
          <M3Icon name="file_download" :size="18" />
          <span>{{ t('caption.exportSrt') }}</span>
        </button>
        <button class="btn-filled" @click="doExportJson()">
          <M3Icon name="download" :size="18" />
          <span>{{ t('caption.exportJson') }}</span>
        </button>
      </div>
    </section>

    <!-- Log Surface -->
    <section class="log-surface">
      <header class="log-header">
        <strong class="log-count">{{ finalItems.length }} {{ t('logView.finalCountUnit') }}</strong>
        <span class="log-filter">{{ t('logView.finalOnly') }}</span>
      </header>
      <div ref="logBodyRef" class="log-body">
        <div v-if="captionStore.log.length === 0" class="log-empty">
          <M3Icon name="subtitles" :size="48" />
          <p>{{ t('logView.empty') }}</p>
          <p class="log-empty-hint">{{ t('logView.emptyHint') || 'Start captioning to see transcript history here.' }}</p>
        </div>
        <article v-for="item in finalItems" :key="item.sentence_id" class="log-row">
          <div class="log-time">{{ formatTime(item.begin_time) }}</div>
          <div class="log-copy">
            <div class="log-text">{{ item.text }}</div>
            <div v-if="item.translation" class="log-trans">{{ item.translation }}</div>
          </div>
        </article>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'

import { useI18n } from '../../i18n'
import { useCaptionStore } from '../../stores/caption'
import M3Icon from '../icons/M3Icon.vue'

const captionStore = useCaptionStore()
const { t } = useI18n()
const logBodyRef = ref<HTMLElement | null>(null)

const finalItems = computed(() => captionStore.log.filter(item => item.sentence_end))

watch(finalItems, async () => {
  await nextTick()
  logBodyRef.value?.scrollTo({ top: logBodyRef.value.scrollHeight, behavior: 'smooth' })
})

function formatTime(ms: number): string {
  const totalSeconds = Math.floor(ms / 1000)
  const minutes = Math.floor(totalSeconds / 60)
  const hours = Math.floor(minutes / 60)

  return `${String(hours).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}:${String(totalSeconds % 60).padStart(2, '0')}`
}

async function download(content: string, filename: string, type: string) {
  const blob = new Blob([content], { type })
  const url = URL.createObjectURL(blob)
  const anchor = document.createElement('a')
  anchor.href = url
  anchor.download = filename
  anchor.click()
  URL.revokeObjectURL(url)
}

async function doExportSrt() {
  await download(await captionStore.exportSrt(), 'captions.srt', 'text/plain')
}

async function doExportJson() {
  await download(await captionStore.exportJson(), 'captions.json', 'application/json')
}
</script>

<style scoped>
.log-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
  height: 100%;
}

/* ── Hero Surface ── */
.hero-surface {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-5);
  padding: var(--space-6);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.hero-content {
  flex: 1;
  min-width: 0;
}

.eyebrow {
  display: block;
  font-size: var(--text-2xs);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--md-sys-color-on-surface-variant);
  margin-bottom: var(--space-1);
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
  flex-wrap: wrap;
  gap: var(--space-2);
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
  transition: background 0.15s ease;
}

.btn-filled {
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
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

/* ── Log Surface ── */
.log-surface {
  overflow: hidden;
  flex: 1;
  display: flex;
  flex-direction: column;
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.log-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding: var(--space-4) var(--space-5);
  border-bottom: 1px solid var(--md-sys-color-outline-variant);
}

.log-count {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.log-filter {
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
}

.log-body {
  flex: 1;
  overflow-y: auto;
}

.log-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--space-3);
  padding: var(--space-8);
  text-align: center;
  color: var(--md-sys-color-on-surface-variant);
}

.log-empty p {
  margin: 0;
}

.log-empty-hint {
  font-size: var(--text-sm);
  opacity: 0.7;
}

.log-row {
  display: grid;
  grid-template-columns: 112px minmax(0, 1fr);
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5);
  border-bottom: 1px solid var(--md-sys-color-outline-variant);
  transition: background 0.1s ease;
}

.log-row:hover {
  background: var(--md-sys-color-surface-container-high);
}

.log-time {
  font-family: var(--font-mono);
  color: var(--md-sys-color-on-surface-variant);
  font-size: var(--text-xs);
}

.log-copy {
  min-width: 0;
}

.log-text {
  color: var(--md-sys-color-on-surface);
  line-height: 1.7;
}

.log-trans {
  margin-top: var(--space-1);
  color: var(--md-sys-color-primary);
  line-height: 1.6;
}

/* ── Responsive ── */
@media (max-width: 840px) {
  .hero-surface {
    flex-direction: column;
    align-items: flex-start;
  }

  .hero-actions {
    width: 100%;
  }
}

@media (max-width: 600px) {
  .log-row {
    grid-template-columns: 1fr;
    gap: var(--space-2);
  }
}
</style>
