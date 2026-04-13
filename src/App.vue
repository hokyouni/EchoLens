<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const route = useRoute()

const appModeClass = computed(() => {
  if (route.path.startsWith('/caption')) {
    return 'app-root--caption'
  }

  return 'app-root--control'
})
</script>

<template>
  <div class="app-root" :class="appModeClass">
    <RouterView />
  </div>
</template>

<style>
@import './control-window/tokens.css';

html,
body {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
}

body {
  min-width: 0;
  min-height: 0;
  font-family: 'SF Pro Display', 'PingFang SC', 'IBM Plex Sans', 'Helvetica Neue', sans-serif;
  background: transparent;
}

#app {
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

button,
input,
select,
textarea {
  font: inherit;
}

.app-root {
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
}

.app-root--control {
  overflow: hidden;
  background:
    radial-gradient(circle at top left, rgba(252, 223, 189, 0.66), transparent 32%),
    radial-gradient(circle at 84% 12%, rgba(115, 160, 214, 0.16), transparent 28%),
    linear-gradient(160deg, #f6eedf 0%, #f1e6d6 56%, #efe4d6 100%);
}

.app-root--caption {
  display: flex;
  align-items: stretch;
  justify-content: center;
  overflow: hidden;
  background: transparent;
}
</style>
