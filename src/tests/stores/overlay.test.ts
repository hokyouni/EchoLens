// @vitest-environment node

import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { beforeEach, describe, expect, test, vi } from 'vitest'

import { useOverlayStore } from '../../stores/overlay'
import type { OverlayEvent, OverlayState } from '../../types'

function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((nextResolve) => {
    resolve = nextResolve
  })

  return { promise, resolve }
}

function makeState(overrides: Partial<OverlayState> = {}): OverlayState {
  return {
    visible: true,
    manual_hidden_this_run: false,
    click_through: false,
    always_on_top: true,
    visible_on_all_workspaces_requested: true,
    fullscreen_assist_active: false,
    engine_starting: false,
    engine_running: false,
    caption_bounds: null,
    caption_rail_bounds: null,
    last_action: 'overlay_show:user',
    last_error: null,
    ...overrides,
  }
}

function makeEvent(overrides: Partial<OverlayEvent> = {}): OverlayEvent {
  return {
    action: 'overlay_show:user',
    ts: 1,
    error: null,
    ...overrides,
  }
}

describe('useOverlayStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.mocked(invoke).mockReset().mockResolvedValue(null)
    vi.mocked(listen).mockReset().mockResolvedValue(() => {})
  })

  test('init hydrates overlay state and registers two listeners', async () => {
    vi.mocked(invoke).mockResolvedValueOnce(makeState())
    const store = useOverlayStore()

    await store.init()

    expect(store.state).toEqual(makeState())
    expect(store.visible).toBe(true)
    expect(store.events).toEqual([])
    expect(listen).toHaveBeenCalledTimes(2)
    expect(listen).toHaveBeenNthCalledWith(1, 'overlay:state', expect.any(Function))
    expect(listen).toHaveBeenNthCalledWith(2, 'overlay:event', expect.any(Function))
  })

  test('hide forwards the user reason to the backend command', async () => {
    const store = useOverlayStore()

    await store.hide('user')

    expect(invoke).toHaveBeenCalledWith('overlay_hide', { reason: 'user' })
  })

  test('refresh hydrates the task contract snapshot shape', async () => {
    vi.mocked(invoke).mockResolvedValueOnce(makeState({ manual_hidden_this_run: true }))
    const store = useOverlayStore()

    await store.refresh()

    expect(store.state.manual_hidden_this_run).toBe(true)
  })

  test('overlay listeners update the store state and buffer recent events', async () => {
    const listenerHandlers: Array<(event: { payload: unknown }) => void> = []
    vi.mocked(listen).mockImplementation(async (_event, handler) => {
      listenerHandlers.push(handler as (event: { payload: unknown }) => void)
      return () => {}
    })
    vi.mocked(invoke).mockResolvedValueOnce(makeState({ visible: false }))
    const store = useOverlayStore()

    await store.init()
    listenerHandlers[0]({ payload: makeState({ visible: true }) })
    listenerHandlers[1]({ payload: makeEvent({ action: 'overlay_hide:user', ts: 2 }) })

    expect(store.visible).toBe(true)
    expect(store.events).toEqual([makeEvent({ action: 'overlay_hide:user', ts: 2 })])
  })

  test('syncBounds forwards the bounds payload to the backend command', async () => {
    const store = useOverlayStore()
    const bounds = { x: 10, y: 20, width: 30, height: 40 }

    await store.syncBounds(bounds)

    expect(invoke).toHaveBeenCalledWith('overlay_sync_bounds', { bounds })
  })

  test('show, hide, click-through, and topmost apply returned snapshots', async () => {
    vi.mocked(invoke)
      .mockResolvedValueOnce(makeState({ visible: true, last_action: 'overlay_show:user' }))
      .mockResolvedValueOnce(makeState({ visible: false, last_action: 'overlay_hide:user' }))
      .mockResolvedValueOnce(makeState({ click_through: true, last_action: 'overlay_click_through:true' }))
      .mockResolvedValueOnce(makeState({ always_on_top: false, last_action: 'overlay_always_on_top:false' }))
    const store = useOverlayStore()

    await store.show('user')
    expect(store.state.visible).toBe(true)

    await store.hide('user')
    expect(store.state.visible).toBe(false)

    await store.setClickThrough(true)
    expect(store.state.click_through).toBe(true)

    await store.setAlwaysOnTop(false)
    expect(store.state.always_on_top).toBe(false)
  })

  test('show and hide update visibility optimistically before the backend responds', async () => {
    const showDeferred = deferred<OverlayState>()
    const hideDeferred = deferred<OverlayState>()
    vi.mocked(invoke)
      .mockReturnValueOnce(showDeferred.promise)
      .mockReturnValueOnce(hideDeferred.promise)
    const store = useOverlayStore()

    const showPromise = store.show('user')
    expect(store.state.visible).toBe(true)

    showDeferred.resolve(makeState({ visible: true }))
    await showPromise

    const hidePromise = store.hide('user')
    expect(store.state.visible).toBe(false)

    hideDeferred.resolve(makeState({ visible: false }))
    await hidePromise
  })

  test('user hide marks the run as manually hidden while the engine is starting', async () => {
    const store = useOverlayStore()
    store.state.engine_starting = true

    await store.hide('user')

    expect(store.state.manual_hidden_this_run).toBe(true)
  })

  test('init cleans up registered listeners when refresh fails', async () => {
    const unlistenState = vi.fn()
    const unlistenEvent = vi.fn()
    vi.mocked(listen)
      .mockResolvedValueOnce(unlistenState)
      .mockResolvedValueOnce(unlistenEvent)
    vi.mocked(invoke).mockRejectedValueOnce(new Error('refresh failed'))
    const store = useOverlayStore()

    await expect(store.init()).rejects.toThrow('refresh failed')

    expect(unlistenState).toHaveBeenCalledTimes(1)
    expect(unlistenEvent).toHaveBeenCalledTimes(1)

    vi.mocked(listen).mockReset().mockResolvedValue(() => {})
    vi.mocked(invoke).mockReset().mockResolvedValue(makeState())

    await expect(store.init()).resolves.toBeUndefined()
    expect(listen).toHaveBeenCalledTimes(2)
  })

  test('cleanup prevents an in-flight init from re-initializing the store later', async () => {
    const refreshDeferred = deferred<OverlayState>()
    const unlistenState = vi.fn()
    const unlistenEvent = vi.fn()
    vi.mocked(listen)
      .mockResolvedValueOnce(unlistenState)
      .mockResolvedValueOnce(unlistenEvent)
    vi.mocked(invoke).mockReturnValueOnce(refreshDeferred.promise)
    const store = useOverlayStore()

    const initPromise = store.init()
    await Promise.resolve()
    await Promise.resolve()
    store.cleanup()
    refreshDeferred.resolve(makeState({ visible: true }))
    await initPromise

    expect(unlistenState).toHaveBeenCalledTimes(1)
    expect(unlistenEvent).toHaveBeenCalledTimes(1)

    vi.mocked(listen).mockReset().mockResolvedValue(() => {})
    vi.mocked(invoke).mockReset().mockResolvedValue(makeState({ visible: false }))

    await store.init()

    expect(listen).toHaveBeenCalledTimes(2)
    expect(store.visible).toBe(false)
  })
})
