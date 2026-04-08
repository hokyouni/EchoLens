<template>
  <div class="app-layout">
    <SidebarNav />
    <main class="main-content">
      <slot />
    </main>
  </div>
</template>

<script setup lang="ts">
import SidebarNav from './SidebarNav.vue'
</script>

<style scoped>
.app-layout {
  display: grid;
  grid-template-columns: 72px minmax(0, 1fr);
  height: 100vh;
  background: var(--shell-bg);
  color: var(--ink);
  font-family: -apple-system, 'PingFang SC', 'SF Pro Text', sans-serif;
  font-size: var(--text-md);
}

.main-content {
  padding: var(--space-5) var(--space-6);
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}
</style>
