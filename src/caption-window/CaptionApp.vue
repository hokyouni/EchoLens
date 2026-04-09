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
import { useEngineStore } from '../stores/engine'
import { useOverlayStore } from '../stores/overlay'

const captionStore = useCaptionStore()
const configStore = useConfigStore()
const engineStore = useEngineStore()
const overlayStore = useOverlayStore()

onMounted(async () => {
  await Promise.all([
    configStore.init(),
    captionStore.init(),
    engineStore.init(),
    overlayStore.init(),
  ])
  await configStore.load()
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
