<template>
  <AppLayout id="control-app">
    <RouterView v-slot="{ Component }">
      <Transition name="shared-axis" mode="out-in">
        <component :is="Component" class="control-view" :key="$route.path" />
      </Transition>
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
import { applyThemeToRoot, getThemeState } from './m3-tokens'

const engineStore = useEngineStore()
const captionStore = useCaptionStore()
const configStore = useConfigStore()
const overlayStore = useOverlayStore()

function isTauriRuntimeAvailable() {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

onMounted(async () => {
  const themeState = getThemeState()
  applyThemeToRoot(themeState.seed, themeState.dark)

  if (!isTauriRuntimeAvailable()) {
    return
  }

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
.control-view {
  display: flex;
  flex-direction: column;
  flex: 1 0 auto;
  width: 100%;
  max-width: 100%;
  min-width: 0;
  min-height: 100%;
}

/* ── Shared-axis page transition ── */
.shared-axis-enter-active,
.shared-axis-leave-active {
  transition: opacity 200ms ease, transform 200ms ease;
}

.shared-axis-enter-from {
  opacity: 0;
  transform: translateX(16px);
}

.shared-axis-leave-to {
  opacity: 0;
  transform: translateX(-16px);
}

/* Respect reduced-motion preferences */
@media (prefers-reduced-motion: reduce) {
  .shared-axis-enter-active,
  .shared-axis-leave-active {
    transition: opacity 150ms ease;
  }

  .shared-axis-enter-from,
  .shared-axis-leave-to {
    transform: none;
  }
}
</style>

