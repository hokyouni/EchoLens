<template>
  <nav class="nav-rail" aria-label="Main navigation">
    <div class="titlebar-spacer" data-tauri-drag-region aria-hidden="true">
      <div class="brand-pill">
        <span class="brand-dot" />
        <span class="brand-text">EchoLens</span>
      </div>
    </div>

    <div class="nav-group nav-group--primary">
      <RouterLink
        v-for="item in primaryItems"
        :key="item.to"
        :to="item.to"
        :exact-active-class="'is-active'"
        class="nav-item"
        :title="item.label"
      >
        <span class="nav-icon"><M3Icon :name="item.icon" :size="20" /></span>
        <span class="nav-label">{{ item.label }}</span>
      </RouterLink>
    </div>

    <div class="nav-divider" />

    <div class="nav-group nav-group--secondary">
      <RouterLink
        v-for="item in secondaryItems"
        :key="item.to"
        :to="item.to"
        :exact-active-class="'is-active'"
        class="nav-item"
        :title="item.label"
      >
        <span class="nav-icon"><M3Icon :name="item.icon" :size="20" /></span>
        <span class="nav-label">{{ item.label }}</span>
      </RouterLink>
    </div>
  </nav>
</template>

<script setup lang="ts">
import { useI18n } from '../../i18n'
import M3Icon from '../icons/M3Icon.vue'

const { t } = useI18n()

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
  position: relative;
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  height: 100%;
  width: 160px;
  padding: 0 14px var(--space-4);
  background: color-mix(in srgb, var(--panel-strong) 92%, rgba(255, 255, 255, 0.42));
  border-right: 1px solid var(--line);
  backdrop-filter: blur(26px) saturate(1.04);
  box-sizing: border-box;
  overflow-y: auto;
}

.nav-rail::before {
  content: '';
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.42), transparent 124px),
    radial-gradient(circle at -8% 0%, color-mix(in srgb, var(--md-sys-color-primary-container) 62%, transparent), transparent 36%);
  opacity: 0.92;
}

.titlebar-spacer {
  position: relative;
  z-index: 1;
  width: 100%;
  min-height: 88px;
  padding-top: max(16px, env(titlebar-area-height, 0px));
  box-sizing: border-box;
  flex-shrink: 0;
  display: flex;
  align-items: center;
}

.brand-pill {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-height: 34px;
  padding: 0 12px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.7);
  border: 1px solid rgba(255, 255, 255, 0.82);
  box-shadow: 0 8px 20px rgba(123, 89, 82, 0.08);
}

.brand-dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: var(--md-sys-color-primary);
  box-shadow: 0 0 0 4px color-mix(in srgb, var(--md-sys-color-primary-container) 65%, transparent);
}

.brand-text {
  font-size: var(--text-sm);
  font-weight: 700;
  letter-spacing: 0.01em;
  color: var(--md-sys-color-on-surface);
}

.nav-group {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.nav-group--secondary {
  margin-top: auto;
}

.nav-divider {
  position: relative;
  z-index: 1;
  width: calc(100% - 14px);
  height: 1px;
  margin: 2px auto;
  background: linear-gradient(90deg, transparent, var(--line-strong), transparent);
}

.nav-item {
  position: relative;
  display: grid;
  grid-template-columns: 36px minmax(0, 1fr);
  align-items: center;
  gap: 10px;
  min-height: 46px;
  padding: 0 12px;
  border-radius: 16px;
  text-decoration: none;
  color: var(--md-sys-color-on-surface-variant);
  transition: background 0.18s ease, color 0.18s ease, transform 0.18s ease, box-shadow 0.18s ease;
  cursor: pointer;
}

.nav-item:hover {
  background: rgba(255, 255, 255, 0.52);
  color: var(--md-sys-color-on-surface);
  transform: translateX(1px);
}

.nav-item:focus-visible {
  outline: 2px solid var(--md-sys-color-primary);
  outline-offset: 2px;
}

.nav-item.is-active {
  background: linear-gradient(180deg, rgba(246, 221, 222, 0.95), rgba(248, 226, 216, 0.96));
  color: var(--md-sys-color-primary);
  box-shadow: 0 10px 22px rgba(183, 85, 88, 0.12);
}

.nav-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border-radius: 12px;
  transition: background 0.18s ease, color 0.18s ease;
}

.nav-item:hover .nav-icon {
  background: rgba(255, 255, 255, 0.78);
}

.nav-item.is-active .nav-icon {
  background: rgba(255, 255, 255, 0.92);
}

.nav-label {
  font-size: var(--text-sm);
  font-weight: 600;
  line-height: 1.1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

@media (max-width: 720px) {
  .nav-rail {
    display: none;
  }
}

@media (min-width: 721px) and (max-width: 980px) {
  .nav-rail {
    width: 140px;
    padding-inline: 12px;
  }

  .nav-item {
    grid-template-columns: 34px minmax(0, 1fr);
    padding-inline: 10px;
  }
}
</style>
