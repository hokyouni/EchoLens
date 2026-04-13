<template>
  <div class="app-layout" v-bind="$attrs">
    <SidebarNav />

    <!-- Bottom nav for narrow viewports -->
    <nav class="bottom-nav" aria-label="Main navigation">
      <RouterLink
        v-for="item in bottomNavItems"
        :key="item.to"
        :to="item.to"
        exact-active-class="is-active"
        class="bottom-nav-item"
      >
        <span class="bottom-nav-icon"><M3Icon :name="item.icon" :size="24" /></span>
        <span class="bottom-nav-label">{{ item.label }}</span>
      </RouterLink>
    </nav>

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
import { computed } from 'vue'
import { useI18n } from '../../i18n'
import M3Icon from '../icons/M3Icon.vue'
import SidebarNav from './SidebarNav.vue'

const { t } = useI18n()

const bottomNavItems = computed(() => [
  { to: '/', icon: 'dashboard', label: t('nav.control') },
  { to: '/style', icon: 'palette', label: t('nav.style') },
  { to: '/log', icon: 'list', label: t('nav.log') },
  { to: '/general', icon: 'settings', label: t('nav.general') },
  { to: '/advanced', icon: 'tune', label: t('nav.advanced') },
])
</script>

<style scoped>
.app-layout {
  display: grid;
  grid-template-columns: 80px minmax(0, 1fr);
  grid-template-rows: 1fr;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  font-family: var(--font-ui);
  font-size: var(--text-md);
}

.main-shell {
  position: relative;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: var(--md-sys-color-background);
}

.main-scroll {
  position: relative;
  height: 100%;
  overflow-x: hidden;
  overflow-y: auto;
}

.main-scroll::-webkit-scrollbar {
  width: 8px;
}

.main-scroll::-webkit-scrollbar-track {
  background: transparent;
}

.main-scroll::-webkit-scrollbar-thumb {
  background: color-mix(in srgb, var(--md-sys-color-outline) 40%, transparent);
  border-radius: 999px;
}

.main-scroll::-webkit-scrollbar-thumb:hover {
  background: color-mix(in srgb, var(--md-sys-color-outline) 60%, transparent);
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

/* ── Bottom NavigationBar (narrow) ── */
.bottom-nav {
  display: none;
}

@media (max-width: 600px) {
  .app-layout {
    grid-template-columns: 1fr;
    grid-template-rows: 1fr auto;
  }

  .bottom-nav {
    display: flex;
    align-items: center;
    justify-content: space-around;
    height: 64px;
    background: var(--md-sys-color-surface-container);
    border-top: 1px solid var(--md-sys-color-outline-variant);
    padding: 0 var(--space-2);
    box-sizing: border-box;
    overflow-x: auto;
  }

  .bottom-nav-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-width: 48px;
    height: 56px;
    border-radius: var(--radius-lg);
    text-decoration: none;
    color: var(--md-sys-color-on-surface-variant);
    transition: background 0.15s ease, color 0.15s ease;
    cursor: pointer;
    padding: 0 var(--space-2);
  }

  .bottom-nav-item:hover {
    background: var(--state-hover);
    color: var(--md-sys-color-on-surface);
  }

  .bottom-nav-item:focus-visible {
    outline: 2px solid var(--md-sys-color-primary);
    outline-offset: 2px;
  }

  .bottom-nav-item.is-active {
    color: var(--md-sys-color-on-secondary-container);
  }

  .bottom-nav-item.is-active .bottom-nav-icon {
    background: var(--md-sys-color-secondary-container);
    border-radius: var(--radius-md);
  }

  .bottom-nav-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    transition: background 0.15s ease;
  }

  .bottom-nav-label {
    font-size: var(--text-2xs);
    font-weight: 600;
    letter-spacing: 0.02em;
    text-align: center;
  }

  .main-content {
    padding: var(--space-4) var(--space-4);
  }
}

/* ── Compact (601–840px): reduce density ── */
@media (min-width: 601px) and (max-width: 840px) {
  .main-content {
    padding: var(--space-4) var(--space-5);
  }
}
</style>
