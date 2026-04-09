<script setup lang="ts">
import { computed, onMounted, onUnmounted } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

import { useCaptionStore } from '../stores/caption'
import { useOverlayStore } from '../stores/overlay'

const captionStore = useCaptionStore()
const overlayStore = useOverlayStore()
const windowHandle = getCurrentWindow()
const unlisteners: Array<() => void> = []
let unmounted = false

const currentCaption = computed(() => captionStore.current)
const previousCaption = computed(() => captionStore.previous)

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

async function startDragging() {
  await windowHandle.startDragging()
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
    <div class="caption-body" @mousedown="startDragging" role="log" aria-live="polite">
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
    <div class="resize-handle resize-left" @mousedown="windowHandle.startResizeDragging('West')"></div>
    <div class="resize-handle resize-right" @mousedown="windowHandle.startResizeDragging('East')"></div>
  </div>
</template>

<style scoped>
.caption-page {
  position: relative;
  width: 100%;
  height: 100%;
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
  cursor: grab;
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
