<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { PhysicalPosition, PhysicalSize } from '@tauri-apps/api/dpi'
import { getCurrentWindow } from '@tauri-apps/api/window'

import { useI18n } from '../i18n'
import { focusControlWindow } from '../shared/captionWindow'
import { useAdaptiveStore } from '../stores/adaptive'
import { useConfigStore } from '../stores/config'
import { useEngineStore } from '../stores/engine'
import { useOverlayStore } from '../stores/overlay'
import type { AdaptiveSentence, CaptionPosition } from '../types'

const FRAME_MIN_HEIGHT_CSS = 124
const FRAME_MAX_HEIGHT_CSS = 480
const RAIL_GUTTER_WIDTH = 44
const railGutterWidth = `${RAIL_GUTTER_WIDTH}px`
const RESIZE_HANDLE_WIDTH = 16
const resizeHandleWidth = `${RESIZE_HANDLE_WIDTH}px`

const { t } = useI18n()
const adaptiveStore = useAdaptiveStore()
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
let resizeEndTimer: number | null = null
let positionSaveTimer: number | null = null
let restorePositionTimer: number | null = null
let restoringSavedPosition = false

const captionStyle = computed(() => configStore.config.caption_style)
const clickThroughEnabled = computed(() => overlayStore.state.click_through)
// Horizontal tail-follow only when explicitly nowrap or single-row
const useTailFollow = computed(() =>
  captionStyle.value.line_break === false || (captionStyle.value.active_source_rows ?? 2) <= 1,
)
const volatileOpacity = computed(() => adaptiveStore.currentProfile.volatileOpacity)

// Scroll tracking for long sentences (horizontal nowrap mode)
const scrollOffsets = ref<Record<number, { offset: number; duration: number }>>({})
const innerRefs = new Map<number, HTMLElement>()
// Locked scroll offsets for completed sentences — once a sentence is COMPLETE,
// its scroll position freezes and is not recalculated on resize.
const lockedScrolls = ref<Set<number>>(new Set())

// Bounded multiline viewport (vertical tail-follow mode)
const lineContainerRefs = new Map<number, HTMLElement>()

function computeTargetOffset(overflow: number, containerWidth: number, contextRatio: number): number {
  // Show the tail of the text, but keep contextRatio worth of preceding text visible
  const contextPx = containerWidth * contextRatio
  return Math.max(0, overflow - contextPx)
}

function shouldUseNoWrap() {
  return useTailFollow.value
}

function computeScrollForSentence(entry: AdaptiveSentence, next: Record<number, { offset: number; duration: number }>) {
  if (!shouldUseNoWrap()) {
    next[entry.id] = { offset: 0, duration: 0 }
    return
  }

  // If this sentence is COMPLETE or FADING, lock the scroll position
  if (entry.phase === 'complete' || entry.phase === 'fading') {
    const locked = scrollOffsets.value[entry.id]
    if (locked && locked.offset > 0) {
      next[entry.id] = locked
      lockedScrolls.value.add(entry.id)
    }
    return
  }

  const inner = innerRefs.get(entry.id)
  if (!inner) return

  const container = inner.parentElement
  if (!container) return

  const overflow = inner.scrollWidth - container.clientWidth
  if (overflow <= 0) {
    next[entry.id] = { offset: 0, duration: 0 }
    return
  }

  const profile = adaptiveStore.currentProfile
  const targetOffset = computeTargetOffset(overflow, container.clientWidth, profile.contextRatio)

  // Instant jump — real-time captions must show the latest text immediately
  next[entry.id] = { offset: targetOffset, duration: 0 }
}

function computeScrollForTranslation(entry: AdaptiveSentence, next: Record<number, { offset: number; duration: number }>) {
  const transKey = entry.id + 100000

  if (!shouldUseNoWrap()) {
    next[transKey] = { offset: 0, duration: 0 }
    return
  }

  if (entry.phase === 'complete' || entry.phase === 'fading') {
    const locked = scrollOffsets.value[transKey]
    if (locked && locked.offset > 0) {
      next[transKey] = locked
    }
    return
  }

  const inner = innerRefs.get(transKey)
  if (!inner) return

  const container = inner.parentElement
  if (!container) return

  const overflow = inner.scrollWidth - container.clientWidth
  if (overflow <= 0) {
    next[transKey] = { offset: 0, duration: 0 }
    return
  }

  const profile = adaptiveStore.currentProfile
  const targetOffset = computeTargetOffset(overflow, container.clientWidth, profile.contextRatio)

  next[transKey] = { offset: targetOffset, duration: 0 }
}

function syncAllScrolls() {
  const next: Record<number, { offset: number; duration: number }> = {}
  for (const entry of displayEntries.value) {
    computeScrollForSentence(entry, next)
    computeScrollForTranslation(entry, next)
  }
  scrollOffsets.value = next
}

function getLineViewportStyle(id: number) {
  if (shouldUseNoWrap()) return {}

  const style = captionStyle.value
  const isTranslation = id >= 100000
  const rows = isTranslation
    ? Math.max(1, style.active_translation_rows ?? 1)
    : Math.max(1, style.active_source_rows ?? 2)
  const fontSize = isTranslation ? style.font_size * 0.76 : style.font_size
  const lineHeight = isTranslation ? 1.4 : 1.45

  return { maxHeight: `${fontSize * lineHeight * rows}rem`, overflow: 'hidden' }
}

function syncVerticalScrolls() {
  if (shouldUseNoWrap()) return

  for (const entry of displayEntries.value) {
    const sourceEl = lineContainerRefs.get(entry.id)
    if (sourceEl) {
      sourceEl.scrollTop = sourceEl.scrollHeight - sourceEl.clientHeight
    }

    if (shouldShowTranslation(entry.translation)) {
      const transEl = lineContainerRefs.get(entry.id + 100000)
      if (transEl) {
        transEl.scrollTop = transEl.scrollHeight - transEl.clientHeight
      }
    }
  }
}

function getScrollState(id: number) {
  return scrollOffsets.value[id] ?? { offset: 0, duration: 150 }
}

function getInnerStyle(id: number) {
  const scroll = getScrollState(id)
  if (scroll.offset === 0) return {}
  return {
    transform: `translateX(-${scroll.offset}px)`,
    willChange: 'transform',
  }
}

const displayEntries = computed(() =>
  adaptiveStore.displaySentences.filter((entry) => Boolean(entry.text || entry.translation)),
)
const placeholderText = computed(() => {
  if (displayEntries.value.length > 0) {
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

function entryKey(entry: AdaptiveSentence) {
  return entry.id
}

function onFadeTransitionEnd(entry: AdaptiveSentence, event: TransitionEvent) {
  // Only react to opacity transitions on the article element itself
  if (event.propertyName !== 'opacity') return
  adaptiveStore.confirmFade(entry.id)
}

async function syncBounds() {
  const position = await windowHandle.outerPosition()
  const size = await windowHandle.outerSize()

  await overlayStore.syncBounds({
    x: position.x,
    y: position.y,
    width: size.width,
    height: size.height,
  })
}

function hasRestorableFloatingPosition(position: CaptionPosition) {
  return position.type === 'floating' && (position.x !== 0 || position.y !== 0)
}

function clearPositionSaveTimer() {
  if (positionSaveTimer !== null) {
    clearTimeout(positionSaveTimer)
    positionSaveTimer = null
  }
}

async function applySavedPosition(position: CaptionPosition) {
  if (!hasRestorableFloatingPosition(position) || unmounted) {
    return
  }

  const currentPosition = await windowHandle.outerPosition()
  if (currentPosition.x === position.x && currentPosition.y === position.y) {
    return
  }

  restoringSavedPosition = true

  try {
    await windowHandle.setPosition(new PhysicalPosition(position.x, position.y))
    await syncBounds()
  } finally {
    // Clear any existing restore timer before setting new one
    if (restorePositionTimer !== null) {
      clearTimeout(restorePositionTimer)
    }
    restorePositionTimer = window.setTimeout(() => {
      restoringSavedPosition = false
      restorePositionTimer = null
    }, 120)
  }
}

function schedulePositionSave() {
  if (restoringSavedPosition || unmounted) {
    return
  }

  clearPositionSaveTimer()
  positionSaveTimer = window.setTimeout(async () => {
    const currentPosition = await windowHandle.outerPosition()
    const savedPosition = captionStyle.value.position
    if (
      savedPosition.type === 'floating'
      && savedPosition.x === currentPosition.x
      && savedPosition.y === currentPosition.y
    ) {
      return
    }

    configStore.config.caption_style.position = {
      type: 'floating',
      x: currentPosition.x,
      y: currentPosition.y,
    }
    await configStore.save()
  }, 240)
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

async function finalizeUserResize() {
  if (unmounted) {
    return
  }

  if (resizeEndTimer !== null) {
    clearTimeout(resizeEndTimer)
    resizeEndTimer = null
  }

  isUserResizing = false
  await syncBounds()
  await syncWindowHeight()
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
      void finalizeUserResize()
    },
    { once: true },
  )

  void windowHandle.startResizeDragging(direction)
}

onMounted(async () => {
  const movedRegistration = registerUnlistener(windowHandle.onMoved(async () => {
    await syncBounds()
    schedulePositionSave()
  }))
  const resizedRegistration = registerUnlistener(
    windowHandle.onResized(async () => {
      // While a native user resize drag is in progress, defer backend bounds sync
      // until the drag finishes so Rust only performs any corrective clamp once.
      if (isUserResizing) {
        if (resizeEndTimer !== null) clearTimeout(resizeEndTimer)
        resizeEndTimer = window.setTimeout(() => {
          void finalizeUserResize()
        }, 2000)
        return
      }

      await syncBounds()
    }),
  )
  const positionRegistration = registerUnlistener(
    listen<CaptionPosition>('overlay:position-sync', (event) => {
      void applySavedPosition(event.payload)
    }),
  )
  const [movedRegistered, resizedRegistered, positionRegistered] = await Promise.all([
    movedRegistration,
    resizedRegistration,
    positionRegistration,
  ])

  if (!movedRegistered || !resizedRegistered || !positionRegistered || unmounted) {
    return
  }

  if (stackRef.value) {
    resizeObserver = new ResizeObserver(() => {
      void syncWindowHeight()
    })
    resizeObserver.observe(stackRef.value)
  }

  await syncWindowHeight(true)
  if (configStore.loaded) {
    await applySavedPosition(captionStyle.value.position)
  }
  await syncBounds()
})

watch(
  [
    displayEntries,
    placeholderText,
    captionStyle,
  ],
  async () => {
    await nextTick()
    syncAllScrolls()
    syncVerticalScrolls()
    await syncWindowHeight()
  },
  { flush: 'post' },
)

watch(
  () => [
    configStore.loaded,
    captionStyle.value.position.type,
    captionStyle.value.position.x,
    captionStyle.value.position.y,
  ],
  async ([loaded]) => {
    if (!loaded) {
      return
    }

    await applySavedPosition(captionStyle.value.position)
  },
)

onUnmounted(() => {
  unmounted = true
  clearPositionSaveTimer()
  if (resizeEndTimer !== null) {
    clearTimeout(resizeEndTimer)
    resizeEndTimer = null
  }
  if (restorePositionTimer !== null) {
    clearTimeout(restorePositionTimer)
    restorePositionTimer = null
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
          <template v-if="displayEntries.length > 0">
            <article
              v-for="(entry, index) in displayEntries"
              :key="entryKey(entry)"
              class="caption-entry"
              :class="{
                'caption-entry-history': index < displayEntries.length - 1,
                'sentence-stale': entry.phase === 'stale',
                'sentence-fading': entry.phase === 'fading',
              }"
              :style="entry.phase === 'fading' ? { transition: `opacity ${adaptiveStore.currentProfile.fadeMs}ms ease-out`, opacity: 0 } : {}"
              @transitionend="(e: TransitionEvent) => onFadeTransitionEnd(entry, e)"
            >
              <span
                class="caption-line caption-line-text"
                :class="{ 'caption-line-nowrap': shouldUseNoWrap() }"
                :ref="el => { if (el) lineContainerRefs.set(entry.id, el as HTMLElement) }"
                :style="getLineViewportStyle(entry.id)"
              >
                <span
                  class="caption-line-inner"
                  :ref="el => { if (el) innerRefs.set(entry.id, el as HTMLElement) }"
                  :style="getInnerStyle(entry.id)"
                >
                  <span v-if="entry.confirmedText" class="text-confirmed">{{ entry.confirmedText }}</span>
                  <span v-if="entry.volatileText" class="text-volatile" :style="{ opacity: volatileOpacity }">{{ entry.volatileText }}</span>
                </span>
              </span>
              <span
                v-if="shouldShowTranslation(entry.translation)"
                class="caption-line caption-line-translation"
                :class="{ 'caption-line-nowrap': shouldUseNoWrap() }"
                :ref="el => { if (el) lineContainerRefs.set(entry.id + 100000, el as HTMLElement) }"
                :style="getLineViewportStyle(entry.id + 100000)"
              >
                <span
                  class="caption-line-inner"
                  :ref="el => { if (el) innerRefs.set(entry.id + 100000, el as HTMLElement) }"
                  :style="getInnerStyle(entry.id + 100000)"
                >
                  <span class="text-confirmed">{{ entry.translation }}</span>
                </span>
              </span>
            </article>
          </template>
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
  -webkit-user-select: none;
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
  gap: 8px;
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

.caption-entry,
.caption-empty {
  width: 100%;
  overflow: hidden;
  flex-shrink: 0;
}

.caption-entry {
  text-align: center;
}

.caption-entry-history {
  opacity: var(--cap-prev-opacity, 0.35);
}

.sentence-stale {
  opacity: 0.35;
}

.sentence-stale .caption-line-inner::after {
  content: ' \u22EF';
  animation: stale-pulse 2s ease-in-out infinite;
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

.caption-line {
  display: block;
  width: 100%;
  font-family: var(--cap-font-family, system-ui);
  font-size: var(--cap-font-size, 1rem);
  font-weight: var(--cap-font-weight, 500);
  color: var(--cap-text-color, #ffffff);
  line-height: 1.45;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}

.caption-line-translation {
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

.caption-line-nowrap {
  overflow: hidden;
  white-space: nowrap;
}

.caption-line-nowrap > .caption-line-inner {
  display: inline-block;
}

.caption-line-inner {
  display: inline;
}

.text-confirmed {
  opacity: 1;
  transition: opacity 120ms ease-out;
}

.text-volatile {
  opacity: 0.75;
  transition: opacity 80ms ease-out;
}

@keyframes stale-pulse {
  0%, 100% { opacity: 0.4; }
  50% { opacity: 0.15; }
}

.caption-entry-history .caption-line-text,
.caption-entry-history .caption-line-translation {
  font-size: calc(var(--cap-font-size, 1rem) * 0.76);
}

.resize-handle {
  position: absolute;
  top: 0;
  bottom: 0;
  z-index: 20;
  width: v-bind(resizeHandleWidth);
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
