// @vitest-environment node

import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { describe, beforeEach, expect, test, vi } from 'vitest'

import { useEngineStore } from '../../stores/engine'

describe('useEngineStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.mocked(invoke).mockReset()
    vi.mocked(listen).mockReset().mockResolvedValue(() => {})
  })

  test('initial status is stopped', () => {
    const store = useEngineStore()

    expect(store.status).toBe('stopped')
    expect(store.errorMessage).toBe('')
  })

  test('setStatus updates status', () => {
    const store = useEngineStore()

    store.setStatus('running')

    expect(store.status).toBe('running')
  })

  test('init hydrates the current backend status', async () => {
    vi.mocked(invoke).mockResolvedValueOnce('running')
    const store = useEngineStore()

    await store.init()

    expect(store.status).toBe('running')
    expect(listen).toHaveBeenCalledTimes(2)
  })
})
