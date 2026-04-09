<template>
  <div class="app-layout">
    <SidebarNav />
    <main class="main-shell">
      <div class="main-scroll">
        <div class="main-content">
          <slot />
        </div>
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
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: var(--shell-bg);
  color: var(--ink);
  font-family: var(--font-ui);
  font-size: var(--text-md);
}

.main-shell {
  position: relative;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background:
    linear-gradient(180deg, rgba(255, 253, 249, 0.74), rgba(250, 244, 235, 0.62)),
    radial-gradient(circle at top right, rgba(115, 160, 214, 0.14), transparent 32%);
}

.main-shell::before {
  content: '';
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.16), transparent 18%),
    linear-gradient(90deg, rgba(255, 255, 255, 0.12), transparent 22%);
}

.main-scroll {
  position: relative;
  height: 100%;
  overflow-x: hidden;
  overflow-y: auto;
}

.main-scroll::-webkit-scrollbar {
  width: 10px;
}

.main-scroll::-webkit-scrollbar-track {
  background: rgba(255, 255, 255, 0.22);
}

.main-scroll::-webkit-scrollbar-thumb {
  background: rgba(112, 100, 83, 0.32);
  border-radius: 999px;
}

.main-scroll::-webkit-scrollbar-thumb:hover {
  background: rgba(112, 100, 83, 0.48);
}

.main-content {
  position: relative;
  min-width: 0;
  min-height: 100%;
  padding: var(--space-5) var(--space-6);
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}

:slotted(*) {
  width: 100%;
  min-width: 0;
}
</style>
