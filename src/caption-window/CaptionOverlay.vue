<template>
  <div v-show="showOverlay" class="overlay-root">
    <button class="resize-handle resize-handle-left" title="调整字幕窗宽度" @mousedown.prevent="startResize('West')" />

    <div ref="frameRef" class="overlay-frame">
      <div
        data-tauri-drag-region
        class="overlay-body"
        :class="{ 'overlay-body-placeholder': showPlaceholder }"
      >
        <template v-if="captionStore.current">
          <span v-if="configStore.config.caption_style.show_prev && captionStore.previous" class="caption-prev">
            {{ captionStore.previous.text }}
          </span>
          <span class="caption-main">
            {{ captionStore.current.text }}<span class="cursor" />
          </span>
          <span
            v-if="configStore.config.caption_style.show_translation && captionStore.current.translation"
            class="caption-trans"
          >
            {{ captionStore.current.translation }}
          </span>
        </template>
        <span v-else data-testid="caption-placeholder" class="caption-placeholder">
          {{ placeholderText }}
        </span>
      </div>

      <aside
        class="overlay-rail"
        @mouseenter="onRailEnter()"
        @mouseleave="onRailLeave()"
      >
        <button
          data-testid="btn-pin"
          class="rail-btn"
          :class="{ active: isPinned }"
          title="鼠标穿透（Pin）"
          @click="togglePin()"
        >
          {{ isPinned ? '📌' : '○' }}
        </button>
        <button class="rail-btn" :class="{ active: isAlwaysOnTop }" title="切换窗口置顶" @click="toggleAlwaysOnTop()">
          {{ isAlwaysOnTop ? '顶' : '层' }}
        </button>
        <button class="rail-btn" :title="`切换窗口位置：${windowModeLabel}`" @click="cycleWindowMode()">
          {{ windowModeShort }}
        </button>
        <button class="rail-btn" title="打开控制窗口" @click="openControlWindow()">
          设
        </button>
        <button class="rail-btn" title="隐藏字幕窗" @click="hideOverlayWindow()">
          ×
        </button>
      </aside>
    </div>

    <button class="resize-handle resize-handle-right" title="调整字幕窗宽度" @mousedown.prevent="startResize('East')" />
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { PhysicalSize, getCurrentWindow } from '@tauri-apps/api/window'

import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'
import { useEngineStore } from '../stores/engine'
import {
  focusControlWindow,
  hideCaptionWindow,
  readCurrentCaptionWindowPosition,
  syncCurrentCaptionWindowPosition,
} from '../shared/captionWindow'
import type { CaptionPosition } from '../types'

const MIN_OVERLAY_HEIGHT = 92
const MIN_CAPTION_WIDTH = 320
const MAX_CAPTION_WIDTH = 1100
const RAIL_WIDTH = 44
const FRAME_PADDING = 28

const captionStore = useCaptionStore()
const configStore = useConfigStore()
const engineStore = useEngineStore()

const frameRef = ref<HTMLElement | null>(null)
const isAlwaysOnTop = ref(true)
const isPinned = ref(false)

let resizeObserver: ResizeObserver | null = null
const cleanupFns: Array<() => void> = []
let syncingWindowPosition = false
let moveTimer: number | undefined
let resizeTimer: number | undefined
let heightTimer: number | undefined

const showPlaceholder = computed(
  () => !captionStore.current && engineStore.status !== 'stopped',
)

const showOverlay = computed(
  () => Boolean(captionStore.current) || showPlaceholder.value,
)

const placeholderText = computed(() => {
  if (engineStore.status === 'starting') {
    return '正在启动字幕窗口…'
  }

  if (engineStore.status === 'stopping') {
    return '正在停止识别…'
  }

  return '正在监听语音输入…'
})

const windowModeLabel = computed(() => {
  switch (configStore.config.caption_style.position.type) {
    case 'top_dock':
      return '顶部停靠'
    case 'bottom_dock':
      return '底部停靠'
    default:
      return '自由浮动'
  }
})

const windowModeShort = computed(() => {
  switch (configStore.config.caption_style.position.type) {
    case 'top_dock':
      return '上'
    case 'bottom_dock':
      return '下'
    default:
      return '浮'
  }
})

function clearTimer(timer: number | undefined) {
  if (timer !== undefined) {
    window.clearTimeout(timer)
  }
}

async function refreshAlwaysOnTop() {
  isAlwaysOnTop.value = await getCurrentWindow().isAlwaysOnTop()
}

async function applyWindowPosition(position: CaptionPosition) {
  syncingWindowPosition = true

  try {
    await syncCurrentCaptionWindowPosition(position)
  } finally {
    window.setTimeout(() => {
      syncingWindowPosition = false
    }, 120)
  }
}

function scheduleWindowHeightSync() {
  clearTimer(heightTimer)
  heightTimer = window.setTimeout(async () => {
    if (!frameRef.value || !showOverlay.value) {
      return
    }

    const windowHandle = getCurrentWindow()
    const currentSize = await windowHandle.innerSize()
    const nextHeight = Math.max(
      MIN_OVERLAY_HEIGHT,
      Math.ceil(frameRef.value.getBoundingClientRect().height + FRAME_PADDING),
    )

    if (Math.abs(currentSize.height - nextHeight) < 3) {
      return
    }

    await windowHandle.setSize(new PhysicalSize(currentSize.width, nextHeight))
  }, 16)
}

function scheduleFloatingPositionSave(position: { x: number; y: number }) {
  if (syncingWindowPosition) {
    return
  }

  clearTimer(moveTimer)
  moveTimer = window.setTimeout(async () => {
    const nextPosition: CaptionPosition = {
      type: 'floating',
      x: Math.round(position.x),
      y: Math.round(position.y),
    }
    const currentPosition = configStore.config.caption_style.position

    if (
      currentPosition.type === 'floating'
      && currentPosition.x === nextPosition.x
      && currentPosition.y === nextPosition.y
    ) {
      return
    }

    configStore.config.caption_style.position = nextPosition
    await configStore.save()
  }, 240)
}

function scheduleCaptionWidthSave(width: number) {
  const nextWidth = Math.max(
    MIN_CAPTION_WIDTH,
    Math.min(MAX_CAPTION_WIDTH, Math.round(width - RAIL_WIDTH - FRAME_PADDING)),
  )

  if (Math.abs(configStore.config.caption_style.max_width - nextWidth) < 12) {
    return
  }

  clearTimer(resizeTimer)
  resizeTimer = window.setTimeout(async () => {
    configStore.config.caption_style.max_width = nextWidth
    await configStore.save()
  }, 260)
}

async function togglePin() {
  isPinned.value = !isPinned.value
  await getCurrentWindow().setIgnoreCursorEvents(isPinned.value)
}

async function onRailEnter() {
  if (isPinned.value) {
    await getCurrentWindow().setIgnoreCursorEvents(false)
  }
}

async function onRailLeave() {
  if (isPinned.value) {
    await getCurrentWindow().setIgnoreCursorEvents(true)
  }
}

async function toggleAlwaysOnTop() {
  const windowHandle = getCurrentWindow()
  const nextValue = !(await windowHandle.isAlwaysOnTop())

  await windowHandle.setAlwaysOnTop(nextValue)
  isAlwaysOnTop.value = nextValue
}

async function cycleWindowMode() {
  const order: Array<CaptionPosition['type']> = ['floating', 'bottom_dock', 'top_dock']
  const currentType = configStore.config.caption_style.position.type
  const currentIndex = order.indexOf(currentType)
  const nextType = order[(currentIndex + 1) % order.length]

  configStore.config.caption_style.position = nextType === 'floating'
    ? await readCurrentCaptionWindowPosition()
    : { type: nextType }

  await configStore.save()
}

async function openControlWindow() {
  await focusControlWindow()
}

async function hideOverlayWindow() {
  await hideCaptionWindow()
}

async function startResize(direction: 'West' | 'East') {
  await getCurrentWindow().startResizeDragging(direction)
}

onMounted(async () => {
  await refreshAlwaysOnTop()
  await applyWindowPosition(configStore.config.caption_style.position)

  cleanupFns.push(await getCurrentWindow().onMoved(({ payload }) => {
    scheduleFloatingPositionSave(payload)
  }))

  cleanupFns.push(await getCurrentWindow().onResized(({ payload }) => {
    scheduleCaptionWidthSave(payload.width)
    scheduleWindowHeightSync()
  }))

  resizeObserver = new ResizeObserver(() => {
    scheduleWindowHeightSync()
  })

  if (frameRef.value) {
    resizeObserver.observe(frameRef.value)
  }

  scheduleWindowHeightSync()
})

watch(
  () => configStore.config.caption_style.position,
  position => {
    void applyWindowPosition(position)
  },
  { deep: true },
)

watch(showOverlay, async value => {
  if (!value) {
    return
  }

  await nextTick()
  scheduleWindowHeightSync()
})

onBeforeUnmount(() => {
  cleanupFns.forEach(unlisten => unlisten())
  resizeObserver?.disconnect()
  clearTimer(moveTimer)
  clearTimer(resizeTimer)
  clearTimer(heightTimer)
})
</script>

<style scoped>
.overlay-root {
  position: relative;
  width: 100%;
  padding: 12px;
  box-sizing: border-box;
}

.overlay-frame {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 44px;
  width: min(100%, calc(var(--cap-max-width) + 72px));
  margin: 0 auto;
  border-radius: calc(var(--cap-radius) + 6px);
  overflow: hidden;
  box-shadow: 0 24px 48px rgba(10, 10, 10, 0.28);
  border: 1px solid color-mix(in srgb, var(--cap-text-color) 14%, transparent);
}

.overlay-body {
  background: color-mix(in srgb, var(--cap-bg-color) calc(var(--cap-bg-opacity) * 100%), transparent);
  backdrop-filter: var(--cap-blur);
  -webkit-backdrop-filter: var(--cap-blur);
  padding: var(--cap-pad-v) var(--cap-pad-h);
  text-align: center;
  cursor: grab;
}

.overlay-body:active {
  cursor: grabbing;
}

.overlay-body-placeholder {
  min-width: 320px;
}

.overlay-rail {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-1, 4px);
  padding: 8px 0;
  background: color-mix(in srgb, var(--cap-bg-color) 65%, rgba(10, 10, 10, 0.44));
  border-left: 1px solid color-mix(in srgb, var(--cap-text-color) 14%, transparent);
  opacity: 0;
  transition: opacity 0.18s ease;
}

.overlay-frame:hover .overlay-rail {
  opacity: 1;
}

.rail-btn,
.resize-handle {
  appearance: none;
  border: none;
  background: transparent;
  color: var(--cap-text-color);
  font: inherit;
}

.rail-btn {
  width: 30px;
  height: 30px;
  border-radius: 10px;
  cursor: pointer;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  transition: background 0.15s ease, opacity 0.15s ease;
  opacity: 0.82;
}

.rail-btn:hover,
.rail-btn.active {
  background: rgba(255, 255, 255, 0.14);
  opacity: 1;
}

.resize-handle {
  position: absolute;
  top: 16px;
  bottom: 16px;
  width: 14px;
  cursor: ew-resize;
}

.resize-handle-left {
  left: 0;
}

.resize-handle-right {
  right: 0;
}

.caption-prev {
  display: block;
  font-family: var(--cap-font-family);
  font-size: calc(var(--cap-font-size) * 0.75);
  font-weight: var(--cap-font-weight);
  color: var(--cap-text-color);
  opacity: var(--cap-prev-opacity);
  margin-bottom: 2px;
}

.caption-main {
  display: block;
  font-family: var(--cap-font-family);
  font-size: var(--cap-font-size);
  font-weight: var(--cap-font-weight);
  color: var(--cap-text-color);
  line-height: 1.35;
}

.caption-trans {
  display: block;
  margin-top: 2px;
  font-family: var(--cap-font-family);
  font-size: calc(var(--cap-font-size) * 0.75);
  color: var(--cap-trans-color);
  line-height: 1.4;
}

.caption-placeholder {
  display: block;
  font-family: var(--cap-font-family);
  font-size: calc(var(--cap-font-size) * 0.82);
  font-weight: var(--cap-font-weight);
  color: var(--cap-text-color);
  opacity: 0.78;
  letter-spacing: 0.04em;
}

.cursor {
  display: inline-block;
  width: 1.5px;
  height: 0.85em;
  background: currentColor;
  vertical-align: middle;
  margin-left: 2px;
  border-radius: 1px;
  animation: blink 1.1s ease-in-out infinite;
}

@keyframes blink {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0;
  }
}
</style>
