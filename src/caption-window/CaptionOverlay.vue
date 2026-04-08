<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { invoke } from '@tauri-apps/api/core'
import { useCaptionStore } from '../stores/caption'
import { hideCaptionWindow, focusControlWindow } from '../shared/captionWindow'
import { useI18n } from '../i18n'

const { t } = useI18n()
const captionStore = useCaptionStore()
const windowHandle = getCurrentWindow()

const isPinned = ref(false)
const isAlwaysOnTop = ref(true)
const mousePollInterval = ref<number | null>(null)
const isMouseInRail = ref(false)

const RAIL_WIDTH = 32 // Width of the rail in pixels

const currentCaption = computed(() => captionStore.current)
const previousCaption = computed(() => captionStore.previous)

async function setIgnoreCursor(ignore: boolean) {
  try {
    await invoke('set_caption_ignore_cursor', { ignore })
  } catch (error) {
    console.error('Failed to set ignore cursor:', error)
  }
}

async function togglePin() {
  isPinned.value = !isPinned.value
  await setIgnoreCursor(isPinned.value)

  if (isPinned.value) {
    startMousePolling()
  } else {
    stopMousePolling()
  }
}

async function toggleAlwaysOnTop() {
  isAlwaysOnTop.value = !isAlwaysOnTop.value
  await windowHandle.setAlwaysOnTop(isAlwaysOnTop.value)
}

function startMousePolling() {
  if (mousePollInterval.value !== null) return

  // Poll mouse position every 100ms when in click-through mode
  mousePollInterval.value = window.setInterval(async () => {
    try {
      const [mouseX, mouseY] = await invoke<[number, number]>('get_mouse_position')
      const [winX, winY, winWidth, winHeight] = await invoke<[number, number, number, number]>('get_caption_frame')

      // Check if mouse is within the window's rail area (right side of the window)
      // Note: macOS coordinate system has Y=0 at bottom-left, but NSPoint from mouseLocation
      // returns flipped coordinates (Y=0 at top-left) when using mouseLocation
      const inWindowX = mouseX >= winX && mouseX <= winX + winWidth
      const inWindowY = mouseY >= winY && mouseY <= winY + winHeight
      const inRailX = mouseX >= winX + winWidth - RAIL_WIDTH

      const wasInRail = isMouseInRail.value
      isMouseInRail.value = inWindowX && inWindowY && inRailX

      // Only update ignore state when rail hover state changes
      if (isMouseInRail.value !== wasInRail) {
        await setIgnoreCursor(!isMouseInRail.value)
      }
    } catch {
      // Silently fail if window is not available
    }
  }, 100)
}

function stopMousePolling() {
  if (mousePollInterval.value !== null) {
    clearInterval(mousePollInterval.value)
    mousePollInterval.value = null
  }
  isMouseInRail.value = false
}

// Watch for pin state changes to manage polling
watch(isPinned, (pinned) => {
  if (!pinned) {
    stopMousePolling()
  }
})

onMounted(async () => {
  isAlwaysOnTop.value = await windowHandle.isAlwaysOnTop()
})

onUnmounted(() => {
  stopMousePolling()
})
</script>

<template>
  <div class="caption-page">
    <div class="caption-body" data-tauri-drag-region role="log" aria-live="polite">
      <div v-if="previousCaption" class="caption-previous">
        <span class="caption-text">{{ previousCaption.text }}</span>
        <span v-if="previousCaption.translation" class="caption-translation">
          {{ previousCaption.translation }}
        </span>
      </div>
      <div v-if="currentCaption" class="caption-current">
        <span class="caption-text">{{ currentCaption.text }}</span>
        <span v-if="currentCaption.translation" class="caption-translation">
          {{ currentCaption.translation }}
        </span>
      </div>
    </div>
    <aside class="rail" :class="{ 'rail-active': isMouseInRail }">
      <button class="rail-btn" @click="hideCaptionWindow" :title="t('caption.hideWindow')" :aria-label="t('caption.hideWindow')">✕</button>
      <button class="rail-btn" @click="focusControlWindow" :title="t('caption.openSettings')" :aria-label="t('caption.openSettings')">⚙</button>
      <button class="rail-btn" @click="togglePin" :title="isPinned ? t('caption.cancelClickThrough') : t('caption.clickThrough')" :aria-label="isPinned ? t('caption.cancelClickThrough') : t('caption.clickThrough')">
        {{ isPinned ? '◉' : '○' }}
      </button>
      <button class="rail-btn" @click="toggleAlwaysOnTop" :title="isAlwaysOnTop ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')" :aria-label="isAlwaysOnTop ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')">
        {{ isAlwaysOnTop ? '▲' : '—' }}
      </button>
    </aside>
    <div class="resize-handle resize-left" @mousedown="windowHandle.startResizeDragging('West')"></div>
    <div class="resize-handle resize-right" @mousedown="windowHandle.startResizeDragging('East')"></div>
  </div>
</template>

<style scoped>
.caption-page {
  position: relative;
  width: 100%;
  height: 100%;
  display: flex;
  border-radius: 8px;
  overflow: hidden;
  background: rgba(0, 0, 0, 0.001); /* Key: receive mouse events on transparent window */
  border: 1px solid rgba(255, 255, 255, 0.15);
}

.caption-body {
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  align-items: center;
  text-align: center;
  padding: 16px;
  background: var(--cap-bg-color, rgba(10, 10, 10, 0.78));
  color: var(--cap-text-color, #ffffff);
  font-size: var(--cap-font-size, 1rem);
  overflow: hidden;
  -webkit-app-region: drag;
}

.caption-previous {
  opacity: 0.6;
  margin-bottom: 8px;
  text-align: center;
  width: 100%;
}

.caption-current {
  font-weight: 500;
  text-align: center;
  width: 100%;
}

.caption-text {
  display: block;
}

.caption-translation {
  display: block;
  font-size: 0.85em;
  opacity: 0.75;
  margin-top: 4px;
}

.rail {
  width: 32px;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 8px 0;
  gap: 4px;
  background: rgba(0, 0, 0, 0.6);
  opacity: 0;
  transition: opacity 0.15s ease;
  -webkit-app-region: no-drag;
}

.caption-page:hover .rail,
.rail-active {
  opacity: 1;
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

.resize-handle {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 4px;
  cursor: ew-resize;
  -webkit-app-region: no-drag;
}

.resize-left {
  left: 0;
}

.resize-right {
  right: 0;
}
</style>
