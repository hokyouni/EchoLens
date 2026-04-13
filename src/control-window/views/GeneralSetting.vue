<template>
  <div class="settings-page">
    <!-- Hero Card -->
    <section class="hero-surface">
      <div class="hero-content">
        <span class="eyebrow">{{ t('settings.general') }}</span>
        <h1 class="hero-title">{{ t('generalView.heroTitle') }}</h1>
        <p class="hero-subtitle">{{ t('generalView.heroDescription') }}</p>
      </div>
      <div class="hero-status" :class="{ ready: configStore.hasApiKey }">
        <M3Icon :name="configStore.hasApiKey ? 'check_circle' : 'key'" :size="18" />
        <span>{{ configStore.hasApiKey ? t('generalView.keychainReady') : t('generalView.keychainWaiting') }}</span>
      </div>
    </section>

    <div class="settings-grid">
      <!-- Theme Card -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('settings.theme') || 'Theme' }}</span>
        <h2 class="panel-title">{{ t('settings.theme') || 'Appearance' }}</h2>

        <div class="theme-controls">
          <div class="theme-row">
            <span class="theme-label">{{ t('settings.seedColor') || 'Accent color' }}</span>
            <div class="color-picker-row">
              <input
                type="color"
                class="color-picker"
                :value="themeSeed"
                @input="onSeedChange(($event.target as HTMLInputElement).value)"
              />
              <span class="color-value">{{ themeSeed }}</span>
            </div>
          </div>

          <div class="theme-row">
            <span class="theme-label">{{ t('settings.darkMode') || 'Dark mode' }}</span>
            <button
              class="toggle-btn"
              :class="{ active: isDark }"
              :aria-pressed="isDark"
              @click="toggleDark()"
            >
              <M3Icon :name="isDark ? 'dark_mode' : 'light_mode'" :size="20" />
              <span>{{ isDark ? (t('settings.dark') || 'On') : (t('settings.light') || 'Off') }}</span>
            </button>
          </div>
        </div>
      </article>

      <!-- UI Language Card -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('settings.uiLang') }}</span>
        <h2 class="panel-title">{{ t('settings.uiLang') }}</h2>

        <div class="field">
          <select v-model="configStore.config.ui_language" class="control-select" @change="onLangChange()">
            <option value="zh">中文</option>
            <option value="en">English</option>
            <option value="ja">日本語</option>
          </select>
        </div>
      </article>

      <!-- API Key Card -->
      <article class="panel-card key-card">
        <span class="panel-kicker">{{ t('settings.apiKey') }}</span>
        <h2 class="panel-title">{{ t('settings.apiKey') }}</h2>
        <p class="panel-copy">
          {{ t('settings.currentStatus') }}：{{ configStore.hasApiKey ? t('settings.apiKeySet') : t('settings.apiKeyUnset') }}
        </p>

        <div class="action-row">
          <button class="btn-tonal" @click="editingKey = !editingKey">
            <M3Icon name="edit" :size="18" />
            <span>{{ t('settings.apiKeyEdit') }}</span>
          </button>
          <button v-if="configStore.hasApiKey" class="btn-outlined" @click="configStore.deleteApiKey()">
            <M3Icon name="delete" :size="18" />
            <span>{{ t('settings.apiKeyClear') }}</span>
          </button>
        </div>

        <div v-if="editingKey" class="key-form">
          <input
            ref="keyInputRef"
            v-model="keyDraft"
            type="password"
            class="key-input"
            placeholder="sk-..."
            @keydown.enter="saveKey()"
          />
          <div class="action-row">
            <button class="btn-filled" @click="saveKey()">
              <M3Icon name="save" :size="18" />
              <span>{{ t('generalView.saveToKeychain') }}</span>
            </button>
            <button class="btn-outlined" @click="cancelEdit()">
              <M3Icon name="close" :size="18" />
              <span>{{ t('common.cancel') }}</span>
            </button>
          </div>
        </div>

        <p v-if="configStore.keyError" class="key-error">{{ configStore.keyError }}</p>
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'

import { setLang, type Lang, useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import { getThemeState, setThemeSeed, setThemeDark } from '../m3-tokens'
import M3Icon from '../icons/M3Icon.vue'

const configStore = useConfigStore()
const { t } = useI18n()

const editingKey = ref(false)
const keyDraft = ref('')
const keyInputRef = ref<HTMLInputElement | null>(null)

const themeSeed = ref(getThemeState().seed)
const isDark = ref(getThemeState().dark)

watch(editingKey, async value => {
  if (value) {
    await nextTick()
    keyInputRef.value?.focus()
  }
})

function onLangChange() {
  setLang(configStore.config.ui_language as Lang)
  void configStore.save()
}

function onSeedChange(seed: string) {
  themeSeed.value = seed
  setThemeSeed(seed)
}

function toggleDark() {
  isDark.value = !isDark.value
  setThemeDark(isDark.value)
}

async function saveKey() {
  const key = keyDraft.value.trim()
  if (!key) {
    return
  }

  if (!key.startsWith('sk-')) {
    configStore.keyError = t('settings.invalidKeyFormat')
    return
  }

  await configStore.setApiKey(key)

  if (!configStore.keyError) {
    editingKey.value = false
    keyDraft.value = ''
  }
}

function cancelEdit() {
  editingKey.value = false
  keyDraft.value = ''
  configStore.keyError = null
}
</script>

<style scoped>
.settings-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

/* ── Hero Surface ── */
.hero-surface {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-5);
  padding: var(--space-6);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.hero-content {
  flex: 1;
  min-width: 0;
}

.eyebrow,
.panel-kicker {
  display: block;
  font-size: var(--text-2xs);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--md-sys-color-on-surface-variant);
  margin-bottom: var(--space-1);
}

.hero-title,
.panel-title {
  margin: 0 0 var(--space-1);
  font-size: var(--text-xl);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.hero-subtitle,
.panel-copy {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
  line-height: 1.6;
}

.hero-status {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  min-height: var(--btn-h-lg);
  padding: 0 var(--btn-px-lg);
  border-radius: 999px;
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
  font-weight: 600;
  font-size: var(--text-sm);
  flex-shrink: 0;
}

.hero-status.ready {
  background: color-mix(in srgb, #5b7652 14%, transparent);
  color: #5b7652;
}

/* ── Settings Grid ── */
.settings-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-5);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.key-card {
  grid-column: span 2;
}

/* ── Theme Controls ── */
.theme-controls {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.theme-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.theme-label {
  font-size: var(--text-sm);
  font-weight: 500;
  color: var(--md-sys-color-on-surface);
}

.color-picker-row {
  display: flex;
  align-items: center;
  gap: var(--space-2);
}

.color-picker {
  width: 40px;
  height: 40px;
  border: none;
  border-radius: var(--radius-md);
  cursor: pointer;
  background: transparent;
  padding: 0;
}

.color-picker::-webkit-color-swatch-wrapper {
  padding: 0;
}

.color-picker::-webkit-color-swatch {
  border: 2px solid var(--md-sys-color-outline-variant);
  border-radius: var(--radius-md);
}

.color-value {
  font-size: var(--text-sm);
  font-family: var(--font-mono);
  color: var(--md-sys-color-on-surface-variant);
}

.toggle-btn {
  display: flex;
  align-items: center;
  gap: var(--space-1);
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: 999px;
  border: 1px solid var(--md-sys-color-outline);
  background: transparent;
  color: var(--md-sys-color-on-surface-variant);
  font-size: var(--text-sm);
  font-weight: 500;
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease;
}

.toggle-btn:hover {
  background: var(--state-hover);
}

.toggle-btn.active {
  background: var(--md-sys-color-primary-container);
  border-color: transparent;
  color: var(--md-sys-color-on-primary-container);
}

/* ── Form Controls ── */
.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.control-select,
.key-input {
  min-height: var(--input-h-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--md-sys-color-outline);
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
}

.control-select:hover,
.key-input:hover {
  border-color: var(--md-sys-color-on-surface);
}

.control-select:focus,
.key-input:focus {
  outline: 2px solid var(--md-sys-color-primary);
  outline-offset: 2px;
}

.key-input {
  font-family: var(--font-mono);
}

/* ── Buttons ── */
.action-row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.btn-filled,
.btn-tonal,
.btn-outlined {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: var(--radius-md);
  border: none;
  font-family: inherit;
  font-size: var(--text-sm);
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease;
}

.btn-filled {
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
}

.btn-tonal {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.btn-outlined {
  background: transparent;
  border: 1px solid var(--md-sys-color-outline);
  color: var(--md-sys-color-primary);
}

.btn-outlined:hover {
  background: var(--state-hover);
}

.key-form {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding-top: var(--space-2);
}

.key-error {
  margin: 0;
  color: var(--md-sys-color-error);
  font-size: var(--text-sm);
}

/* ── Responsive ── */
@media (max-width: 840px) {
  .settings-grid {
    grid-template-columns: 1fr;
  }

  .key-card {
    grid-column: span 1;
  }
}

@media (max-width: 600px) {
  .hero-surface {
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-4);
  }

  .hero-status {
    align-self: flex-start;
  }

  .theme-row {
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
  }
}
</style>
