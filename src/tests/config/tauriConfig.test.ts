// @vitest-environment node

import { expect, test } from 'vitest'
import tauriConfig from '../../../src-tauri/tauri.conf.json'

test('caption and caption rail windows load their dedicated routes', () => {
  const config = tauriConfig as {
    app: {
      windows: Array<{
        label: string
        url: string
        visibleOnAllWorkspaces?: boolean
        acceptFirstMouse?: boolean
      }>
    }
  }

  const captionWindow = config.app.windows.find((window) => window.label === 'caption')
  const railWindow = config.app.windows.find((window) => window.label === 'caption-rail')

  expect(captionWindow?.url).toBe('/caption')
  expect(railWindow?.url).toBe('/caption-rail')
  expect(captionWindow?.visibleOnAllWorkspaces).toBe(true)
  expect(railWindow?.visibleOnAllWorkspaces).toBe(true)
  expect(captionWindow?.acceptFirstMouse).toBe(true)
  expect(railWindow?.acceptFirstMouse).toBe(true)
})
