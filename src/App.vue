<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const route = useRoute()

const appModeClass = computed(() => {
  if (route.path === '/caption') {
    return 'app-root--caption'
  }

  if (route.path === '/caption-rail') {
    return 'app-root--caption-rail'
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
  font-family: var(--font-ui);
  color: var(--ink);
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
  background: var(--shell-bg);
}

.app-root--caption {
  display: flex;
  align-items: flex-end;
  overflow: hidden;
  background: transparent;
}

.app-root--caption-rail {
  overflow: hidden;
  background: transparent;
}
</style>
