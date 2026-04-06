<template>
  <AppLayout>
    <RouterView />
  </AppLayout>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'

import AppLayout from './layout/AppLayout.vue'
import { useEngineStore } from '../stores/engine'
import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'

const engineStore = useEngineStore()
const captionStore = useCaptionStore()
const configStore = useConfigStore()

onMounted(async () => {
  await configStore.load()
  await engineStore.init()
  await captionStore.init()
  await configStore.init()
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
}
</style>
