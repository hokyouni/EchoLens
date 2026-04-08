<template>
  <slot />
</template>

<script setup lang="ts">
import { onMounted, onUnmounted, watchEffect } from 'vue'

import { listen, UnlistenFn } from '@tauri-apps/api/event'

import { useConfigStore } from '../stores/config'
import { DEFAULT_CAPTION_STYLE } from '../types'

const configStore = useConfigStore()
let unlistenStyleUpdate: UnlistenFn | undefined

function applyStyle() {
  const style = configStore.config.caption_style
  const root = document.documentElement

  root.style.setProperty('--cap-font-family', style.font_family || DEFAULT_CAPTION_STYLE.font_family)
  root.style.setProperty('--cap-font-size', `${style.font_size ?? DEFAULT_CAPTION_STYLE.font_size}rem`)
  root.style.setProperty('--cap-font-weight', String(style.font_weight ?? DEFAULT_CAPTION_STYLE.font_weight))
  root.style.setProperty('--cap-text-color', style.text_color || DEFAULT_CAPTION_STYLE.text_color)
  root.style.setProperty('--cap-trans-color', style.trans_color || DEFAULT_CAPTION_STYLE.trans_color)
  root.style.setProperty('--cap-prev-opacity', String(style.prev_opacity ?? DEFAULT_CAPTION_STYLE.prev_opacity))
  root.style.setProperty('--cap-bg-color', style.bg_color || DEFAULT_CAPTION_STYLE.bg_color)
  root.style.setProperty('--cap-bg-opacity', String(style.bg_opacity ?? DEFAULT_CAPTION_STYLE.bg_opacity))
  const blurRadius = style.blur_radius ?? DEFAULT_CAPTION_STYLE.blur_radius
  const blurValue = blurRadius > 0 ? `blur(${blurRadius}px)` : 'none'
  root.style.setProperty('--cap-blur', blurValue)
  root.style.setProperty('--cap-radius', `${style.border_radius ?? DEFAULT_CAPTION_STYLE.border_radius}px`)
  root.style.setProperty('--cap-pad-h', `${style.padding_h ?? DEFAULT_CAPTION_STYLE.padding_h}px`)
  root.style.setProperty('--cap-pad-v', `${style.padding_v ?? DEFAULT_CAPTION_STYLE.padding_v}px`)
  root.style.setProperty('--cap-max-width', `${style.max_width ?? DEFAULT_CAPTION_STYLE.max_width}px`)
}

async function initStyleListener() {
  unlistenStyleUpdate = await listen('style:update', async () => {
    await configStore.load()
  })
}

// Apply styles synchronously during setup (before first paint)
applyStyle()

// Re-apply after mount and when config changes
onMounted(() => {
  applyStyle()
  initStyleListener()
})
onUnmounted(() => {
  unlistenStyleUpdate?.()
})
watchEffect(() => applyStyle())
</script>
