<template>
  <div class="log-card">
    <div class="log-header">
      <span class="log-title">{{ t('caption.log') }}</span>
      <div class="log-actions">
        <button class="log-btn" @click="captionStore.clear()">{{ t('caption.clear') }}</button>
        <button class="log-btn" @click="doExportSrt()">{{ t('caption.exportSrt') }}</button>
        <button class="log-btn" @click="doExportJson()">{{ t('caption.exportJson') }}</button>
      </div>
    </div>
    <div ref="logBodyRef" class="log-body">
      <div v-if="captionStore.log.length === 0" class="log-empty">—</div>
      <div v-for="item in finalItems" :key="item.sentence_id" class="log-row">
        <span class="log-time">{{ formatTime(item.begin_time) }}</span>
        <div>
          <div class="log-text">{{ item.text }}</div>
          <div v-if="item.translation" class="log-trans">{{ item.translation }}</div>
        </div>
      </div>
    </div>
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
.log-card {
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: 10px;
  overflow: hidden;
  flex: 1;
  display: flex;
  flex-direction: column;
}

.log-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.55rem 0.85rem;
  border-bottom: 1px solid var(--border);
  background: var(--ivory3);
}

.log-title {
  font-size: 0.62rem;
  text-transform: uppercase;
  letter-spacing: 0.07em;
  color: var(--slate3);
  font-weight: 700;
}

.log-actions {
  display: flex;
  gap: 0.4rem;
}

.log-btn {
  font-size: 0.7rem;
  color: var(--slate3);
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: 5px;
  padding: 0.15rem 0.5rem;
  cursor: pointer;
}

.log-btn:hover {
  color: var(--clay);
  border-color: var(--clay);
}

.log-body {
  flex: 1;
  overflow-y: auto;
  padding: 0.5rem 0;
}

.log-empty {
  text-align: center;
  color: var(--slate3);
  font-size: 0.8rem;
  padding: 2rem;
}

.log-row {
  display: flex;
  gap: 0.75rem;
  padding: 0.3rem 0.85rem;
  border-bottom: 1px solid rgba(20, 20, 19, 0.05);
}

.log-row:last-child {
  border-bottom: none;
}

.log-time {
  font-size: 0.68rem;
  color: var(--slate3);
  flex-shrink: 0;
  font-family: monospace;
  padding-top: 1px;
}

.log-text {
  font-size: 0.78rem;
  color: var(--slate2);
  line-height: 1.45;
}

.log-trans {
  font-size: 0.7rem;
  color: var(--sky);
}
</style>
