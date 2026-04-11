<template>
  <slot />
</template>

<script setup lang="ts">
import { onMounted, onUnmounted, watchEffect } from 'vue'

import { listen, UnlistenFn } from '@tauri-apps/api/event'

import { useConfigStore } from '../stores/config'
import { DEFAULT_CAPTION_STYLE, type CaptionStyle } from '../types'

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

  // Convert hex color + opacity to rgba for reliable transparency support
  const bgColor = style.bg_color || DEFAULT_CAPTION_STYLE.bg_color
  const bgOpacity = style.bg_opacity ?? DEFAULT_CAPTION_STYLE.bg_opacity
  const hasSurfaceFill = bgOpacity > 0.001
  const hasOpaqueSurface = bgOpacity >= 0.999
  const r = parseInt(bgColor.slice(1, 3), 16)
  const g = parseInt(bgColor.slice(3, 5), 16)
  const b = parseInt(bgColor.slice(5, 7), 16)
  root.style.setProperty(
    '--cap-bg-color',
    hasSurfaceFill
      ? hasOpaqueSurface
        ? `rgb(${r}, ${g}, ${b})`
        : `rgba(${r}, ${g}, ${b}, ${bgOpacity})`
      : 'transparent',
  )
  root.style.setProperty(
    '--cap-border-color',
    hasSurfaceFill ? 'rgba(255, 255, 255, 0.14)' : 'transparent',
  )
  root.style.setProperty(
    '--cap-toolbar-line',
    hasSurfaceFill ? 'rgba(255, 255, 255, 0.08)' : 'transparent',
  )
  root.style.setProperty(
    '--cap-muted-color',
    hasSurfaceFill ? 'rgba(255, 255, 255, 0.72)' : 'rgba(255, 255, 255, 0.56)',
  )
  root.style.setProperty(
    '--cap-shadow',
    'none',
  )

  const blurRadius = style.blur_radius ?? DEFAULT_CAPTION_STYLE.blur_radius
  const blurValue = hasSurfaceFill && !hasOpaqueSurface && blurRadius > 0 ? `blur(${blurRadius}px)` : 'none'
  root.style.setProperty('--cap-blur', blurValue)
  root.style.setProperty('--cap-radius', `${style.border_radius ?? DEFAULT_CAPTION_STYLE.border_radius}px`)
  root.style.setProperty('--cap-pad-h', `${style.padding_h ?? DEFAULT_CAPTION_STYLE.padding_h}px`)
  root.style.setProperty('--cap-pad-v', `${style.padding_v ?? DEFAULT_CAPTION_STYLE.padding_v}px`)

}

async function initStyleListener() {
  unlistenStyleUpdate = await listen<Partial<CaptionStyle>>('style:update', (event) => {
    configStore.config.caption_style = {
      ...configStore.config.caption_style,
      ...event.payload,
    }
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
