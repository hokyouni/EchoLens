<template>
  <nav class="nav-rail" aria-label="Main navigation">
    <div class="brand-mark">EL</div>

    <span class="status-dot" :class="engineStore.status" :aria-label="t(`engine.${engineStore.status}`)" />

    <div class="nav-group nav-group--primary">
      <RouterLink
        v-for="item in primaryItems"
        :key="item.to"
        :to="item.to"
        :exact-active-class="'is-active'"
        class="nav-item"
        :title="item.label"
      >
        <span class="nav-indicator" />
        <span class="nav-icon"><M3Icon :name="item.icon" :size="24" /></span>
        <span class="nav-label">{{ item.label }}</span>
      </RouterLink>
    </div>

    <div class="nav-group nav-group--secondary">
      <RouterLink
        v-for="item in secondaryItems"
        :key="item.to"
        :to="item.to"
        :exact-active-class="'is-active'"
        class="nav-item"
        :title="item.label"
      >
        <span class="nav-indicator" />
        <span class="nav-icon"><M3Icon :name="item.icon" :size="24" /></span>
        <span class="nav-label">{{ item.label }}</span>
      </RouterLink>
    </div>
  </nav>
</template>

<script setup lang="ts">
import { useI18n } from '../../i18n'
import { useEngineStore } from '../../stores/engine'
import M3Icon from '../icons/M3Icon.vue'

const { t } = useI18n()
const engineStore = useEngineStore()

const primaryItems = [
  { to: '/', icon: 'dashboard', label: t('nav.control') },
  { to: '/style', icon: 'palette', label: t('nav.style') },
  { to: '/log', icon: 'list', label: t('nav.log') },
]

const secondaryItems = [
  { to: '/general', icon: 'settings', label: t('nav.general') },
  { to: '/advanced', icon: 'tune', label: t('nav.advanced') },
  { to: '/debug', icon: 'bug_report', label: t('nav.debug') },
]
</script>

<style scoped>
.nav-rail {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-2);
  height: 100%;
  width: 80px;
  padding: var(--space-3) 0;
  background: var(--md-sys-color-surface);
  border-right: 1px solid var(--md-sys-color-outline-variant);
  box-sizing: border-box;
  overflow-y: auto;
}

.brand-mark {
  width: 40px;
  height: 40px;
  border-radius: var(--radius-lg);
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--text-xs);
  font-weight: 800;
  letter-spacing: 0.08em;
  flex-shrink: 0;
  margin-bottom: var(--space-2);
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: var(--md-sys-color-outline);
  flex-shrink: 0;
  margin-bottom: var(--space-2);
}

.status-dot.running {
  background: #5b7652;
}

.status-dot.starting,
.status-dot.stopping {
  background: var(--md-sys-color-primary);
}

.nav-group {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-1);
  width: 100%;
  padding: 0 var(--space-2);
  box-sizing: border-box;
}

.nav-group--primary {
  flex: 0 0 auto;
}

.nav-group--secondary {
  flex: 1 1 auto;
  justify-content: flex-end;
  padding-top: var(--space-4);
  border-top: 1px solid var(--md-sys-color-outline-variant);
  margin-top: var(--space-2);
}

.nav-item {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  width: 56px;
  padding: var(--space-1) 0;
  border-radius: var(--radius-lg);
  text-decoration: none;
  color: var(--md-sys-color-on-surface-variant);
  transition: background 0.15s ease, color 0.15s ease;
  cursor: pointer;
}

.nav-item:hover {
  background: var(--state-hover);
  color: var(--md-sys-color-on-surface);
}

.nav-item:focus-visible {
  outline: 2px solid var(--md-sys-color-primary);
  outline-offset: 2px;
}

.nav-indicator {
  display: none;
}

.nav-item.is-active .nav-indicator {
  display: block;
  position: absolute;
  left: 0;
  top: 50%;
  transform: translateY(-50%);
  width: 3px;
  height: 32px;
  border-radius: 0 3px 3px 0;
  background: var(--md-sys-color-primary);
}

.nav-item.is-active {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.nav-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: var(--radius-md);
  transition: background 0.15s ease;
}

.nav-item.is-active .nav-icon {
  background: var(--md-sys-color-secondary-container);
}

.nav-label {
  font-size: var(--text-2xs);
  font-weight: 600;
  letter-spacing: 0.02em;
  text-align: center;
  line-height: 1.2;
}

/* ── Narrow: bottom NavigationBar ── */
@media (max-width: 600px) {
  .nav-rail {
    display: none;
  }
}
</style>
