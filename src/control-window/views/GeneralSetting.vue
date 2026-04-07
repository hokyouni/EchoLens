<template>
  <div class="settings-list">
    <div class="setting-row">
      <div class="setting-label">{{ t('settings.uiLang') }}</div>
      <select v-model="configStore.config.ui_language" class="setting-select" @change="onLangChange()">
        <option value="zh">中文</option>
        <option value="en">English</option>
        <option value="ja">日本語</option>
      </select>
    </div>

    <div class="setting-row">
      <div class="setting-label">{{ t('settings.apiKey') }}</div>
      <div class="key-area">
        <span class="key-status">{{ configStore.hasApiKey ? t('settings.apiKeySet') : t('settings.apiKeyUnset') }}</span>
        <button class="btn-ghost" @click="editingKey = !editingKey">{{ t('settings.apiKeyEdit') }}</button>
        <button v-if="configStore.hasApiKey" class="btn-ghost" @click="configStore.deleteApiKey()">
          {{ t('settings.apiKeyClear') }}
        </button>
      </div>
    </div>

    <div v-if="editingKey" class="key-input-row">
      <input
        ref="keyInputRef"
        v-model="keyDraft"
        type="password"
        class="key-input"
        placeholder="sk-..."
        @keydown.enter="saveKey()"
      />
      <button class="btn-clay" @click="saveKey()">保存</button>
      <button class="btn-ghost" @click="cancelEdit()">取消</button>
    </div>

    <p v-if="configStore.keyError" class="key-error">{{ configStore.keyError }}</p>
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
  if (!keyDraft.value.trim()) return

  await configStore.setApiKey(keyDraft.value.trim())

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
.settings-list {
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: 9px;
  padding: 0.65rem 0.9rem;
}

.setting-label {
  font-size: 0.78rem;
  color: var(--slate2);
  font-weight: 500;
}

.setting-select {
  background: transparent;
  border: none;
  color: var(--slate2);
  font-size: 0.8rem;
  outline: none;
  cursor: pointer;
  font-family: inherit;
}

.key-area {
  display: flex;
  gap: 0.5rem;
  align-items: center;
}

.key-status {
  font-size: 0.75rem;
  color: var(--slate3);
}

.key-input-row {
  display: flex;
  gap: 0.5rem;
}

.key-input {
  flex: 1;
  border: 1.5px solid var(--border);
  border-radius: 7px;
  padding: 0.4rem 0.75rem;
  font-size: 0.8rem;
  background: var(--ivory);
  color: var(--slate);
  outline: none;
  font-family: monospace;
}

.key-input:focus {
  border-color: var(--clay);
}

.btn-ghost {
  background: var(--ivory3);
  color: var(--slate2);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 0.28rem 0.65rem;
  font-size: 0.75rem;
  cursor: pointer;
  font-family: inherit;
}

.btn-clay {
  background: var(--clay);
  color: #fff;
  border: none;
  border-radius: 6px;
  padding: 0.28rem 0.65rem;
  font-size: 0.75rem;
  cursor: pointer;
  font-family: inherit;
}

.key-error {
  margin: 0;
  font-size: 0.75rem;
  color: var(--fig);
  padding: 0.3rem 0.5rem;
}
</style>
