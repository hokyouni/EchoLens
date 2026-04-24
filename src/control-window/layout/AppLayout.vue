<template>
  <div class="app-layout" v-bind="$attrs">
    <SidebarNav />

    <nav class="bottom-nav" aria-label="Main navigation">
      <RouterLink
        v-for="item in bottomNavItems"
        :key="item.to"
        :to="item.to"
        exact-active-class="is-active"
        class="bottom-nav-item"
      >
        <span class="bottom-nav-icon"><M3Icon :name="item.icon" :size="20" /></span>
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
  grid-template-columns: 148px minmax(0, 1fr);
  grid-template-rows: 1fr;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: var(--shell-bg);
  color: var(--md-sys-color-on-surface);
  font-family: var(--font-ui);
  font-size: var(--text-md);
}

.main-shell {
  position: relative;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.24), transparent 112px),
    transparent;
}

.main-shell::before {
  content: '';
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    radial-gradient(circle at top right, color-mix(in srgb, var(--md-sys-color-primary-container) 42%, transparent), transparent 28%),
    radial-gradient(circle at left bottom, rgba(118, 153, 198, 0.1), transparent 32%);
  opacity: 0.8;
}

.main-scroll {
  position: relative;
  height: 100%;
  overflow-x: hidden;
  overflow-y: auto;
  padding-top: max(16px, env(titlebar-area-height, 0px));
}

.main-scroll::-webkit-scrollbar {
  width: 8px;
}

.main-scroll::-webkit-scrollbar-track {
  background: transparent;
}

.main-scroll::-webkit-scrollbar-thumb {
  background: color-mix(in srgb, var(--md-sys-color-outline) 34%, transparent);
  border-radius: 999px;
}

.main-scroll::-webkit-scrollbar-thumb:hover {
  background: color-mix(in srgb, var(--md-sys-color-outline) 52%, transparent);
}

.main-content {
  position: relative;
  min-width: 0;
  min-height: 100%;
  width: min(100%, 1120px);
  margin: 0 auto;
  padding: calc(var(--space-4) + max(10px, env(titlebar-area-height, 0px))) var(--space-7) var(--space-7);
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

:slotted(*) {
  width: 100%;
  min-width: 0;
}

.bottom-nav {
  display: none;
}

@media (max-width: 720px) {
  .app-layout {
    grid-template-columns: 1fr;
    grid-template-rows: 1fr auto;
  }

  .bottom-nav {
    display: flex;
    align-items: center;
    justify-content: space-around;
    min-height: 72px;
    background: color-mix(in srgb, var(--panel-strong) 94%, transparent);
    border-top: 1px solid var(--line);
    backdrop-filter: blur(22px);
    padding: 0 var(--space-2);
    box-sizing: border-box;
    overflow-x: auto;
  }

  .bottom-nav-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 56px;
    height: 56px;
    border-radius: 16px;
    text-decoration: none;
    color: var(--md-sys-color-on-surface-variant);
    transition: background 0.16s ease, color 0.16s ease, transform 0.16s ease;
    cursor: pointer;
    padding: 0 var(--space-2);
  }

  .bottom-nav-item:hover {
    background: rgba(255, 255, 255, 0.4);
    color: var(--md-sys-color-on-surface);
  }

  .bottom-nav-item:focus-visible {
    outline: 2px solid var(--md-sys-color-primary);
    outline-offset: 2px;
  }

  .bottom-nav-item.is-active {
    color: var(--md-sys-color-primary);
  }

  .bottom-nav-item.is-active .bottom-nav-icon {
    background: var(--md-sys-color-primary-container);
    box-shadow: 0 10px 20px rgba(182, 71, 84, 0.18);
  }

  .bottom-nav-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 34px;
    border-radius: 12px;
    transition: background 0.16s ease, box-shadow 0.16s ease;
  }

  .bottom-nav-label {
    font-size: var(--text-2xs);
    font-weight: 700;
    letter-spacing: 0.02em;
    text-align: center;
  }

  .main-content {
    width: 100%;
    padding: var(--space-4) var(--space-4) calc(var(--space-6) + 8px);
  }
}

@media (min-width: 721px) and (max-width: 980px) {
  .app-layout {
    grid-template-columns: 132px minmax(0, 1fr);
  }

  .main-content {
    padding: calc(var(--space-4) + max(10px, env(titlebar-area-height, 0px))) var(--space-5) var(--space-6);
  }
}
</style>
