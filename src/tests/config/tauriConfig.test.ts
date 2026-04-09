// @vitest-environment node

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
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

test('bundle identifier stays on the legacy app id for TCC compatibility', () => {
  const config = tauriConfig as { identifier: string }

  expect(config.identifier).toBe('com.echolens.app')
})

test('Info.plist declares macOS audio and screen capture usage descriptions', () => {
  const infoPlist = readFileSync(resolve(process.cwd(), 'src-tauri/Info.plist'), 'utf8')

  expect(infoPlist).toContain('NSMicrophoneUsageDescription')
  expect(infoPlist).toContain('NSAudioCaptureUsageDescription')
  expect(infoPlist).toContain('NSScreenCaptureUsageDescription')
})
