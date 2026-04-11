<template>
  <StyleProvider>
    <div class="rail-page">
      <aside class="rail" aria-label="Caption window controls">
        <button
          data-testid="rail-hide"
          class="rail-btn"
          :title="t('caption.hideWindow')"
          :aria-label="t('caption.hideWindow')"
          @click="overlayStore.hide('user')"
        >
          ✕
        </button>
        <button
          data-testid="rail-settings"
          class="rail-btn"
          :title="t('caption.openSettings')"
          :aria-label="t('caption.openSettings')"
          @click="focusControlWindow"
        >
          ⚙
        </button>
        <button
          data-testid="rail-click-through"
          class="rail-btn"
          :class="{ active: clickThroughEnabled }"
          :title="clickThroughEnabled ? t('caption.cancelClickThrough') : t('caption.clickThrough')"
          :aria-label="clickThroughEnabled ? t('caption.cancelClickThrough') : t('caption.clickThrough')"
          @click="overlayStore.setClickThrough(!clickThroughEnabled)"
        >
          {{ clickThroughEnabled ? '◉' : '○' }}
        </button>
        <button
          data-testid="rail-topmost"
          class="rail-btn"
          :class="{ active: alwaysOnTop }"
          :title="alwaysOnTop ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')"
          :aria-label="alwaysOnTop ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')"
          @click="overlayStore.setAlwaysOnTop(!alwaysOnTop)"
        >
          {{ alwaysOnTop ? '▲' : '—' }}
        </button>
      </aside>
    </div>
  </StyleProvider>
</template>

<script setup lang="ts">
import { computed, onMounted } from 'vue'

import { useI18n } from '../i18n'
import { focusControlWindow } from '../shared/captionWindow'
import { useConfigStore } from '../stores/config'
import { useOverlayStore } from '../stores/overlay'
import StyleProvider from './StyleProvider.vue'

const { t } = useI18n()
const configStore = useConfigStore()
const overlayStore = useOverlayStore()

const clickThroughEnabled = computed(() => overlayStore.state.click_through)
const alwaysOnTop = computed(() => overlayStore.state.always_on_top)

onMounted(async () => {
  await Promise.all([configStore.init(), overlayStore.init()])
  await configStore.load()
})
</script>

<style scoped>
.rail-page {
  width: 100%;
  height: 100%;
  background: transparent;
  user-select: none;
  -webkit-user-select: none;
}

.rail {
  position: relative;
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-evenly;
  padding: 6px 0;
  box-sizing: border-box;
  border-left: 1px solid var(--cap-toolbar-line, rgba(255, 255, 255, 0.08));
  background: rgba(255, 255, 255, 0.02);
  border-top-right-radius: var(--cap-radius, 12px);
  border-bottom-right-radius: var(--cap-radius, 12px);
}

.rail-btn {
  width: 24px;
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  color: var(--cap-text-color, rgba(255, 255, 255, 0.82));
  cursor: pointer;
  border-radius: 8px;
  font-size: 13px;
  transition: background 0.16s ease, color 0.16s ease;
}

.rail-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}

.rail-btn.active {
  color: var(--cap-trans-color, #6A9BCC);
}
</style>
