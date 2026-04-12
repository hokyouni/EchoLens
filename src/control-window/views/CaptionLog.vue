<template>
  <div class="log-page">
    <section class="hero-card">
      <div>
        <div class="eyebrow">{{ t('logView.kicker') }}</div>
        <h1>{{ t('caption.log') }}</h1>
        <p>{{ t('logView.description') }}</p>
      </div>
      <div class="hero-actions">
        <button class="soft-btn" @click="captionStore.clear()">{{ t('caption.clear') }}</button>
        <button class="soft-btn" @click="doExportSrt()">{{ t('caption.exportSrt') }}</button>
        <button class="primary-btn" @click="doExportJson()">{{ t('caption.exportJson') }}</button>
      </div>
    </section>

    <section class="log-card">
      <header class="log-header">
        <strong>{{ finalItems.length }} {{ t('logView.finalCountUnit') }}</strong>
        <span>{{ t('logView.finalOnly') }}</span>
      </header>
      <div ref="logBodyRef" class="log-body">
        <div v-if="captionStore.log.length === 0" class="log-empty">{{ t('logView.empty') }}</div>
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

.hero-card,
.log-card {
  border-radius: var(--radius-xl);
  border: 1px solid var(--line);
  background: var(--panel);
  box-shadow: var(--elevation-2);
  backdrop-filter: blur(16px);
}

.hero-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-5);
  padding: var(--space-6);
}

.eyebrow {
  font-size: var(--text-2xs);
  font-weight: 800;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: var(--muted-soft);
}

.hero-card h1 {
  margin: var(--space-1) 0 var(--space-2);
  color: var(--ink);
}

.hero-card p {
  margin: 0;
  color: var(--muted);
  line-height: 1.7;
}

.hero-actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.soft-btn,
.primary-btn {
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.72);
  color: var(--ink-soft);
  cursor: pointer;
  font-size: var(--text-sm);
  font-family: inherit;
}

.primary-btn {
  border-color: transparent;
  background: linear-gradient(135deg, var(--accent), var(--accent-strong));
  color: #fff;
  font-weight: 700;
}

.log-card {
  overflow: hidden;
  flex: 1;
  display: flex;
  flex-direction: column;
}

.log-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding: var(--space-4) var(--space-5);
  border-bottom: 1px solid var(--line);
  color: var(--muted);
  font-size: var(--text-sm);
}

.log-body {
  flex: 1;
  overflow-y: auto;
}

.log-empty {
  padding: var(--space-8);
  text-align: center;
  color: var(--muted-soft);
}

.log-row {
  display: grid;
  grid-template-columns: 112px minmax(0, 1fr);
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5);
  border-bottom: 1px solid rgba(40, 27, 15, 0.06);
}

.log-time {
  font-family: var(--font-mono);
  color: var(--muted-soft);
  font-size: var(--text-xs);
}

.log-copy {
  min-width: 0;
}

.log-text {
  color: var(--ink);
  line-height: 1.7;
}

.log-trans {
  margin-top: var(--space-1);
  color: var(--sky);
  line-height: 1.6;
}

@media (max-width: 920px) {
  .hero-card,
  .log-header,
  .log-row {
    grid-template-columns: 1fr;
    flex-direction: column;
    align-items: flex-start;
  }
}
</style>
