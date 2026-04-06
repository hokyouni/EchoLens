<template>
  <StyleProvider>
    <CaptionOverlay />
  </StyleProvider>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'

import CaptionOverlay from './CaptionOverlay.vue'
import StyleProvider from './StyleProvider.vue'
import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'

const captionStore = useCaptionStore()
const configStore = useConfigStore()

onMounted(async () => {
  await configStore.load()
  await configStore.init()
  await captionStore.init()
})
</script>

<style>
html,
body,
#app {
  margin: 0;
  padding: 0;
  background: transparent;
  overflow: hidden;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: flex-end;
}
</style>
