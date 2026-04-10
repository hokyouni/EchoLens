<template>
  <div class="studio-page">
    <section class="preview-card">
      <div class="preview-head">
        <div>
          <div class="eyebrow">STYLE</div>
          <h1>{{ t('style.editor') }}</h1>
        </div>
      </div>

      <div class="preview-stage">
        <div class="stage-shell" :style="previewShellStyle">
          <div class="stage-copy" :style="previewCopyStyle">
            <span class="preview-prev" :style="previewPrevStyle">上一句会在这里做轻微淡出</span>
            <span class="preview-main" :style="previewMainStyle">这就是新的浮动字幕窗样式</span>
            <span class="preview-trans" :style="previewTransStyle">A draggable caption overlay appears like this.</span>
          </div>
          <aside class="stage-rail" aria-hidden="true">
            <span>✕</span>
            <span>⚙</span>
            <span>○</span>
            <span>▲</span>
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
          <input v-model.number="style.font_size" type="range" min="1.0" max="4.0" step="0.1" @input="save()" />
          <span class="ctrl-value">{{ style.font_size.toFixed(1) }}rem</span>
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
        <div class="toggle-row">
          <span>显示上一句</span>
          <input v-model="style.show_prev" type="checkbox" @change="save()" />
        </div>
        <div class="toggle-row">
          <span>显示译文</span>
          <input v-model="style.show_translation" type="checkbox" @change="save()" />
        </div>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'

const configStore = useConfigStore()
const { t } = useI18n()
const style = computed(() => configStore.config.caption_style)

function save() {
  return configStore.save()
}

const previewBoxStyle = computed(() => {
  const bgRgb = hexToRgb(style.value.bg_color)

  return {
    background: `rgba(${bgRgb},${style.value.bg_opacity})`,
    backdropFilter: style.value.blur_radius > 0 ? `blur(${style.value.blur_radius}px)` : undefined,
    borderRadius: `${style.value.border_radius}px`,
  }
})

const previewShellStyle = computed(() => ({
  ...previewBoxStyle.value,
  width: 'min(100%, 760px)',
  boxShadow: '0 22px 40px rgba(18, 22, 32, 0.24)',
}))

const previewCopyStyle = computed(() => ({
  padding: `${style.value.padding_v}px calc(${style.value.padding_h}px + 44px) ${style.value.padding_v}px ${style.value.padding_h}px`,
}))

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
  box-shadow: var(--elevation-2);
  backdrop-filter: blur(16px);
}

.preview-card {
  padding: var(--space-5);
}

.preview-head {
  display: flex;
  align-items: flex-start;
  justify-content: flex-start;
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

.preview-stage {
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: calc(var(--radius-xl) - 6px);
  min-height: 280px;
  padding: var(--space-6);
  background:
    radial-gradient(circle at top right, rgba(255, 219, 175, 0.55), transparent 28%),
    linear-gradient(160deg, #c0d0df 0%, #95a8bb 100%);
}

.stage-shell {
  position: relative;
  width: min(100%, 760px);
  border-radius: calc(var(--radius-lg) + 4px);
  overflow: hidden;
}

.stage-copy {
  position: relative;
  text-align: center;
}

.stage-copy::after {
  content: '';
  position: absolute;
  top: 8px;
  bottom: 8px;
  right: 44px;
  width: 1px;
  background: rgba(255, 255, 255, 0.12);
}

.stage-rail {
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  width: 44px;
  display: flex;
  flex-direction: column;
  justify-content: space-evenly;
  align-items: center;
  padding: 6px 0;
  border-left: 1px solid rgba(255, 255, 255, 0.12);
  color: #fff;
  font-size: var(--text-xs);
  font-weight: 700;
  letter-spacing: 0.08em;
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
