<template>
  <div class="settings-page">
    <section class="hero-surface" data-tauri-drag-region>
      <div class="hero-copy">
        <span class="eyebrow">{{ t('settings.general') }}</span>
        <h1 class="hero-title">{{ t('generalView.heroTitle') }}</h1>
        <p class="hero-subtitle">{{ t('generalView.heroDescription') }}</p>
      </div>

      <div class="hero-meta">
        <div class="hero-status" :class="{ ready: configStore.hasApiKey }">
          <M3Icon :name="configStore.hasApiKey ? 'check_circle' : 'key'" :size="18" />
          <span>{{ configStore.hasApiKey ? t('generalView.keychainReady') : t('generalView.keychainWaiting') }}</span>
        </div>

        <div class="window-note">
          <span class="window-note-label">Desktop</span>
          <span class="window-note-value">Material You</span>
        </div>
      </div>
    </section>

    <div class="settings-grid">
      <article class="panel-card panel-card--theme">
        <div class="panel-head">
          <div>
            <span class="panel-kicker">{{ t('settings.theme') || 'Theme' }}</span>
            <h2 class="panel-title">{{ t('settings.theme') || 'Appearance' }}</h2>
          </div>
          <button class="ghost-action" type="button" @click="resetTheme()">
            <M3Icon name="replay" :size="18" />
            <span>{{ t('style.reset') }}</span>
          </button>
        </div>

        <div class="theme-mode-row">
          <button
            v-for="option in modeOptions"
            :key="option.value"
            type="button"
            class="mode-chip"
            :class="{ active: isDark === option.dark }"
            :aria-pressed="isDark === option.dark"
            @click="setMode(option.dark)"
          >
            <M3Icon :name="option.icon" :size="18" />
            <span>{{ option.label }}</span>
          </button>
        </div>

        <div class="theme-section">
          <div class="theme-section-head">
            <span class="theme-label">{{ t('settings.seedColor') || 'Accent color' }}</span>
            <span class="color-value">{{ themeSeed }}</span>
          </div>

          <div class="swatch-grid">
            <button
              v-for="preset in presetSwatches"
              :key="preset.value"
              type="button"
              class="swatch-card"
              :class="{ active: themeSeed === preset.value }"
              :aria-label="preset.label"
              @click="onSeedChange(preset.value)"
            >
              <span class="swatch-art" :style="swatchStyle(preset.value)">
                <span class="swatch-check">
                  <M3Icon v-if="themeSeed === preset.value" name="check_circle" :size="16" />
                </span>
              </span>
              <span class="swatch-name">{{ preset.label }}</span>
            </button>

            <label class="swatch-card swatch-card--custom" :class="{ active: isCustomSeed }">
              <span class="swatch-art swatch-art--custom" :style="swatchStyle(themeSeed)">
                <M3Icon name="add" :size="22" />
              </span>
              <span class="swatch-name">{{ customSwatchLabel }}</span>
              <input
                type="color"
                class="color-picker"
                :value="themeSeed"
                @input="onSeedChange(($event.target as HTMLInputElement).value)"
              />
            </label>
          </div>
        </div>

        <div class="theme-preview" :style="themePreviewStyle">
          <div class="preview-orb" />
          <div class="preview-copy">
            <span class="preview-caption">EchoLens</span>
            <strong class="preview-name">{{ activeSwatchLabel }}</strong>
            <span class="preview-meta">{{ isDark ? (t('settings.dark') || 'On') : (t('settings.light') || 'Off') }}</span>
          </div>
          <div class="preview-toggle" :class="{ active: isDark }">
            <span class="preview-toggle-thumb" />
          </div>
        </div>
      </article>

      <article class="panel-card panel-card--compact panel-card--language">
        <div class="panel-head panel-head--tight">
          <div>
            <span class="panel-kicker">{{ t('settings.uiLang') }}</span>
            <h2 class="panel-title">{{ t('settings.uiLang') }}</h2>
          </div>
        </div>

        <div class="chip-row">
          <button
            v-for="option in languageOptions"
            :key="option.value"
            type="button"
            class="lang-chip"
            :class="{ active: configStore.config.ui_language === option.value }"
            @click="onLangChange(option.value)"
          >
            {{ option.label }}
          </button>
        </div>
      </article>

      <article class="panel-card key-card">
        <div class="panel-head">
          <div>
            <span class="panel-kicker">{{ t('settings.apiKey') }}</span>
            <h2 class="panel-title">{{ t('settings.apiKey') }}</h2>
          </div>
          <p class="panel-copy">
            {{ t('settings.currentStatus') }}：{{ configStore.hasApiKey ? t('settings.apiKeySet') : t('settings.apiKeyUnset') }}
          </p>
        </div>

        <div class="key-status-row">
          <div class="key-status-card" :class="{ ready: configStore.hasApiKey }">
            <M3Icon :name="configStore.hasApiKey ? 'check_circle' : 'key'" :size="18" />
            <span>{{ configStore.hasApiKey ? t('generalView.keychainReady') : t('generalView.keychainWaiting') }}</span>
          </div>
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
import { computed, nextTick, ref, watch } from 'vue'

import { setLang, type Lang, useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import { DEFAULT_THEME_SEED, getThemeState, setThemeSeed, setThemeDark } from '../m3-tokens'
import M3Icon from '../icons/M3Icon.vue'

const configStore = useConfigStore()
const { t } = useI18n()

const editingKey = ref(false)
const keyDraft = ref('')
const keyInputRef = ref<HTMLInputElement | null>(null)

const themeSeed = ref(getThemeState().seed)
const isDark = ref(getThemeState().dark)

const presetSwatches = computed(() => [
  { value: '#c86433', label: 'Terracotta' },
  { value: '#5372b8', label: 'Harbor' },
  { value: '#3f7f6f', label: 'Lagoon' },
  { value: '#62743d', label: 'Moss' },
  { value: '#925471', label: 'Mulberry' },
  { value: '#7a63b7', label: 'Iris' },
])

const languageOptions = [
  { value: 'zh', label: '中文' },
  { value: 'en', label: 'English' },
  { value: 'ja', label: '日本語' },
] as const

const modeOptions = computed(() => [
  { value: 'light', dark: false, icon: 'light_mode', label: t('settings.light') || 'Off' },
  { value: 'dark', dark: true, icon: 'dark_mode', label: t('settings.dark') || 'On' },
])

const isCustomSeed = computed(() => !presetSwatches.value.some(item => item.value === themeSeed.value))

const activeSwatchLabel = computed(() => {
  return presetSwatches.value.find(item => item.value === themeSeed.value)?.label ?? themeSeed.value.toUpperCase()
})

const customSwatchLabel = computed(() => isCustomSeed.value ? 'Custom' : 'Custom +' )

const themePreviewStyle = computed(() => ({
  background: `linear-gradient(135deg, ${withAlpha(themeSeed.value, isDark.value ? 0.42 : 0.18)}, ${withAlpha(themeSeed.value, isDark.value ? 0.2 : 0.08)}), ${isDark.value ? '#1f1a18' : '#f6ede3'}`,
  color: isDark.value ? '#f5ebe5' : '#2f2520',
}))

watch(editingKey, async value => {
  if (value) {
    await nextTick()
    keyInputRef.value?.focus()
  }
})

function swatchStyle(seed: string) {
  return {
    background: `conic-gradient(from 180deg, ${seed}, ${withAlpha(seed, 0.82)}, color-mix(in srgb, ${seed} 44%, #9bb3d1), color-mix(in srgb, ${seed} 56%, #efd5bf), ${seed})`,
  }
}

function onLangChange(lang: Lang) {
  configStore.config.ui_language = lang
  setLang(lang)
  void configStore.save()
}

function onSeedChange(seed: string) {
  themeSeed.value = seed
  setThemeSeed(seed)
}

function setMode(dark: boolean) {
  isDark.value = dark
  setThemeDark(dark)
}

function resetTheme() {
  themeSeed.value = DEFAULT_THEME_SEED
  isDark.value = false
  setThemeSeed(DEFAULT_THEME_SEED)
  setThemeDark(false)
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

function withAlpha(hex: string, alpha: number) {
  const sanitized = hex.replace('#', '')
  if (sanitized.length !== 6) return `rgba(200, 100, 51, ${alpha})`
  const r = Number.parseInt(sanitized.slice(0, 2), 16)
  const g = Number.parseInt(sanitized.slice(2, 4), 16)
  const b = Number.parseInt(sanitized.slice(4, 6), 16)
  return `rgba(${r}, ${g}, ${b}, ${alpha})`
}
</script>

<style scoped>
.settings-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}

.hero-surface {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-5);
  padding: calc(var(--space-6) + 6px) var(--space-6) var(--space-5);
  border-radius: 24px;
  background:
    radial-gradient(circle at top left, color-mix(in srgb, var(--md-sys-color-primary-container) 48%, transparent), transparent 34%),
    linear-gradient(180deg, color-mix(in srgb, var(--panel-strong) 96%, transparent), color-mix(in srgb, var(--panel-strong) 88%, transparent));
  border: 1px solid var(--line);
  box-shadow: var(--elevation-2);
}

.hero-copy {
  max-width: 620px;
}

.hero-meta {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: var(--space-3);
}

.eyebrow,
.panel-kicker,
.preview-caption,
.window-note-label {
  display: block;
  font-size: var(--text-2xs);
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--md-sys-color-on-surface-variant);
}

.hero-title,
.panel-title {
  margin: 0;
  font-size: clamp(28px, 3vw, 34px);
  line-height: 1.05;
  font-weight: 700;
  color: var(--md-sys-color-on-surface);
}

.hero-subtitle,
.panel-copy {
  margin: var(--space-2) 0 0;
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
  line-height: 1.7;
}

.hero-status,
.window-note,
.key-status-card {
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
  min-height: 42px;
  padding: 0 16px;
  border-radius: 999px;
  backdrop-filter: blur(14px);
  font-weight: 700;
  font-size: var(--text-sm);
}

.hero-status,
.key-status-card {
  background: color-mix(in srgb, var(--md-sys-color-error-container) 88%, transparent);
  color: var(--md-sys-color-on-error-container);
}

.hero-status.ready,
.key-status-card.ready {
  background: color-mix(in srgb, var(--md-sys-color-primary-container) 82%, white);
  color: var(--md-sys-color-primary);
}

.window-note {
  background: color-mix(in srgb, var(--md-sys-color-surface) 92%, transparent);
  border: 1px solid var(--line);
  color: var(--md-sys-color-on-surface);
}

.window-note-value {
  font-weight: 800;
}

.settings-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.28fr) minmax(300px, 0.72fr);
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  padding: 22px;
  border-radius: 22px;
  background: var(--panel-strong);
  border: 1px solid var(--line);
  box-shadow: var(--elevation-1);
}

.panel-card--theme {
  grid-row: span 2;
}

.panel-card--compact {
  min-height: 0;
}

.panel-card--language {
  gap: var(--space-3);
}

.panel-head,
.theme-section-head,
.key-status-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.panel-head--tight {
  align-items: flex-start;
}

.ghost-action,
.mode-chip,
.lang-chip,
.btn-filled,
.btn-tonal,
.btn-outlined {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-1);
  min-height: 40px;
  padding: 0 16px;
  border-radius: 14px;
  font-family: inherit;
  font-size: var(--text-sm);
  font-weight: 700;
  cursor: pointer;
  transition: transform 0.16s ease, background 0.16s ease, border-color 0.16s ease, box-shadow 0.16s ease;
}

.ghost-action {
  border: 1px solid var(--line-strong);
  background: rgba(255, 255, 255, 0.5);
  color: var(--md-sys-color-on-surface-variant);
}

.ghost-action:hover,
.mode-chip:hover,
.lang-chip:hover,
.btn-tonal:hover,
.btn-outlined:hover {
  transform: translateY(-1px);
}

.theme-mode-row,
.chip-row {
  display: grid;
  gap: var(--space-2);
}

.theme-mode-row {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.chip-row {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

.mode-chip,
.lang-chip {
  border: 1px solid var(--line-strong);
  background: rgba(255, 255, 255, 0.5);
  color: var(--md-sys-color-on-surface-variant);
}

.mode-chip.active,
.lang-chip.active {
  background: linear-gradient(135deg, color-mix(in srgb, var(--md-sys-color-primary-container) 86%, white), color-mix(in srgb, var(--md-sys-color-secondary-container) 74%, white));
  border-color: transparent;
  color: var(--md-sys-color-primary);
  box-shadow: var(--elevation-1);
}

.theme-section {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.theme-label,
.color-value,
.swatch-name {
  font-size: var(--text-sm);
}

.color-value {
  font-family: var(--font-mono);
  color: var(--md-sys-color-on-surface-variant);
}

.swatch-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: var(--space-2);
}

.swatch-card {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px;
  border-radius: 16px;
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.56);
  cursor: pointer;
  transition: transform 0.18s ease, border-color 0.18s ease, box-shadow 0.18s ease;
}

.swatch-card:hover {
  transform: translateY(-2px);
  box-shadow: var(--elevation-1);
}

.swatch-card.active {
  border-color: color-mix(in srgb, var(--md-sys-color-primary) 38%, transparent);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--md-sys-color-primary) 42%, transparent), var(--elevation-1);
}

.swatch-card--custom {
  overflow: hidden;
}

.swatch-art {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  aspect-ratio: 1;
  border-radius: 14px;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.3);
}

.swatch-art::before {
  content: '';
  position: absolute;
  inset: 10px;
  border-radius: 999px 999px 999px 10px;
  background: rgba(255, 255, 255, 0.26);
  mix-blend-mode: screen;
}

.swatch-art--custom {
  color: white;
}

.swatch-check {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.72);
  color: #4b2f1b;
}

.color-picker {
  position: absolute;
  inset: 0;
  opacity: 0;
  cursor: pointer;
}

.theme-preview {
  position: relative;
  display: flex;
  align-items: center;
  gap: var(--space-3);
  min-height: 104px;
  padding: var(--space-4);
  border-radius: 18px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.16);
}

.preview-orb {
  width: 58px;
  height: 58px;
  border-radius: 24px;
  background: radial-gradient(circle at 30% 30%, rgba(255, 255, 255, 0.72), rgba(255, 255, 255, 0.16) 46%, transparent 60%);
  backdrop-filter: blur(6px);
  border: 1px solid rgba(255, 255, 255, 0.26);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.42);
}

.preview-copy {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
}

.preview-name {
  font-size: 20px;
  line-height: 1.1;
}

.preview-meta {
  font-size: var(--text-sm);
  opacity: 0.8;
}

.preview-toggle {
  position: relative;
  width: 56px;
  height: 32px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.24);
  border: 1px solid rgba(255, 255, 255, 0.22);
}

.preview-toggle.active {
  background: rgba(255, 255, 255, 0.4);
}

.preview-toggle-thumb {
  position: absolute;
  top: 4px;
  left: 4px;
  width: 24px;
  height: 24px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.92);
  transition: transform 0.18s ease;
}

.preview-toggle.active .preview-toggle-thumb {
  transform: translateX(24px);
}

.control-select,
.key-input {
  min-height: var(--input-h-md);
  border-radius: 14px;
  border: 1px solid var(--line-strong);
  background: rgba(255, 255, 255, 0.72);
  color: var(--md-sys-color-on-surface);
  padding: 0 14px;
  font-size: var(--text-md);
  font-family: inherit;
}

.key-input {
  font-family: var(--font-mono);
}

.control-select:focus,
.key-input:focus {
  outline: 2px solid color-mix(in srgb, var(--md-sys-color-primary) 32%, transparent);
  outline-offset: 1px;
}

.key-status-row {
  align-items: stretch;
}

.action-row,
.key-form {
  display: flex;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.key-form {
  flex-direction: column;
}

.btn-filled {
  border: none;
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
  box-shadow: 0 12px 24px rgba(183, 79, 88, 0.22);
}

.btn-tonal {
  border: none;
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.btn-outlined {
  background: rgba(255, 255, 255, 0.5);
  border: 1px solid var(--line-strong);
  color: var(--md-sys-color-primary);
}

.key-card {
  grid-column: span 2;
}

.key-error {
  margin: 0;
  color: var(--md-sys-color-error);
  font-size: var(--text-sm);
}

@media (max-width: 960px) {
  .settings-grid {
    grid-template-columns: 1fr;
  }

  .panel-card--theme,
  .key-card {
    grid-column: span 1;
    grid-row: auto;
  }
}

@media (max-width: 720px) {
  .hero-surface,
  .panel-head,
  .theme-section-head,
  .key-status-row {
    flex-direction: column;
    align-items: flex-start;
  }

  .hero-meta {
    width: 100%;
    align-items: flex-start;
  }

  .theme-mode-row,
  .swatch-grid,
  .chip-row {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 520px) {
  .swatch-grid,
  .chip-row {
    grid-template-columns: 1fr 1fr;
  }

  .theme-preview {
    align-items: flex-start;
    flex-wrap: wrap;
  }
}
</style>
