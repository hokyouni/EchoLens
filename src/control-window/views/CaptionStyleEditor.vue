<template>
  <div class="studio-page">
    <section class="preview-card">
      <div class="preview-head">
        <div>
          <div class="eyebrow">STYLE</div>
          <h1>{{ t('style.editor') }}</h1>
        </div>
        <div class="preset-row">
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
      </div>

      <div class="preview-stage">
        <div class="stage-app">Background content</div>
        <div class="stage-overlay">
          <div class="stage-copy" :style="previewBoxStyle">
            <span class="preview-prev" :style="previewPrevStyle">上一句会在这里做轻微淡出</span>
            <span class="preview-main" :style="previewMainStyle">这就是新的浮动字幕窗样式</span>
            <span class="preview-trans" :style="previewTransStyle">A draggable caption overlay appears like this.</span>
          </div>
          <aside class="stage-rail">
            <span>顶</span>
            <span>设</span>
            <span>隐</span>
            <span class="stage-grip">⋮⋮</span>
          </aside>
        </div>
      </div>
    </section>

    <section class="studio-grid">
      <article class="panel-card">
        <div class="panel-kicker">TEXT</div>
        <h2>{{ t('style.text') }}</h2>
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
      </article>

      <article class="panel-card">
        <div class="panel-kicker">SURFACE</div>
        <h2>{{ t('style.bg') }}</h2>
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
          模糊效果会增加 GPU 合成压力，低配设备建议保持为 0。
        </div>
        <div class="ctrl-row">
          <span class="ctrl-label">圆角</span>
          <input v-model.number="style.border_radius" type="range" min="0" max="32" @input="save()" />
          <span class="ctrl-value">{{ style.border_radius }}px</span>
        </div>
      </article>

      <article class="panel-card">
        <div class="panel-kicker">WINDOW</div>
        <h2>{{ t('style.window') }}</h2>
        <div class="ctrl-row">
          <span class="ctrl-label">最大宽度</span>
          <input v-model.number="style.max_width" type="range" min="300" max="1100" step="20" @input="save()" />
          <span class="ctrl-value">{{ style.max_width }}px</span>
        </div>
        <div class="toggle-row">
          <span>显示上一句</span>
          <input v-model="style.show_prev" type="checkbox" @change="save()" />
        </div>
        <div class="toggle-row">
          <span>显示译文</span>
          <input v-model="style.show_translation" type="checkbox" @change="save()" />
        </div>
        <div class="toggle-stack">
          <span class="ctrl-label">窗口位置</span>
          <div class="position-row">
            <button class="position-chip" :class="{ active: style.position.type === 'floating' }" @click="setWindowMode('floating')">
              浮动
            </button>
            <button class="position-chip" :class="{ active: style.position.type === 'bottom_dock' }" @click="setWindowMode('bottom_dock')">
              底部停靠
            </button>
            <button class="position-chip" :class="{ active: style.position.type === 'top_dock' }" @click="setWindowMode('top_dock')">
              顶部停靠
            </button>
          </div>
        </div>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import type { CaptionPosition, CaptionStyle } from '../../types'

const configStore = useConfigStore()
const { t } = useI18n()
const style = computed(() => configStore.config.caption_style)
const activePreset = ref('dark')

const presets: Array<{ id: string; label: string; style: Partial<CaptionStyle> }> = [
  {
    id: 'minimal',
    label: '简约胶囊',
    style: {
      bg_color: '#F8F3EA',
      bg_opacity: 0.92,
      text_color: '#15120f',
      trans_color: '#4972a4',
      border_radius: 24,
      blur_radius: 0,
      show_prev: false,
    },
  },
  {
    id: 'bar',
    label: '底部栏',
    style: {
      bg_color: '#1E1A17',
      bg_opacity: 0.88,
      text_color: '#ffffff',
      trans_color: '#a9c7ea',
      border_radius: 0,
      blur_radius: 4,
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
      border_radius: 14,
      blur_radius: 0,
      show_prev: true,
    },
  },
  {
    id: 'light',
    label: '浅色卡片',
    style: {
      bg_color: '#FFF8EE',
      bg_opacity: 0.94,
      text_color: '#171411',
      trans_color: '#4672a7',
      border_radius: 18,
      blur_radius: 0,
    },
  },
]

function applyPreset(preset: (typeof presets)[0]) {
  activePreset.value = preset.id
  Object.assign(configStore.config.caption_style, preset.style)
  void save()
}

function save() {
  return configStore.save()
}

function setWindowMode(type: CaptionPosition['type']) {
  configStore.config.caption_style.position = type === 'floating'
    ? { type: 'floating', x: 0, y: 0 }
    : { type }
  void save()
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
.studio-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

.preview-card,
.panel-card {
  border-radius: var(--radius-xl);
  border: 1px solid var(--line);
  background: var(--panel);
  box-shadow: var(--shadow-lg);
  backdrop-filter: blur(16px);
}

.preview-card {
  padding: var(--space-5);
}

.preview-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
  margin-bottom: var(--space-5);
}

.eyebrow,
.panel-kicker {
  font-size: var(--text-2xs);
  font-weight: 800;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: var(--muted-soft);
}

.preview-head h1,
.panel-card h2 {
  margin: var(--space-1) 0 0;
  color: var(--ink);
}

.preset-row,
.position-row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.preset-chip,
.position-chip {
  min-height: var(--btn-h-md);
  padding: 0 var(--btn-px-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.76);
  color: var(--ink-soft);
  cursor: pointer;
  font-size: var(--text-sm);
  font-family: inherit;
}

.preset-chip.active,
.position-chip.active {
  background: linear-gradient(135deg, var(--accent), var(--accent-strong));
  border-color: transparent;
  color: #fff;
  font-weight: 700;
}

.preview-stage {
  position: relative;
  overflow: hidden;
  border-radius: calc(var(--radius-xl) - 6px);
  min-height: 280px;
  padding: var(--space-6);
  background:
    radial-gradient(circle at top right, rgba(255, 219, 175, 0.55), transparent 28%),
    linear-gradient(160deg, #c0d0df 0%, #95a8bb 100%);
}

.stage-app {
  position: absolute;
  inset: var(--space-5);
  border-radius: var(--radius-lg);
  background: rgba(255, 255, 255, 0.18);
  border: 1px solid rgba(255, 255, 255, 0.2);
  display: flex;
  align-items: center;
  justify-content: center;
  color: rgba(255, 255, 255, 0.36);
  font-size: var(--text-lg);
}

.stage-overlay {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 42px;
  width: min(100%, 760px);
  margin: auto;
  margin-top: 72px;
  border-radius: calc(var(--radius-lg) + 4px);
  overflow: hidden;
  box-shadow: 0 22px 40px rgba(18, 22, 32, 0.24);
}

.stage-copy {
  text-align: center;
}

.stage-rail {
  display: flex;
  flex-direction: column;
  justify-content: flex-start;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-3) 0;
  background: rgba(19, 19, 18, 0.14);
  color: #fff;
  font-size: var(--text-xs);
  font-weight: 700;
  letter-spacing: 0.08em;
}

.stage-grip {
  margin-top: auto;
  opacity: 0.8;
}

.preview-prev,
.preview-main,
.preview-trans {
  display: block;
}

.preview-prev {
  margin-bottom: 2px;
}

.preview-trans {
  margin-top: 2px;
}

.studio-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--space-4);
}

.panel-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-5);
}

.ctrl-row,
.toggle-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.ctrl-label {
  min-width: 82px;
  color: var(--ink-soft);
  font-size: var(--text-sm);
}

.ctrl-value {
  min-width: 64px;
  text-align: right;
  color: var(--accent-strong);
  font-size: var(--text-sm);
}

.ctrl-row input[type='range'] {
  flex: 1;
}

.toggle-row {
  justify-content: space-between;
}

.toggle-stack {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.perf-note {
  display: none;
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  background: rgba(177, 78, 103, 0.08);
  border: 1px solid rgba(177, 78, 103, 0.18);
  color: var(--rose);
  font-size: var(--text-xs);
  line-height: 1.6;
}

.perf-note.visible {
  display: block;
}

@media (max-width: 1080px) {
  .preview-head,
  .studio-grid {
    grid-template-columns: 1fr;
    flex-direction: column;
    align-items: flex-start;
  }
}
</style>
