<template>
  <div class="settings-page">
    <section class="hero-card">
      <div>
        <div class="eyebrow">{{ t('settings.general') }}</div>
        <h1>{{ t('generalView.heroTitle') }}</h1>
        <p>{{ t('generalView.heroDescription') }}</p>
      </div>
      <div class="hero-status" :class="{ ready: configStore.hasApiKey }">
        {{ configStore.hasApiKey ? t('generalView.keychainReady') : t('generalView.keychainWaiting') }}
      </div>
    </section>

    <section class="settings-grid">
      <article class="panel-card">
        <div class="panel-kicker">{{ t('settings.uiLang') }}</div>
        <h2>{{ t('settings.uiLang') }}</h2>
        <label class="field">
          <span>{{ t('settings.uiLang') }}</span>
          <select v-model="configStore.config.ui_language" @change="onLangChange()">
            <option value="zh">中文</option>
            <option value="en">English</option>
            <option value="ja">日本語</option>
          </select>
        </label>
      </article>

      <article class="panel-card key-card">
        <div class="panel-kicker">{{ t('settings.apiKey') }}</div>
        <h2>{{ t('settings.apiKey') }}</h2>
        <p class="panel-copy">
          {{ t('settings.currentStatus') }}：{{ configStore.hasApiKey ? t('settings.apiKeySet') : t('settings.apiKeyUnset') }}
        </p>

        <div class="action-row">
          <button class="soft-btn" @click="editingKey = !editingKey">{{ t('settings.apiKeyEdit') }}</button>
          <button v-if="configStore.hasApiKey" class="soft-btn" @click="configStore.deleteApiKey()">
            {{ t('settings.apiKeyClear') }}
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
            <button class="primary-btn" @click="saveKey()">{{ t('generalView.saveToKeychain') }}</button>
            <button class="soft-btn" @click="cancelEdit()">{{ t('common.cancel') }}</button>
          </div>
        </div>

        <p v-if="configStore.keyError" class="key-error">{{ configStore.keyError }}</p>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'

import { setLang, type Lang, useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'

const configStore = useConfigStore()
const { t } = useI18n()
const editingKey = ref(false)
const keyDraft = ref('')
const keyInputRef = ref<HTMLInputElement | null>(null)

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

async function saveKey() {
  const key = keyDraft.value.trim()
  if (!key) {
    return
  }

  // Validate format: DashScope keys start with "sk-"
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

.hero-card,
.panel-card {
  border-radius: var(--radius-xl);
  border: 1px solid var(--line);
  background: var(--panel);
  box-shadow: var(--elevation-2);
  backdrop-filter: blur(16px);
}

.hero-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-5);
  padding: var(--space-6);
}

.eyebrow,
.panel-kicker {
  font-size: var(--text-2xs);
  font-weight: 800;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: var(--muted-soft);
}

.hero-card h1,
.panel-card h2 {
  margin: var(--space-1) 0 var(--space-2);
  color: var(--ink);
}

.hero-card p,
.panel-copy {
  margin: 0;
  color: var(--muted);
  line-height: 1.7;
}

.hero-status {
  min-height: var(--btn-h-lg);
  padding: 0 var(--btn-px-lg);
  border-radius: 999px;
  background: rgba(177, 78, 103, 0.08);
  color: var(--rose);
  display: inline-flex;
  align-items: center;
  font-weight: 700;
}

.hero-status.ready {
  background: rgba(91, 118, 82, 0.12);
  color: var(--olive);
}

.settings-grid {
  display: grid;
  grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.2fr);
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-5);
}

.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.field span {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--ink-soft);
}

.field select,
.key-input {
  min-height: var(--input-h-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.88);
  color: var(--ink);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
}

.key-input {
  font-family: var(--font-mono);
}

.action-row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.soft-btn,
.primary-btn {
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.7);
  color: var(--ink-soft);
  cursor: pointer;
  font-size: var(--text-sm);
  font-family: inherit;
}

.primary-btn {
  border-color: transparent;
  background: linear-gradient(135deg, var(--accent), var(--accent-strong));
  color: #fff;
  font-weight: 700;
}

.key-form {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.key-error {
  margin: 0;
  color: var(--rose);
  font-size: var(--text-sm);
}

@media (max-width: 920px) {
  .hero-card,
  .settings-grid {
    grid-template-columns: 1fr;
    flex-direction: column;
    align-items: flex-start;
  }
}
</style>
