// @vitest-environment node

import { expect, test } from 'vitest'
import tauriConfig from '../../../src-tauri/tauri.conf.json'

test('caption and caption rail windows load their dedicated routes', () => {
  const config = tauriConfig as {
    app: { windows: Array<{ label: string; url: string }> }
  }

  const captionWindow = config.app.windows.find((window) => window.label === 'caption')
  const railWindow = config.app.windows.find((window) => window.label === 'caption-rail')

  expect(captionWindow?.url).toBe('/caption')
  expect(railWindow?.url).toBe('/caption-rail')
})
