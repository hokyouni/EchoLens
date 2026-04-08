<template>
  <div class="app-layout">
    <SidebarNav />
    <main class="main-content">
      <div class="view-container">
        <slot />
      </div>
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
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.view-container {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  padding: var(--space-5) var(--space-6);
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}

.view-container > * {
  width: 100%;
}
</style>
