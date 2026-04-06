<template>
  <div class="editor-layout">
    <div>
      <div class="preview-panel">
        <div class="preview-header">
          {{ t('style.preview') }}
          <span class="preview-live">● {{ t('style.preview') }}</span>
        </div>

        <div class="preset-row">
          <span class="preset-label">{{ t('style.presets') }}</span>
          <button
            v-for="preset in presets"
            :key="preset.id"
            :data-preset="preset.id"
            class="preset-chip"
            :class="{ active: activePreset === preset.id }"
            @click="applyPreset(preset)"
          >
            {{ preset.label }}
          </button>
        </div>

        <div class="preview-screen">
          <div class="fake-win">App content</div>
          <div class="preview-caption" :style="previewBoxStyle">
            <span class="preview-prev" :style="previewPrevStyle">引擎启动之后不需要等待初始化</span>
            <span class="preview-main" :style="previewMainStyle">Rust 重写之后启动速度快了很多</span>
            <span class="preview-trans" :style="previewTransStyle">Startup speed improved significantly</span>
          </div>
        </div>
      </div>
    </div>

    <div class="settings-panel">
      <section class="settings-section">
        <div class="section-toggle" @click="openSection = openSection === 'text' ? '' : 'text'">
          <span>✦ {{ t('style.text') }}</span>
          <span>{{ openSection === 'text' ? '▴' : '▾' }}</span>
        </div>
        <div v-show="openSection === 'text'" class="section-body">
          <div class="ctrl-row">
            <span class="ctrl-label">字号</span>
            <input v-model.number="style.font_size" type="range" min="0.7" max="2.0" step="0.05" @input="save()" />
            <span class="ctrl-value">{{ style.font_size.toFixed(2) }}rem</span>
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">原文颜色</span>
            <input v-model="style.text_color" type="color" @input="save()" />
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">译文颜色</span>
            <input v-model="style.trans_color" type="color" @input="save()" />
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">上一句淡化</span>
            <input v-model.number="style.prev_opacity" type="range" min="0" max="0.8" step="0.05" @input="save()" />
            <span class="ctrl-value">{{ Math.round(style.prev_opacity * 100) }}%</span>
          </div>
        </div>
      </section>

      <section class="settings-section">
        <div class="section-toggle" @click="openSection = openSection === 'bg' ? '' : 'bg'">
          <span>▣ {{ t('style.bg') }}</span>
          <span>{{ openSection === 'bg' ? '▴' : '▾' }}</span>
        </div>
        <div v-show="openSection === 'bg'" class="section-body">
          <div class="ctrl-row">
            <span class="ctrl-label">背景颜色</span>
            <input v-model="style.bg_color" type="color" @input="save()" />
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">不透明度</span>
            <input v-model.number="style.bg_opacity" type="range" min="0" max="1" step="0.01" @input="save()" />
            <span class="ctrl-value">{{ Math.round(style.bg_opacity * 100) }}%</span>
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">模糊半径</span>
            <input v-model.number="style.blur_radius" type="range" min="0" max="24" @input="save()" />
            <span class="ctrl-value">{{ style.blur_radius }}px</span>
          </div>
          <div class="perf-note" :class="{ visible: style.blur_radius > 0 }">
            ⚠ 模糊效果需要 GPU 合成，低配设备可能影响性能
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">圆角</span>
            <input v-model.number="style.border_radius" type="range" min="0" max="32" @input="save()" />
            <span class="ctrl-value">{{ style.border_radius }}px</span>
          </div>
        </div>
      </section>

      <section class="settings-section">
        <div class="section-toggle" @click="openSection = openSection === 'win' ? '' : 'win'">
          <span>⊞ {{ t('style.window') }}</span>
          <span>{{ openSection === 'win' ? '▴' : '▾' }}</span>
        </div>
        <div v-show="openSection === 'win'" class="section-body">
          <div class="ctrl-row">
            <span class="ctrl-label">最大宽度</span>
            <input v-model.number="style.max_width" type="range" min="300" max="900" step="20" @input="save()" />
            <span class="ctrl-value">{{ style.max_width }}px</span>
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">显示上一句</span>
            <input v-model="style.show_prev" type="checkbox" @change="save()" />
          </div>
          <div class="ctrl-row">
            <span class="ctrl-label">显示译文</span>
            <input v-model="style.show_translation" type="checkbox" @change="save()" />
          </div>
        </div>
      </section>

      <div class="reset-row">
        <button class="btn btn-clay" @click="save()">{{ t('style.save') }}</button>
        <button class="btn btn-ghost" @click="resetToPreset()">{{ t('style.reset') }}</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import type { CaptionStyle } from '../../types'

const configStore = useConfigStore()
const { t } = useI18n()
const style = computed(() => configStore.config.caption_style)
const openSection = ref('text')
const activePreset = ref('dark')

const presets: Array<{ id: string; label: string; style: Partial<CaptionStyle> }> = [
  {
    id: 'minimal',
    label: '简约胶囊',
    style: {
      bg_color: '#FAF9F5',
      bg_opacity: 0.88,
      text_color: '#141413',
      trans_color: '#6A9BCC',
      border_radius: 100,
      blur_radius: 0,
    },
  },
  {
    id: 'bar',
    label: '底部栏',
    style: {
      bg_color: '#FAF9F5',
      bg_opacity: 0.95,
      text_color: '#141413',
      trans_color: '#6A9BCC',
      border_radius: 0,
      blur_radius: 0,
    },
  },
  {
    id: 'dark',
    label: '高对比',
    style: {
      bg_color: '#0f0f0e',
      bg_opacity: 0.82,
      text_color: '#ffffff',
      trans_color: '#b4d2f0',
      border_radius: 8,
      blur_radius: 0,
      show_prev: true,
    },
  },
  {
    id: 'light',
    label: '浅色卡片',
    style: {
      bg_color: '#FAF9F5',
      bg_opacity: 0.95,
      text_color: '#141413',
      trans_color: '#6A9BCC',
      border_radius: 12,
      blur_radius: 0,
    },
  },
]

function applyPreset(preset: (typeof presets)[0]) {
  activePreset.value = preset.id
  Object.assign(configStore.config.caption_style, preset.style)
  void save()
}

function resetToPreset() {
  const preset = presets.find(item => item.id === activePreset.value) ?? presets[2]
  applyPreset(preset)
}

function save() {
  return configStore.save()
}

const previewBoxStyle = computed(() => {
  const bgRgb = hexToRgb(style.value.bg_color)

  return {
    background: `rgba(${bgRgb},${style.value.bg_opacity})`,
    backdropFilter: style.value.blur_radius > 0 ? `blur(${style.value.blur_radius}px)` : undefined,
    borderRadius: `${style.value.border_radius}px`,
    padding: `${style.value.padding_v}px ${style.value.padding_h}px`,
    maxWidth: `${style.value.max_width}px`,
  }
})

const previewMainStyle = computed(() => ({
  fontFamily: style.value.font_family,
  fontSize: `${style.value.font_size}rem`,
  fontWeight: style.value.font_weight,
  color: style.value.text_color,
}))

const previewPrevStyle = computed(() => ({
  ...previewMainStyle.value,
  fontSize: `${style.value.font_size * 0.75}rem`,
  opacity: style.value.show_prev ? style.value.prev_opacity : 0,
}))

const previewTransStyle = computed(() => ({
  fontFamily: style.value.font_family,
  fontSize: `${style.value.font_size * 0.75}rem`,
  color: style.value.trans_color,
  display: style.value.show_translation ? 'block' : 'none',
}))

function hexToRgb(hex: string) {
  const r = Number.parseInt(hex.slice(1, 3), 16)
  const g = Number.parseInt(hex.slice(3, 5), 16)
  const b = Number.parseInt(hex.slice(5, 7), 16)

  return `${r},${g},${b}`
}
</script>

<style scoped>
.editor-layout {
  display: grid;
  grid-template-columns: 1fr 340px;
  gap: 1.25rem;
  align-items: start;
}

.preview-panel {
  border: 1.5px solid var(--border);
  border-radius: 14px;
  overflow: hidden;
  background: var(--ivory2);
}

.preview-header {
  padding: 0.65rem 1rem;
  border-bottom: 1px solid var(--border);
  background: var(--ivory3);
  font-size: 0.65rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--slate3);
  font-weight: 700;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.preview-live {
  color: var(--olive);
  font-size: 0.68rem;
}

.preset-row {
  padding: 0.85rem 1rem;
  border-bottom: 1px solid var(--border);
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
  align-items: center;
}

.preset-label {
  font-size: 0.62rem;
  text-transform: uppercase;
  letter-spacing: 0.07em;
  color: var(--slate3);
  font-weight: 700;
}

.preset-chip {
  padding: 0.28rem 0.75rem;
  border-radius: 20px;
  border: 1.5px solid var(--border);
  background: var(--ivory);
  font-size: 0.75rem;
  color: var(--slate2);
  cursor: pointer;
  transition: all 0.12s;
}

.preset-chip:hover {
  border-color: var(--clay);
  color: var(--clay);
}

.preset-chip.active {
  background: var(--clay);
  border-color: var(--clay);
  color: #fff;
  font-weight: 600;
}

.preview-screen {
  height: 200px;
  background: linear-gradient(145deg, #b8c8da 0%, #a0b4c8 100%);
  position: relative;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  padding: 20px;
}

.fake-win {
  position: absolute;
  top: 16px;
  left: 20px;
  right: 20px;
  bottom: 40px;
  background: rgba(255, 255, 255, 0.15);
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: rgba(255, 255, 255, 0.3);
  font-size: 0.72rem;
}

.preview-caption {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

.preview-prev {
  display: block;
  margin-bottom: 2px;
}

.preview-main {
  display: block;
}

.preview-trans {
  display: block;
  margin-top: 2px;
}

.settings-panel {
  border: 1.5px solid var(--border);
  border-radius: 14px;
  overflow: hidden;
  background: var(--ivory2);
}

.settings-section {
  border-bottom: 1px solid var(--border);
}

.settings-section:last-child {
  border-bottom: none;
}

.section-toggle {
  padding: 0.75rem 1rem;
  font-size: 0.78rem;
  font-weight: 600;
  color: var(--slate2);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: space-between;
  user-select: none;
}

.section-toggle:hover {
  background: rgba(20, 20, 19, 0.03);
}

.section-body {
  padding: 0.25rem 1rem 0.85rem;
  display: flex;
  flex-direction: column;
  gap: 0.7rem;
}

.ctrl-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.ctrl-label {
  font-size: 0.75rem;
  color: var(--slate3);
  width: 80px;
  flex-shrink: 0;
}

.ctrl-value {
  font-size: 0.75rem;
  color: var(--clay);
  width: 52px;
  text-align: right;
  flex-shrink: 0;
}

input[type='range'] {
  flex: 1;
  height: 4px;
  appearance: none;
  background: var(--ivory3);
  border-radius: 2px;
  outline: none;
  cursor: pointer;
}

input[type='range']::-webkit-slider-thumb {
  appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--clay);
  cursor: pointer;
}

.perf-note {
  font-size: 0.7rem;
  color: var(--fig);
  background: rgba(196, 102, 134, 0.08);
  border: 1px solid rgba(196, 102, 134, 0.2);
  border-radius: 6px;
  padding: 0.4rem 0.65rem;
  display: none;
}

.perf-note.visible {
  display: block;
}

.reset-row {
  padding: 0.75rem 1rem;
  border-top: 1px solid var(--border);
  display: flex;
  gap: 0.5rem;
}

.btn {
  border: none;
  cursor: pointer;
  border-radius: 7px;
  font-size: 0.76rem;
  font-weight: 600;
  padding: 0.4rem 0.9rem;
  font-family: inherit;
  transition: all 0.12s;
}

.btn-clay {
  background: var(--clay);
  color: #fff;
}

.btn-ghost {
  background: var(--ivory3);
  color: var(--slate2);
  border: 1px solid var(--border);
}
</style>
