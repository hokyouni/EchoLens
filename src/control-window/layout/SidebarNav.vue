<template>
  <nav class="nav-rail">
    <div class="brand-mark">EL</div>

    <span class="status-dot" :class="engineStore.status" />

    <div class="nav-items">
      <RouterLink class="nav-item" to="/" exact-active-class="is-active" :title="t('nav.control')">
        <span class="nav-icon">▶</span>
        <span class="nav-label">{{ t('nav.control') }}</span>
      </RouterLink>
      <RouterLink class="nav-item" to="/style" exact-active-class="is-active" :title="t('nav.style')">
        <span class="nav-icon">✎</span>
        <span class="nav-label">{{ t('nav.style') }}</span>
      </RouterLink>
      <RouterLink class="nav-item" to="/log" exact-active-class="is-active" :title="t('nav.log')">
        <span class="nav-icon">☰</span>
        <span class="nav-label">{{ t('nav.log') }}</span>
      </RouterLink>
      <RouterLink class="nav-item" to="/general" exact-active-class="is-active" :title="t('nav.general')">
        <span class="nav-icon">⚙</span>
        <span class="nav-label">{{ t('nav.general') }}</span>
      </RouterLink>
      <RouterLink class="nav-item" to="/advanced" exact-active-class="is-active" :title="t('nav.advanced')">
        <span class="nav-icon">⚒</span>
        <span class="nav-label">{{ t('nav.advanced') }}</span>
      </RouterLink>
      <RouterLink class="nav-item" to="/debug" exact-active-class="is-active" :title="t('nav.debug')">
        <span class="nav-icon">◉</span>
        <span class="nav-label">{{ t('nav.debug') }}</span>
      </RouterLink>
    </div>
  </nav>
</template>

<script setup lang="ts">
import { useI18n } from '../../i18n'
import { useEngineStore } from '../../stores/engine'

const { t } = useI18n()
const engineStore = useEngineStore()
</script>

<style scoped>
.nav-rail {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-3);
  height: 100%;
  padding: var(--space-5) 0 var(--space-6);
  background: linear-gradient(180deg, rgba(255, 249, 241, 0.82), rgba(247, 238, 224, 0.74));
  border-right: 1px solid var(--line);
  width: 72px;
  overflow-y: auto;
  box-sizing: border-box;
}

.brand-mark {
  width: 40px;
  height: 40px;
  border-radius: 14px;
  background: linear-gradient(135deg, var(--accent), var(--sky));
  color: #fff;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--text-xs);
  font-weight: 800;
  letter-spacing: 0.08em;
  flex-shrink: 0;
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: var(--muted-soft);
  flex-shrink: 0;
}

.status-dot.running {
  background: var(--olive);
}

.status-dot.starting,
.status-dot.stopping {
  background: var(--accent);
}

.nav-items {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-1);
  width: 100%;
  padding: 0 var(--space-2);
  box-sizing: border-box;
}

.nav-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  width: 56px;
  padding: var(--space-2) 0;
  border-radius: var(--radius-lg);
  text-decoration: none;
  color: var(--muted);
  transition: background 0.15s ease, color 0.15s ease;
}

.nav-item:hover {
  background: var(--state-hover);
  color: var(--ink-soft);
}

.nav-item.is-active {
  background: var(--accent-soft);
  color: var(--accent-strong);
}

.nav-icon {
  font-size: var(--text-lg);
  line-height: 1;
}

.nav-label {
  font-size: var(--text-2xs);
  font-weight: 600;
  letter-spacing: 0.02em;
}
</style>
