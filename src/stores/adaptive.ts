import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { computed, reactive, ref, watch } from 'vue'

import type { AdaptiveProfile, AdaptiveSentence, CaptionItem, LatencyMetrics, SentencePhase } from '../types'
import { ADAPTIVE_PROFILES } from '../types'
import { useConfigStore } from './config'

const CHARS_PER_SECOND = 4.5

function stablePrefixLength(prev: string, curr: string): number {
  let i = 0
  while (i < prev.length && i < curr.length && prev[i] === curr[i]) {
    i++
  }
  return i
}

function shouldRenderUpdate(prev: string, next: string, sentenceEnd: boolean, profile: AdaptiveProfile, lastRenderTime: number): boolean {
  if (sentenceEnd) return true
  if (next.length < prev.length) return true

  const added = next.length - prev.length
  if (added >= 3) return true

  if (profile.minRenderIntervalMs <= 0) return true

  return (Date.now() - lastRenderTime) >= profile.minRenderIntervalMs
}

function computeHoldTime(textLength: number, hasNextSentence: boolean, profile: AdaptiveProfile): number {
  const readingTimeMs = (textLength / CHARS_PER_SECOND) * 1000
  const baseHold = Math.max(1200, readingTimeMs)
  return baseHold * profile.baseHoldMultiplier * (hasNextSentence ? 0.5 : 1.0)
}

export const useAdaptiveStore = defineStore('adaptive', () => {
  const configStore = useConfigStore()

  const currentProfile = ref<AdaptiveProfile>(ADAPTIVE_PROFILES.good)
  const initialized = ref(false)
  const enabled = ref(true)

  interface InternalSentence {
    id: number
    text: string
    translation: string
    prevText: string
    confirmedLen: number
    phase: SentencePhase
    completedAt: number
    lastTextChangeAt: number
    lastTranslationChangeAt: number
    lastRenderAt: number
    holdTimer: number | null
    fadeTimer: number | null
    fadeStart: number
    fadeStartOpacity: number
  }

  const sentences = reactive<Map<number, InternalSentence>>(new Map())

  const unlisteners: UnlistenFn[] = []

  function getProfile(): AdaptiveProfile {
    return currentProfile.value
  }

  function setQuality(quality: 'excellent' | 'good' | 'degraded' | 'poor') {
    currentProfile.value = ADAPTIVE_PROFILES[quality]
  }

  function getOrCreateSentence(id: number): InternalSentence {
    const existing = sentences.get(id)
    if (existing) return existing

    const now = Date.now()
    const entry: InternalSentence = {
      id,
      text: '',
      translation: '',
      prevText: '',
      confirmedLen: 0,
      phase: 'streaming',
      completedAt: 0,
      lastTextChangeAt: now,
      lastTranslationChangeAt: now,
      lastRenderAt: 0,
      holdTimer: null,
      fadeTimer: null,
      fadeStart: 0,
      fadeStartOpacity: 1,
    }
    sentences.set(id, entry)
    return entry
  }

  function clearTimers(s: InternalSentence) {
    if (s.holdTimer !== null) {
      clearTimeout(s.holdTimer)
      s.holdTimer = null
    }
    if (s.fadeTimer !== null) {
      clearTimeout(s.fadeTimer)
      s.fadeTimer = null
    }
  }

  function startFade(s: InternalSentence) {
    clearTimers(s)
    const profile = getProfile()
    s.phase = 'fading'
    s.fadeStart = Date.now()
    s.fadeStartOpacity = 1
    // Fallback timer: if transitionend never fires (e.g. element removed from DOM),
    // ensure the sentence is eventually cleaned up.
    s.fadeTimer = window.setTimeout(() => {
      s.phase = 'expired'
      sentences.delete(s.id)
      s.fadeTimer = null
    }, profile.fadeMs + 200)
  }

  function updateFromEvent(item: CaptionItem) {
    const profile = getProfile()
    const s = getOrCreateSentence(item.sentence_id)

    // If this sentence was previously expired (e.g., stale→revived), recreate it
    if (s.phase === 'expired') {
      s.phase = 'streaming'
    }

    // Detect retroactive split: text suddenly became shorter and sentence_end=true
    // This happens when DashScope splits a long sentence into two. The first half
    // gets shortened text with sentence_end=true, and the second half arrives as
    // a new sentence_id.
    const isRetroactiveSplit = s.text.length > item.text.length && item.sentence_end && s.phase === 'streaming'

    // Compute stable prefix
    const prefixLen = stablePrefixLength(s.prevText, item.text)
    s.confirmedLen = Math.max(s.confirmedLen, prefixLen)

    // Determine if we should render this update
    const shouldRender = shouldRenderUpdate(s.text, item.text, item.sentence_end, profile, s.lastRenderAt)

    if (shouldRender) {
      s.prevText = s.text
      // On retroactive split, keep the display text as-is to avoid visual jarring
      if (!isRetroactiveSplit) {
        s.text = item.text
      }
      s.lastTextChangeAt = Date.now()
      s.lastRenderAt = Date.now()
    }
    else {
      if (!isRetroactiveSplit) {
        s.text = item.text
      }
      // Always advance the activity timestamp so stale detection works correctly
      // even when renders are being throttled
      s.lastTextChangeAt = Date.now()
    }

    if (item.translation !== s.translation) {
      s.translation = item.translation
      s.lastTranslationChangeAt = Date.now()
    }

    if (item.sentence_end && s.phase === 'streaming') {
      s.phase = 'complete'
      s.completedAt = Date.now()
      clearTimers(s)

      // Ensure all text is marked as confirmed
      s.confirmedLen = s.text.length

      // Start hold timer
      const holdMs = computeHoldTime(s.text.length, false, profile)
      s.holdTimer = window.setTimeout(() => {
        startFade(s)
      }, holdMs)
    }
    else if (s.phase === 'stale') {
      // Revive from stale
      s.phase = 'streaming'
      clearTimers(s)
    }

    // If hold timer is running and we got a meaningful update, extend it
    if (s.phase === 'complete' && item.sentence_end) {
      clearTimers(s)
      const holdMs = computeHoldTime(s.text.length, false, profile)
      s.holdTimer = window.setTimeout(() => {
        startFade(s)
      }, holdMs)
    }
  }

  function tick() {
    const profile = getProfile()
    const now = Date.now()

    for (const s of sentences.values()) {
      if (s.phase === 'streaming' && s.lastTextChangeAt > 0 && now - s.lastTextChangeAt > profile.staleThresholdMs) {
        s.phase = 'stale'
        clearTimers(s)
      }
    }
  }

  // Periodic tick for stale detection
  let tickInterval: number | null = null

  function startTick() {
    tickInterval = window.setInterval(() => {
      tick()
    }, 1000)
  }

  function stopTick() {
    if (tickInterval !== null) {
      clearInterval(tickInterval)
      tickInterval = null
    }
  }

  // Public computed sentences for the view layer
  const displaySentences = computed<AdaptiveSentence[]>(() => {
    const allSentences = [...sentences.values()]

    // Read visibleLineCount from config store, default to 2
    const style = configStore.config.caption_style
    const rawLineCount = style?.line_count ?? 2
    const clampedLines = Math.min(4, Math.max(1, Number.isFinite(rawLineCount) ? Math.round(rawLineCount) : 2))
    const maxSlots = style?.show_prev !== false ? clampedLines : 1

    // Allocate slots: keep newest, squeeze out oldest non-streaming
    const active = allSentences.filter(s => s.phase !== 'expired')

    if (active.length <= maxSlots) {
      return active.map(s => toDisplaySentence(s))
    }

    // Keep the newest sentence, and fill remaining slots with the most recent complete/fading
    const newest = active[active.length - 1]
    const history = active
      .slice(0, -1)
      .filter(s => s.phase === 'complete' || s.phase === 'fading')
      .slice(-(maxSlots - 1))

    const allocatedIds = new Set(history.map(s => s.id))
    allocatedIds.add(newest.id)

    return [...history, newest].map(s => toDisplaySentence(s))
  })

  // Separate watcher to force-extrude complete sentences when slots are exceeded
  watch(displaySentences, (visible) => {
    const allSentences = [...sentences.values()]
    const visibleIds = new Set(visible.map(s => s.id))

    for (const s of allSentences) {
      if (!visibleIds.has(s.id) && s.phase === 'complete') {
        startFade(s)
      }
    }
  }, { deep: false })

  function toDisplaySentence(s: InternalSentence): AdaptiveSentence {
    const profile = getProfile()

    let confirmedText: string
    let volatileText: string

    if (s.phase === 'complete' || s.phase === 'fading') {
      confirmedText = s.text
      volatileText = ''
    }
    else if (s.phase === 'stale') {
      confirmedText = s.text
      volatileText = ''
    }
    else {
      confirmedText = s.text.slice(0, s.confirmedLen)
      volatileText = s.text.slice(s.confirmedLen)
    }

    return {
      id: s.id,
      text: s.text,
      translation: s.translation,
      confirmedText,
      volatileText,
      phase: s.phase,
      scrollOffset: 0,
      scrollDuration: profile.minScrollDurationMs,
    }
  }

  function updateLatencyMetrics(metrics: LatencyMetrics) {
    setQuality(metrics.quality)
  }

  function confirmFade(id: number) {
    const s = sentences.get(id)
    if (!s || s.phase !== 'fading') return
    clearTimers(s)
    s.phase = 'expired'
    sentences.delete(id)
  }

  function reset() {
    for (const s of sentences.values()) {
      clearTimers(s)
    }
    sentences.clear()
  }

  async function init() {
    if (initialized.value) return
    initialized.value = true

    const unlisten = await listen<CaptionItem>('caption:update', (event) => {
      updateFromEvent(event.payload)
    })
    unlisteners.push(unlisten)

    const unlistenLatency = await listen<LatencyMetrics>('latency:metrics', (event) => {
      updateLatencyMetrics(event.payload)
    })
    unlisteners.push(unlistenLatency)

    const unlistenClear = await listen('caption:clear', () => {
      reset()
    })
    unlisteners.push(unlistenClear)

    // Also listen to the raw log events from caption store so we stay in sync
    const unlistenSessionReset = await listen('caption:session-reset', () => {
      reset()
    })
    unlisteners.push(unlistenSessionReset)

    startTick()
  }

  function cleanup() {
    stopTick()
    for (const s of sentences.values()) {
      clearTimers(s)
    }
    sentences.clear()
    unlisteners.forEach(fn => fn())
    unlisteners.length = 0
    initialized.value = false
  }

  return {
    currentProfile,
    enabled,
    displaySentences,
    updateFromEvent,
    updateLatencyMetrics,
    confirmFade,
    reset,
    init,
    cleanup,
  }
})
