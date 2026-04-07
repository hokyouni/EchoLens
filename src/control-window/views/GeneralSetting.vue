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
  gap: var(--space-2);
}

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--ivory2);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  padding: var(--space-3) var(--space-4);
}

.setting-label {
  font-size: var(--text-md);
  color: var(--slate2);
  font-weight: 500;
}

.setting-select {
  background: transparent;
  border: none;
  color: var(--slate2);
  font-size: var(--text-md);
  outline: none;
  cursor: pointer;
  font-family: inherit;
}

.key-area {
  display: flex;
  gap: var(--space-2);
  align-items: center;
}

.key-status {
  font-size: var(--text-sm);
  color: var(--slate3);
}

.key-input-row {
  display: flex;
  gap: var(--space-2);
}

.key-input {
  flex: 1;
  border: 1.5px solid var(--border);
  border-radius: var(--radius-sm);
  height: var(--input-h-md);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  background: var(--ivory);
  color: var(--slate);
  outline: none;
  font-family: monospace;
}

.key-input:focus {
  border-color: var(--clay);
}

.btn-ghost {
  display: inline-flex;
  align-items: center;
  background: var(--ivory3);
  color: var(--slate2);
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  height: var(--btn-h-sm);
  padding: 0 var(--btn-px-sm);
  font-size: var(--text-sm);
  cursor: pointer;
  font-family: inherit;
}

.btn-clay {
  display: inline-flex;
  align-items: center;
  background: var(--clay);
  color: #fff;
  border: none;
  border-radius: var(--radius-sm);
  height: var(--btn-h-sm);
  padding: 0 var(--btn-px-sm);
  font-size: var(--text-sm);
  cursor: pointer;
  font-family: inherit;
}

.key-error {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--fig);
  padding: var(--space-1) var(--space-2);
}
</style>
