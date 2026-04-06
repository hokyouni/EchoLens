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
  display: flex;
  height: 100vh;
  background: var(--ivory);
  color: var(--slate);
  font-family: -apple-system, 'PingFang SC', 'SF Pro Text', sans-serif;
  font-size: 14px;
}

.main-content {
  flex: 1;
  padding: 1.25rem;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
}
</style>
