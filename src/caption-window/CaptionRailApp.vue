<script setup lang="ts">
import { computed, onMounted } from 'vue'

import { useI18n } from '../i18n'
import { focusControlWindow } from '../shared/captionWindow'
import { useConfigStore } from '../stores/config'
import { useOverlayStore } from '../stores/overlay'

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

<template>
  <aside class="rail">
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
      :title="clickThroughEnabled ? t('caption.cancelClickThrough') : t('caption.clickThrough')"
      :aria-label="clickThroughEnabled ? t('caption.cancelClickThrough') : t('caption.clickThrough')"
      @click="overlayStore.setClickThrough(!clickThroughEnabled)"
    >
      {{ clickThroughEnabled ? '◉' : '○' }}
    </button>
    <button
      data-testid="rail-topmost"
      class="rail-btn"
      :title="alwaysOnTop ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')"
      :aria-label="alwaysOnTop ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')"
      @click="overlayStore.setAlwaysOnTop(!alwaysOnTop)"
    >
      {{ alwaysOnTop ? '▲' : '—' }}
    </button>
  </aside>
</template>

<style>
html,
body,
#app {
  margin: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: transparent;
}
</style>

<style scoped>
.rail {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-start;
  gap: 4px;
  padding: 8px 2px;
  box-sizing: border-box;
  background: rgba(0, 0, 0, 0.6);
}

.rail-btn {
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  color: rgba(255, 255, 255, 0.8);
  cursor: pointer;
  border-radius: 4px;
  font-size: 14px;
}

.rail-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}
</style>
