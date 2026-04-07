<template>
  <nav class="sidebar">
    <div class="nav-group-label">{{ t('engine.start') }}</div>
    <RouterLink class="nav-item" to="/" active-class="active">
      <span class="nav-icon">▶</span>{{ t('nav.control') }}
    </RouterLink>
    <RouterLink class="nav-item" to="/log" active-class="active">
      <span class="nav-icon">📋</span>{{ t('nav.log') }}
    </RouterLink>

    <div class="nav-group-label nav-group-spaced">{{ t('settings.general') }}</div>
    <RouterLink class="nav-item" to="/style" active-class="active">
      <span class="nav-icon">✦</span>{{ t('nav.style') }}
    </RouterLink>
    <RouterLink class="nav-item" to="/general" active-class="active">
      <span class="nav-icon">⚙</span>{{ t('nav.general') }}
    </RouterLink>
    <RouterLink class="nav-item" to="/advanced" active-class="active">
      <span class="nav-icon">⬡</span>{{ t('nav.advanced') }}
    </RouterLink>
  </nav>
</template>

<script setup lang="ts">
import { useI18n } from '../../i18n'

const { t } = useI18n()
</script>

<style scoped>
.sidebar {
  width: 168px;
  background: var(--ivory2);
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  padding: var(--space-3) 0;
  flex-shrink: 0;
}

.nav-group-label {
  padding: var(--space-2) var(--space-5) var(--space-1);
  font-size: var(--text-2xs);
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--slate3);
  font-weight: 700;
}

.nav-group-spaced {
  margin-top: var(--space-2);
}

.nav-item {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2) var(--space-3);
  margin: 0 var(--space-2);
  font-size: var(--text-md);
  color: var(--slate2);
  cursor: pointer;
  border-radius: var(--radius-sm);
  text-decoration: none;
  transition: background 0.1s;
}

.nav-item:hover {
  background: var(--ivory3);
}

.nav-item.active {
  background: var(--ivory3);
  color: var(--clay);
  font-weight: 600;
}

.nav-icon {
  font-size: var(--text-md);
  width: 16px;
  text-align: center;
}
</style>
