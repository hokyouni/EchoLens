<template>
  <slot />
</template>

<script setup lang="ts">
import { watchEffect } from 'vue'

import { useConfigStore } from '../stores/config'

const configStore = useConfigStore()

watchEffect(() => {
  const style = configStore.config.caption_style
  const root = document.documentElement

  root.style.setProperty('--cap-font-family', style.font_family)
  root.style.setProperty('--cap-font-size', `${style.font_size}rem`)
  root.style.setProperty('--cap-font-weight', String(style.font_weight))
  root.style.setProperty('--cap-text-color', style.text_color)
  root.style.setProperty('--cap-trans-color', style.trans_color)
  root.style.setProperty('--cap-prev-opacity', String(style.prev_opacity))
  root.style.setProperty('--cap-bg-color', style.bg_color)
  root.style.setProperty('--cap-bg-opacity', String(style.bg_opacity))
  root.style.setProperty('--cap-blur', style.blur_radius > 0 ? `blur(${style.blur_radius}px)` : 'none')
  root.style.setProperty('--cap-radius', `${style.border_radius}px`)
  root.style.setProperty('--cap-pad-h', `${style.padding_h}px`)
  root.style.setProperty('--cap-pad-v', `${style.padding_v}px`)
  root.style.setProperty('--cap-max-width', `${style.max_width}px`)
})
</script>
