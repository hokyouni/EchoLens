<script setup lang="ts">
import { computed, onMounted, onUnmounted } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'
import { useOverlayStore } from '../stores/overlay'

const captionStore = useCaptionStore()
const configStore = useConfigStore()
const overlayStore = useOverlayStore()
const windowHandle = getCurrentWindow()
const unlisteners: Array<() => void> = []
let unmounted = false

const currentCaption = computed(() => captionStore.current)
const previousCaption = computed(() => captionStore.previous)
const captionStyle = computed(() => configStore.config.caption_style)
const showPreviousCaption = computed(() => {
  return captionStyle.value.show_prev && previousCaption.value
})

function shouldShowTranslation(translation: string) {
  return captionStyle.value.show_translation && Boolean(translation)
}

async function syncRailBounds() {
  const position = await windowHandle.outerPosition()
  const size = await windowHandle.outerSize()

  await overlayStore.syncRailBounds({
    x: position.x,
    y: position.y,
    width: size.width,
    height: size.height,
  })
}

async function registerUnlistener(unlistenerPromise: Promise<() => void>) {
  const unlistener = await unlistenerPromise

  if (unmounted) {
    unlistener()
    return false
  }

  unlisteners.push(unlistener)
  return true
}

onMounted(async () => {
  const movedRegistration = registerUnlistener(windowHandle.onMoved(syncRailBounds))
  const resizedRegistration = registerUnlistener(windowHandle.onResized(syncRailBounds))
  const [movedRegistered, resizedRegistered] = await Promise.all([
    movedRegistration,
    resizedRegistration,
  ])

  if (!movedRegistered || !resizedRegistered || unmounted) {
    return
  }

  await syncRailBounds()
})

onUnmounted(() => {
  unmounted = true
  unlisteners.forEach((fn) => fn())
})
</script>

<template>
  <div class="caption-page">
    <div class="caption-body" data-tauri-drag-region role="log" aria-live="polite">
      <div class="caption-surface" data-tauri-drag-region>
        <div v-if="showPreviousCaption" class="caption-previous" data-tauri-drag-region>
          <span class="caption-text" data-tauri-drag-region>{{ previousCaption?.text }}</span>
          <span
            v-if="shouldShowTranslation(previousCaption?.translation ?? '')"
            class="caption-translation"
            data-tauri-drag-region
          >
            {{ previousCaption?.translation }}
          </span>
        </div>
        <div v-if="currentCaption" class="caption-current" data-tauri-drag-region>
          <span class="caption-text" data-tauri-drag-region>{{ currentCaption.text }}</span>
          <span
            v-if="shouldShowTranslation(currentCaption.translation)"
            class="caption-translation"
            data-tauri-drag-region
          >
            {{ currentCaption.translation }}
          </span>
        </div>
      </div>
    </div>
    <div class="resize-handle resize-left" @mousedown="windowHandle.startResizeDragging('West')"></div>
    <div class="resize-handle resize-right" @mousedown="windowHandle.startResizeDragging('East')"></div>
  </div>
</template>

<style scoped>
.caption-page {
  position: relative;
  display: flex;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: transparent;
  user-select: none;
}

.caption-body {
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  align-items: center;
  padding: 10px 12px;
  overflow: hidden;
  cursor: grab;
}

.caption-surface {
  width: fit-content;
  max-width: min(100%, var(--cap-max-width, 580px));
  border-radius: var(--cap-radius, 12px);
  border: 1px solid var(--cap-border-color, rgba(255, 255, 255, 0.14));
  padding: var(--cap-pad-v, 8px) var(--cap-pad-h, 20px);
  background: var(--cap-bg-color, rgba(10, 10, 10, 0.78));
  box-shadow: var(--cap-shadow, 0 18px 40px rgba(0, 0, 0, 0.24));
  backdrop-filter: var(--cap-blur, none);
  -webkit-backdrop-filter: var(--cap-blur, none);
  text-align: center;
}

.caption-previous {
  opacity: var(--cap-prev-opacity, 0.35);
  margin-bottom: 8px;
  text-align: center;
  width: 100%;
}

.caption-current {
  text-align: center;
  width: 100%;
}

.caption-text {
  display: block;
  font-family: var(--cap-font-family, system-ui);
  font-size: var(--cap-font-size, 1rem);
  font-weight: var(--cap-font-weight, 500);
  color: var(--cap-text-color, #ffffff);
  line-height: 1.45;
  word-break: break-word;
}

.caption-translation {
  display: block;
  font-family: var(--cap-font-family, system-ui);
  font-size: calc(var(--cap-font-size, 1rem) * 0.76);
  font-weight: var(--cap-font-weight, 500);
  color: var(--cap-trans-color, #6A9BCC);
  margin-top: 4px;
  line-height: 1.4;
  word-break: break-word;
}

.caption-previous .caption-text,
.caption-previous .caption-translation {
  font-size: calc(var(--cap-font-size, 1rem) * 0.76);
}

.resize-handle {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 4px;
  cursor: ew-resize;
}

.resize-left {
  left: 0;
}

.resize-right {
  right: 0;
}
</style>
