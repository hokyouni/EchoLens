// @vitest-environment node

import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { describe, beforeEach, expect, test, vi } from 'vitest'

import { useCaptionStore } from '../../stores/caption'
import type { CaptionItem } from '../../types'

function makeCaption(overrides: Partial<CaptionItem> = {}): CaptionItem {
  return {
    sentence_id: 1,
    text: 'hello',
    translation: '',
    begin_time: 0,
    end_time: 0,
    sentence_end: false,
    ...overrides,
  }
}

describe('useCaptionStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.mocked(invoke).mockReset().mockResolvedValue(null)
    vi.mocked(listen).mockReset().mockResolvedValue(() => {})
  })

  test('initial state is empty', () => {
    const store = useCaptionStore()

    expect(store.log).toHaveLength(0)
    expect(store.current).toBeNull()
    expect(store.previous).toBeNull()
  })

  test('updateFromEvent replaces an existing sentence in place', () => {
    const store = useCaptionStore()

    store.updateFromEvent(makeCaption())
    store.updateFromEvent(makeCaption({ text: 'hello world', sentence_end: true }))

    expect(store.log).toHaveLength(1)
    expect(store.log[0].text).toBe('hello world')
    expect(store.current?.text).toBe('hello world')
  })

  test('updateFromEvent appends a new sentence and tracks the previous completed one', () => {
    const store = useCaptionStore()

    store.updateFromEvent(makeCaption({ sentence_end: true }))
    store.updateFromEvent(makeCaption({ sentence_id: 2, text: 'second', sentence_end: true }))

    expect(store.log).toHaveLength(2)
    expect(store.previous?.sentence_id).toBe(1)
    expect(store.current?.sentence_id).toBe(2)
  })

  test('clear resets the live caption state and log', async () => {
    const store = useCaptionStore()

    store.updateFromEvent(makeCaption({ sentence_end: true }))
    store.updateFromEvent(makeCaption({ sentence_id: 2, text: 'second', sentence_end: true }))

    await store.clear()

    expect(store.log).toHaveLength(0)
    expect(store.current).toBeNull()
    expect(store.previous).toBeNull()
  })

  test('init hydrates the latest snapshot from the backend log', async () => {
    vi.mocked(invoke).mockResolvedValueOnce([
      makeCaption({ sentence_end: true }),
      makeCaption({ sentence_id: 2, text: 'second', sentence_end: false }),
    ])
    const store = useCaptionStore()

    await store.init()

    expect(store.log).toHaveLength(2)
    expect(store.current?.sentence_id).toBe(2)
    expect(store.previous?.sentence_id).toBe(1)
    expect(listen).toHaveBeenCalledTimes(2)
  })
})
