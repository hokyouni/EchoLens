<template>
  <StyleProvider>
    <CaptionOverlay />
  </StyleProvider>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'

import CaptionOverlay from './CaptionOverlay.vue'
import StyleProvider from './StyleProvider.vue'
import { useAdaptiveStore } from '../stores/adaptive'
import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'
import { useEngineStore } from '../stores/engine'
import { useOverlayStore } from '../stores/overlay'

const captionStore = useCaptionStore()
const configStore = useConfigStore()
const engineStore = useEngineStore()
const overlayStore = useOverlayStore()
const adaptiveStore = useAdaptiveStore()

onMounted(async () => {
  await Promise.all([
    configStore.init(),
    captionStore.init(),
    engineStore.init(),
    overlayStore.init(),
    adaptiveStore.init(),
  ])
  await configStore.load()
})
</script>
