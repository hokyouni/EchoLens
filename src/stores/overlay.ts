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
  engine_starting: false,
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

  function patchState(nextPatch: Partial<OverlayState>) {
    state.value = {
      ...state.value,
      ...nextPatch,
    }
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
    const previous = { ...state.value }
    // Optimistic update with rollback on failure
    patchState({
      visible: true,
      manual_hidden_this_run: false,
      last_action: `overlay_show:${reason}`,
      last_error: null,
    })

    try {
      const snapshot = await invoke<OverlayState>('overlay_show', { reason })
      if (snapshot) {
        applyState(snapshot)
      }
    } catch (error) {
      // Rollback to previous state on error
      applyState(previous)
      throw error
    }
  }

  async function hide(reason: OverlayReason) {
    const previous = { ...state.value }
    // Optimistic update with rollback on failure
    patchState({
      visible: false,
      manual_hidden_this_run:
        reason === 'user' ? previous.engine_running || previous.engine_starting : false,
      last_action: `overlay_hide:${reason}`,
      last_error: null,
    })

    try {
      const snapshot = await invoke<OverlayState>('overlay_hide', { reason })
      if (snapshot) {
        applyState(snapshot)
      }
    } catch (error) {
      // Rollback to previous state on error
      applyState(previous)
      throw error
    }
  }

  async function setClickThrough(enabled: boolean) {
    const previous = { ...state.value }
    // Optimistic update with rollback on failure
    patchState({
      click_through: enabled,
      last_action: `overlay_click_through:${enabled}`,
      last_error: null,
    })

    try {
      const snapshot = await invoke<OverlayState>('overlay_set_click_through', {
        enabled,
      })
      if (snapshot) {
        applyState(snapshot)
      }
    } catch (error) {
      // Rollback to previous state on error
      applyState(previous)
      throw error
    }
  }

  async function setAlwaysOnTop(enabled: boolean) {
    const previous = { ...state.value }
    // Optimistic update with rollback on failure
    patchState({
      always_on_top: enabled,
      visible_on_all_workspaces_requested: enabled,
      fullscreen_assist_active: enabled,
      last_action: `overlay_always_on_top:${enabled}`,
      last_error: null,
    })

    try {
      const snapshot = await invoke<OverlayState>('overlay_set_always_on_top', {
        enabled,
      })
      if (snapshot) {
        applyState(snapshot)
      }
    } catch (error) {
      // Rollback to previous state on error
      applyState(previous)
      throw error
    }
  }

  async function syncBounds(bounds: OverlayBounds) {
    const snapshot = await invoke<OverlayState>('overlay_sync_bounds', {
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
        // Check version after each async operation
        const unlistenState = await listen<OverlayState>('overlay:state', (event) => {
          applyState(event.payload)
        })
        if (initVersion !== lifecycleVersion) {
          unlistenState()
          return
        }
        currentPendingUnlisteners.push(unlistenState)

        const unlistenEvent = await listen<OverlayEvent>('overlay:event', (event) => {
          addEvent(event.payload)
        })
        if (initVersion !== lifecycleVersion) {
          unlistenEvent()
          return
        }
        currentPendingUnlisteners.push(unlistenEvent)

        await refresh()
        // Final version check before marking as initialized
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
    syncBounds,
    init,
    cleanup,
  }
})
