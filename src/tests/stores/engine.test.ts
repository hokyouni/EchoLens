// @vitest-environment node

import { createPinia, setActivePinia } from 'pinia'
import { describe, beforeEach, expect, test } from 'vitest'

import { useEngineStore } from '../../stores/engine'

describe('useEngineStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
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
})
