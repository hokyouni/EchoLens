<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { PhysicalSize } from '@tauri-apps/api/dpi'
import { getCurrentWindow } from '@tauri-apps/api/window'

import { useI18n } from '../i18n'
import { focusControlWindow } from '../shared/captionWindow'
import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'
import { useEngineStore } from '../stores/engine'
import { useOverlayStore } from '../stores/overlay'
import { buildCaptionDisplay, estimateCaptionUnitsPerLine } from './textLayout'

const FRAME_MIN_HEIGHT_CSS = 124
const FRAME_MAX_HEIGHT_CSS = 240
const RAIL_GUTTER_WIDTH = 44
const railGutterWidth = `${RAIL_GUTTER_WIDTH}px`
const PREVIOUS_MAX_LINES = 1
const CURRENT_MAX_LINES = 2
const TRANSLATION_MAX_LINES = 1
const RESIZE_HANDLE_WIDTH = 16

const { t } = useI18n()
const captionStore = useCaptionStore()
const configStore = useConfigStore()
const engineStore = useEngineStore()
const overlayStore = useOverlayStore()
const windowHandle = getCurrentWindow()
const copyRef = ref<HTMLElement | null>(null)
const stackRef = ref<HTMLElement | null>(null)
const toolbarRef = ref<HTMLElement | null>(null)
const unlisteners: Array<() => void> = []
let resizeObserver: ResizeObserver | null = null
let unmounted = false
let heightSyncInFlight = false
let isUserResizing = false
let resizeEndTimer: ReturnType<typeof setTimeout> | null = null
const windowWidth = ref(720)

const currentCaption = computed(() => captionStore.current)
const previousCaption = computed(() => captionStore.previous)
const captionStyle = computed(() => configStore.config.caption_style)
const clickThroughEnabled = computed(() => overlayStore.state.click_through)
const showPreviousCaption = computed(() => captionStyle.value.show_prev && previousCaption.value)
const availableTextWidth = computed(() => {
  const horizontalPadding = (captionStyle.value.padding_h ?? 20) * 2
  const available = windowWidth.value - RAIL_GUTTER_WIDTH - horizontalPadding - RESIZE_HANDLE_WIDTH * 2 - 16
  return Math.max(240, available)
})
const mainLineUnits = computed(() =>
  estimateCaptionUnitsPerLine(availableTextWidth.value, captionStyle.value.font_size ?? 2),
)
const translationLineUnits = computed(() =>
  Math.max(mainLineUnits.value + 6, Math.floor(mainLineUnits.value / 0.76)),
)
const previousDisplayText = computed(() =>
  previousCaption.value
    ? buildCaptionDisplay(previousCaption.value.text, {
        maxUnits: mainLineUnits.value,
        maxLines: PREVIOUS_MAX_LINES,
      })
    : '',
)
const previousDisplayTranslation = computed(() =>
  previousCaption.value && shouldShowTranslation(previousCaption.value.translation)
    ? buildCaptionDisplay(previousCaption.value.translation, {
        maxUnits: translationLineUnits.value,
        maxLines: 1,
      })
    : '',
)
const currentDisplayText = computed(() =>
  currentCaption.value
    ? buildCaptionDisplay(currentCaption.value.text, {
        maxUnits: mainLineUnits.value,
        maxLines: CURRENT_MAX_LINES,
      })
    : '',
)
const currentDisplayTranslation = computed(() =>
  currentCaption.value && shouldShowTranslation(currentCaption.value.translation)
    ? buildCaptionDisplay(currentCaption.value.translation, {
        maxUnits: translationLineUnits.value,
        maxLines: TRANSLATION_MAX_LINES,
      })
    : '',
)
const placeholderText = computed(() => {
  if (currentCaption.value || showPreviousCaption.value) {
    return ''
  }

  if (engineStore.status === 'starting') {
    return t('caption.preparing')
  }

  if (engineStore.isRunning) {
    return t('caption.waiting')
  }

  return ''
})

function shouldShowTranslation(translation: string) {
  return captionStyle.value.show_translation && Boolean(translation)
}

async function syncBounds() {
  const position = await windowHandle.outerPosition()
  const size = await windowHandle.outerSize()
  const dpr = window.devicePixelRatio || 1
  windowWidth.value = size.width / dpr

  await overlayStore.syncBounds({
    x: position.x,
    y: position.y,
    width: size.width,
    height: size.height,
  })
}

async function syncWindowHeight(force = false) {
  if (!copyRef.value || !stackRef.value || heightSyncInFlight || isUserResizing) {
    return
  }

  const dpr = window.devicePixelRatio || 1
  const computedStyle = window.getComputedStyle(copyRef.value)
  const verticalPadding =
    Number.parseFloat(computedStyle.paddingTop || '0') +
    Number.parseFloat(computedStyle.paddingBottom || '0')

  // Measure the text content area and the sidebar toolbar separately.
  // The toolbar has its own internal padding — do NOT add verticalPadding to it.
  const stackHeight = Math.max(
    Math.ceil(stackRef.value.getBoundingClientRect().height),
    Math.ceil(stackRef.value.scrollHeight),
  )
  const toolbarHeight = toolbarRef.value?.scrollHeight ?? 0

  const contentPhysical = Math.ceil((stackHeight + verticalPadding + 2) * dpr)
  const toolbarPhysical = Math.round(toolbarHeight * dpr)

  const currentSize = await windowHandle.innerSize()
  const nextHeight = Math.min(
    Math.round(FRAME_MAX_HEIGHT_CSS * dpr),
    Math.max(Math.round(FRAME_MIN_HEIGHT_CSS * dpr), contentPhysical, toolbarPhysical),
  )

  if (!force && Math.abs(currentSize.height - nextHeight) < 2) {
    return
  }

  heightSyncInFlight = true

  try {
    await windowHandle.setSize(new PhysicalSize(currentSize.width, nextHeight))
  } finally {
    heightSyncInFlight = false
  }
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

function startWindowDrag(event: MouseEvent) {
  if (event.button !== 0 || clickThroughEnabled.value) {
    return
  }

  const target = event.target instanceof HTMLElement ? event.target : null
  if (target?.closest('button, .resize-handle')) {
    return
  }

  // Force grabbing cursor immediately so there is no flash between the CSS
  // :active state and macOS taking over the native window drag.
  document.documentElement.style.cursor = 'grabbing'
  document.addEventListener(
    'mouseup',
    () => { document.documentElement.style.cursor = '' },
    { once: true },
  )

  void windowHandle.startDragging()
}

function startResize(direction: 'West' | 'East', event: MouseEvent) {
  event.preventDefault()
  event.stopPropagation()
  isUserResizing = true

  if (resizeEndTimer !== null) {
    clearTimeout(resizeEndTimer)
    resizeEndTimer = null
  }

  // mouseup is the primary signal that the native resize drag has ended.
  // A long fallback timer in onResized handles the rare case where mouseup
  // is not delivered to the webview.
  document.addEventListener(
    'mouseup',
    () => {
      if (unmounted) return
      if (resizeEndTimer !== null) { clearTimeout(resizeEndTimer); resizeEndTimer = null }
      isUserResizing = false
      void syncWindowHeight()
    },
    { once: true },
  )

  void windowHandle.startResizeDragging(direction)
}

onMounted(async () => {
  const movedRegistration = registerUnlistener(windowHandle.onMoved(syncBounds))
  const resizedRegistration = registerUnlistener(
    windowHandle.onResized(async () => {
      // Always sync bounds so windowWidth stays current.
      await syncBounds()
      // If a user-initiated resize is in progress, extend the debounce and keep
      // isUserResizing = true so syncWindowHeight is suppressed mid-drag.
      // programmatic setSize (from syncWindowHeight itself) also fires onResized,
      // but isUserResizing will be false for those, so they pass through normally.
      // Fallback only: extend the safety timer while resize events keep firing.
      // The mouseup listener in startResize is the primary path; this 2 s timer
      // handles the edge case where macOS does not deliver mouseup to the webview.
      if (isUserResizing) {
        if (resizeEndTimer !== null) clearTimeout(resizeEndTimer)
        resizeEndTimer = setTimeout(() => {
          resizeEndTimer = null
          isUserResizing = false
          void syncWindowHeight()
        }, 2000)
      }
    }),
  )
  const [movedRegistered, resizedRegistered] = await Promise.all([
    movedRegistration,
    resizedRegistration,
  ])

  if (!movedRegistered || !resizedRegistered || unmounted) {
    return
  }

  if (stackRef.value) {
    resizeObserver = new ResizeObserver(() => {
      void syncWindowHeight()
    })
    resizeObserver.observe(stackRef.value)
  }

  await syncWindowHeight(true)
  await syncBounds()
})

watch(
  [
    currentCaption,
    previousCaption,
    placeholderText,
    captionStyle,
    currentDisplayText,
    currentDisplayTranslation,
    previousDisplayText,
    previousDisplayTranslation,
  ],
  async () => {
    await nextTick()
    await syncWindowHeight()
  },
  { deep: true, flush: 'post' },
)

onUnmounted(() => {
  unmounted = true
  if (resizeEndTimer !== null) {
    clearTimeout(resizeEndTimer)
    resizeEndTimer = null
  }
  resizeObserver?.disconnect()
  unlisteners.forEach((fn) => fn())
})
</script>

<template>
  <div class="caption-page">
    <div class="caption-shell" role="log" aria-live="polite">
      <div
        ref="copyRef"
        class="caption-copy"
        data-tauri-drag-region
        @mousedown.capture="startWindowDrag"
      >
        <div ref="stackRef" class="caption-stack">
          <div v-if="showPreviousCaption" class="caption-previous">
            <span class="caption-text">{{ previousDisplayText }}</span>
            <span
              v-if="previousDisplayTranslation"
              class="caption-translation"
            >
              {{ previousDisplayTranslation }}
            </span>
          </div>
          <div v-if="currentCaption" class="caption-current">
            <span class="caption-text">{{ currentDisplayText }}</span>
            <span
              v-if="currentDisplayTranslation"
              class="caption-translation"
            >
              {{ currentDisplayTranslation }}
            </span>
          </div>
          <div v-else-if="placeholderText" class="caption-empty">
            {{ placeholderText }}
          </div>
        </div>
      </div>

      <aside
        ref="toolbarRef"
        class="caption-toolbar"
        :class="{ 'toolbar-hidden': clickThroughEnabled }"
        aria-label="Caption window controls"
      >
        <button
          data-testid="overlay-hide"
          class="toolbar-btn"
          :title="t('caption.hideWindow')"
          :aria-label="t('caption.hideWindow')"
          @click="overlayStore.hide('user')"
        >
          ✕
        </button>
        <button
          data-testid="overlay-settings"
          class="toolbar-btn"
          :title="t('caption.openSettings')"
          :aria-label="t('caption.openSettings')"
          @click="focusControlWindow"
        >
          ⚙
        </button>
        <button
          data-testid="overlay-click-through"
          class="toolbar-btn"
          :class="{ active: clickThroughEnabled }"
          :title="clickThroughEnabled ? t('caption.cancelClickThrough') : t('caption.clickThrough')"
          :aria-label="clickThroughEnabled ? t('caption.cancelClickThrough') : t('caption.clickThrough')"
          @click="overlayStore.setClickThrough(!clickThroughEnabled)"
        >
          {{ clickThroughEnabled ? '◉' : '○' }}
        </button>
        <button
          data-testid="overlay-topmost"
          class="toolbar-btn"
          :class="{ active: overlayStore.state.always_on_top }"
          :title="overlayStore.state.always_on_top ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')"
          :aria-label="overlayStore.state.always_on_top ? t('caption.cancelAlwaysOnTop') : t('caption.alwaysOnTop')"
          @click="overlayStore.setAlwaysOnTop(!overlayStore.state.always_on_top)"
        >
          {{ overlayStore.state.always_on_top ? '▲' : '—' }}
        </button>
      </aside>
    </div>

    <div class="resize-handle resize-left" @mousedown="startResize('West', $event)"></div>
    <div class="resize-handle resize-right" @mousedown="startResize('East', $event)"></div>
  </div>
</template>

<style scoped>
.caption-page {
  position: relative;
  display: flex;
  align-items: stretch;
  justify-content: stretch;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: transparent;
  user-select: none;
}

.caption-shell {
  position: relative;
  display: flex;
  width: 100%;
  height: 100%;
  min-height: 100%;
  max-width: 100%;
  border-radius: var(--cap-radius, 12px);
  border: 1px solid var(--cap-border-color, rgba(255, 255, 255, 0.14));
  background: var(--cap-bg-color, rgba(10, 10, 10, 0.78));
  box-shadow: var(--cap-shadow, 0 18px 40px rgba(0, 0, 0, 0.24));
  backdrop-filter: var(--cap-blur, none);
  -webkit-backdrop-filter: var(--cap-blur, none);
  overflow: hidden;
  isolation: isolate;
}

.caption-copy {
  position: relative;
  flex: 1;
  min-width: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  justify-content: center;
  height: 100%;
  padding:
    var(--cap-pad-v, 8px)
    var(--cap-pad-h, 20px)
    var(--cap-pad-v, 8px)
    var(--cap-pad-h, 20px);
  cursor: grab;
}

.caption-copy:active {
  cursor: grabbing;
}

.caption-stack {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
  margin: 0 auto;
  overflow: hidden;
}

.caption-toolbar {
  flex: 0 0 v-bind(railGutterWidth);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-evenly;
  padding: 6px 0;
  border-left: 1px solid var(--cap-toolbar-line, rgba(255, 255, 255, 0.08));
  background: rgba(255, 255, 255, 0.02);
  position: relative;
  z-index: 2;
}

.caption-toolbar.toolbar-hidden {
  visibility: hidden;
  pointer-events: none;
}

.toolbar-btn {
  width: 24px;
  height: 24px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--cap-text-color, #ffffff);
  cursor: pointer;
  font-size: 13px;
  transition: background 0.16s ease, color 0.16s ease, opacity 0.16s ease;
}

.toolbar-btn:hover {
  background: rgba(255, 255, 255, 0.12);
}

.toolbar-btn.active {
  color: var(--cap-trans-color, #6A9BCC);
}

.caption-previous {
  opacity: var(--cap-prev-opacity, 0.35);
}

.caption-current,
.caption-previous,
.caption-empty {
  width: 100%;
  text-align: center;
  overflow: hidden;
}

.caption-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 32px;
  font-family: var(--cap-font-family, system-ui);
  font-size: calc(var(--cap-font-size, 1rem) * 0.76);
  font-weight: var(--cap-font-weight, 500);
  color: var(--cap-muted-color, rgba(255, 255, 255, 0.72));
  line-height: 1.4;
}

.caption-text {
  display: block;
  font-family: var(--cap-font-family, system-ui);
  font-size: var(--cap-font-size, 1rem);
  font-weight: var(--cap-font-weight, 500);
  color: var(--cap-text-color, #ffffff);
  line-height: 1.45;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}

.caption-translation {
  display: block;
  margin-top: 4px;
  font-family: var(--cap-font-family, system-ui);
  font-size: calc(var(--cap-font-size, 1rem) * 0.76);
  font-weight: var(--cap-font-weight, 500);
  color: var(--cap-trans-color, #6A9BCC);
  line-height: 1.4;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}

.caption-previous .caption-text,
.caption-previous .caption-translation {
  font-size: calc(var(--cap-font-size, 1rem) * 0.76);
}

.resize-handle {
  position: absolute;
  top: 0;
  bottom: 0;
  z-index: 20;
  width: 16px;
  cursor: ew-resize;
  pointer-events: auto;
}

.resize-left {
  left: 0;
}

.resize-right {
  right: 0;
}
</style>
