import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

import type {
  OverlayBounds,
  OverlayEvent,
  OverlayReason,
  OverlayState,
} from '../types'

const DEFAULT_STATE: OverlayState = {
  visible: false,
  manual_hidden_this_run: false,
  click_through: false,
  always_on_top: true,
  visible_on_all_workspaces_requested: true,
  fullscreen_assist_active: false,
  engine_running: false,
  caption_bounds: null,
  caption_rail_bounds: null,
  last_action: null,
  last_error: null,
}

export const useOverlayStore = defineStore('overlay', () => {
  const state = ref<OverlayState>({ ...DEFAULT_STATE })
  const events = ref<OverlayEvent[]>([])
  const initialized = ref(false)
  const unlisteners: UnlistenFn[] = []
  let initPromise: Promise<void> | null = null
  let pendingUnlisteners: UnlistenFn[] = []
  let lifecycleVersion = 0

  const visible = computed(() => state.value.visible)

  function applyState(nextState: OverlayState) {
    state.value = nextState
  }

  function addEvent(event: OverlayEvent) {
    events.value = [event, ...events.value].slice(0, 20)
  }

  async function refresh() {
    const snapshot = await invoke<OverlayState>('overlay_get_state')
    applyState(snapshot)
    return state.value
  }

  async function show(reason: OverlayReason) {
    const snapshot = await invoke<OverlayState>('overlay_show', { reason })
    if (snapshot) {
      applyState(snapshot)
    }
  }

  async function hide(reason: OverlayReason) {
    const snapshot = await invoke<OverlayState>('overlay_hide', { reason })
    if (snapshot) {
      applyState(snapshot)
    }
  }

  async function setClickThrough(enabled: boolean) {
    const snapshot = await invoke<OverlayState>('overlay_set_click_through', {
      enabled,
    })
    if (snapshot) {
      applyState(snapshot)
    }
  }

  async function setAlwaysOnTop(enabled: boolean) {
    const snapshot = await invoke<OverlayState>('overlay_set_always_on_top', {
      enabled,
    })
    if (snapshot) {
      applyState(snapshot)
    }
  }

  async function syncRailBounds(bounds: OverlayBounds) {
    const snapshot = await invoke<OverlayState>('overlay_sync_rail_bounds', {
      bounds,
    })
    if (snapshot) {
      applyState(snapshot)
    }
  }

  async function init() {
    if (initialized.value) {
      return
    }

    if (initPromise) {
      return initPromise
    }

    initPromise = (async () => {
      const initVersion = lifecycleVersion
      const currentPendingUnlisteners: UnlistenFn[] = []
      pendingUnlisteners = currentPendingUnlisteners

      try {
        const unlistenState = await listen<OverlayState>('overlay:state', (event) => {
          applyState(event.payload)
        })
        currentPendingUnlisteners.push(unlistenState)

        const unlistenEvent = await listen<OverlayEvent>('overlay:event', (event) => {
          addEvent(event.payload)
        })
        currentPendingUnlisteners.push(unlistenEvent)

        await refresh()

        if (initVersion !== lifecycleVersion) {
          return
        }

        unlisteners.push(...currentPendingUnlisteners)
        pendingUnlisteners = []
        initialized.value = true
      } catch (error) {
        currentPendingUnlisteners.forEach((fn) => fn())
        if (pendingUnlisteners === currentPendingUnlisteners) {
          pendingUnlisteners = []
        }
        throw error
      } finally {
        initPromise = null
      }
    })()

    return initPromise
  }

  function cleanup() {
    lifecycleVersion += 1
    pendingUnlisteners.forEach((fn) => fn())
    pendingUnlisteners = []
    unlisteners.forEach((fn) => fn())
    unlisteners.length = 0
    initialized.value = false
  }

  return {
    state,
    events,
    visible,
    refresh,
    show,
    hide,
    setClickThrough,
    setAlwaysOnTop,
    syncRailBounds,
    init,
    cleanup,
  }
})
