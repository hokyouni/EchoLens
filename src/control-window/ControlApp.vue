<template>
  <AppLayout>
    <RouterView v-slot="{ Component }">
      <component :is="Component" class="control-view" />
    </RouterView>
  </AppLayout>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'

import AppLayout from './layout/AppLayout.vue'
import { useEngineStore } from '../stores/engine'
import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'
import { useOverlayStore } from '../stores/overlay'

const engineStore = useEngineStore()
const captionStore = useCaptionStore()
const configStore = useConfigStore()
const overlayStore = useOverlayStore()

onMounted(async () => {
  await Promise.all([
    configStore.init(),
    engineStore.init(),
    captionStore.init(),
    overlayStore.init(),
  ])
  await configStore.load()
})
</script>

<style>
@import '../control-window/tokens.css';

html,
body,
#app {
  margin: 0;
  padding: 0;
  height: 100%;
  background: var(--shell-bg);
  font-family: var(--font-ui);
  color: var(--ink);
}

.control-view {
  width: 100%;
  max-width: 100%;
  min-width: 0;
  min-height: 0;
}
</style>
