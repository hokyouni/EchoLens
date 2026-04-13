<template>
  <!-- eslint-disable vue/no-v-html -->
  <span class="m3-icon" :class="{ filled }" :style="{ width: sizePx, height: sizePx }" v-html="svg" />
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { icons } from './registry'

const props = withDefaults(defineProps<{
  name: keyof typeof icons
  filled?: boolean
  size?: number
}>(), {
  filled: false,
  size: 24,
})

const sizePx = computed(() => `${props.size}px`)

const svg = computed(() => {
  const path = icons[props.name]
  const cls = props.filled ? 'icon-filled' : 'icon-outlined'
  return `<svg class="${cls}" viewBox="0 0 24 24" width="100%" height="100%" xmlns="http://www.w3.org/2000/svg">${path}</svg>`
})
</script>

<style scoped>
.m3-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  color: inherit;
  line-height: 1;
}

.m3-icon :deep(svg) {
  fill: currentColor;
}
</style>
