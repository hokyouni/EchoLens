<template>
  <div class="studio-page">
    <!-- Preview Card -->
    <section class="preview-surface">
      <div class="preview-header">
        <span class="eyebrow">{{ t('style.sectionEditor') }}</span>
        <h1 class="preview-title">{{ t('style.editor') }}</h1>
      </div>

      <div class="preview-stage">
        <div class="stage-shell" :style="previewShellStyle">
          <div class="stage-copy" :style="previewCopyStyle">
            <article
              v-for="(entry, index) in previewEntries"
              :key="entry.id"
              class="preview-entry"
              :class="{ 'preview-entry-history': index < previewEntries.length - 1 }"
            >
              <span
                class="preview-line"
                :class="{ 'preview-line-nowrap': !style.line_break }"
                :style="index < previewEntries.length - 1 ? previewPrevStyle : previewMainStyle"
              >
                <span class="preview-line-inner">{{ entry.text }}</span>
              </span>
              <span
                v-if="style.show_translation"
                class="preview-line preview-line-translation"
                :class="{ 'preview-line-nowrap': !style.line_break }"
                :style="index < previewEntries.length - 1 ? previewPrevTransStyle : previewTransStyle"
              >
                <span class="preview-line-inner">{{ entry.translation }}</span>
              </span>
            </article>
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

    <!-- Controls Grid -->
    <section class="controls-grid">
      <!-- Text Controls -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('style.sectionText') }}</span>
        <h2 class="panel-title">{{ t('style.text') }}</h2>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.fontSize') }}</span>
          <input
            :value="style.font_size"
            type="range"
            class="range-input"
            min="1.0"
            max="4.0"
            step="0.1"
            @input="onRangeInput('font_size', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ style.font_size.toFixed(1) }}rem</span>
        </div>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.sourceColor') }}</span>
          <input
            :value="style.text_color"
            type="color"
            class="color-input"
            @input="onColorInput('text_color', $event)"
            @change="persistStyle"
          />
        </div>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.translationColor') }}</span>
          <input
            :value="style.trans_color"
            type="color"
            class="color-input"
            @input="onColorInput('trans_color', $event)"
            @change="persistStyle"
          />
        </div>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.previousFade') }}</span>
          <input
            :value="style.prev_opacity"
            type="range"
            class="range-input"
            min="0"
            max="0.8"
            step="0.05"
            @input="onRangeInput('prev_opacity', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ Math.round(style.prev_opacity * 100) }}%</span>
        </div>
      </article>

      <!-- Surface Controls -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('style.sectionSurface') }}</span>
        <h2 class="panel-title">{{ t('style.bg') }}</h2>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.surfaceColor') }}</span>
          <input
            :value="style.bg_color"
            type="color"
            class="color-input"
            @input="onColorInput('bg_color', $event)"
            @change="persistStyle"
          />
        </div>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.surfaceOpacity') }}</span>
          <input
            :value="style.bg_opacity"
            type="range"
            class="range-input"
            min="0"
            max="1"
            step="0.01"
            @input="onRangeInput('bg_opacity', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ Math.round(style.bg_opacity * 100) }}%</span>
        </div>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.blurRadius') }}</span>
          <input
            :value="style.blur_radius"
            type="range"
            class="range-input"
            min="0"
            max="24"
            @input="onRangeInput('blur_radius', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ style.blur_radius }}px</span>
        </div>

        <div v-if="style.blur_radius > 0" class="perf-note">
          {{ t('style.blurWarning') }}
        </div>

        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.borderRadius') }}</span>
          <input
            :value="style.border_radius"
            type="range"
            class="range-input"
            min="0"
            max="32"
            @input="onRangeInput('border_radius', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ style.border_radius }}px</span>
        </div>
      </article>

      <!-- Window Controls -->
      <article class="panel-card">
        <span class="panel-kicker">{{ t('style.sectionWindow') }}</span>
        <h2 class="panel-title">{{ t('style.window') }}</h2>

        <div class="field">
          <label class="field-label">{{ t('style.recentLines') }}</label>
          <select :value="style.line_count" class="control-select" @change="onLineCountChange">
            <option :value="1">1</option>
            <option :value="2">2</option>
            <option :value="3">3</option>
            <option :value="4">4</option>
          </select>
        </div>

        <div class="toggle-row">
          <span class="toggle-label">{{ t('style.showPreviousLine') }}</span>
          <button
            class="toggle-switch"
            :class="{ active: style.show_prev }"
            :aria-pressed="style.show_prev"
            @click="onToggleChange('show_prev')"
          >
            <span class="toggle-thumb" />
          </button>
        </div>

        <div class="toggle-row">
          <span class="toggle-label">{{ t('style.showTranslation') }}</span>
          <button
            class="toggle-switch"
            :class="{ active: style.show_translation }"
            :aria-pressed="style.show_translation"
            @click="onToggleChange('show_translation')"
          >
            <span class="toggle-thumb" />
          </button>
        </div>

        <div class="toggle-row">
          <span class="toggle-label">{{ t('style.wrapLongCaption') }}</span>
          <button
            class="toggle-switch"
            :class="{ active: style.line_break }"
            :aria-pressed="style.line_break"
            @click="onToggleChange('line_break')"
          >
            <span class="toggle-thumb" />
          </button>
        </div>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

import { useI18n } from '../../i18n'
import { useConfigStore } from '../../stores/config'
import type { CaptionStyle } from '../../types'

const configStore = useConfigStore()
const { t } = useI18n()
const style = computed(() => configStore.config.caption_style)

type NumericStyleKey =
  | 'font_size'
  | 'prev_opacity'
  | 'bg_opacity'
  | 'blur_radius'
  | 'border_radius'

type ColorStyleKey = 'text_color' | 'trans_color' | 'bg_color'
type ToggleStyleKey = 'show_prev' | 'show_translation' | 'line_break'

function previewStyle(stylePatch: Partial<CaptionStyle>) {
  return configStore.updateCaptionStyle(stylePatch)
}

function persistStyle() {
  return configStore.save()
}

function onRangeInput(key: NumericStyleKey, event: Event) {
  const input = event.target as HTMLInputElement
  return previewStyle({ [key]: Number(input.value) } as Partial<CaptionStyle>)
}

function onColorInput(key: ColorStyleKey, event: Event) {
  const input = event.target as HTMLInputElement
  return previewStyle({ [key]: input.value } as Partial<CaptionStyle>)
}

async function onLineCountChange(event: Event) {
  const select = event.target as HTMLSelectElement
  await previewStyle({ line_count: Number(select.value) })
  await persistStyle()
}

async function onToggleChange(key: ToggleStyleKey) {
  const currentValue = style.value[key]
  await previewStyle({ [key]: !currentValue } as Partial<CaptionStyle>)
  await persistStyle()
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
}))

const previewPrevTransStyle = computed(() => ({
  ...previewTransStyle.value,
  opacity: style.value.show_prev ? style.value.prev_opacity : 0,
}))

const previewEntries = computed(() => {
  const samples = [
    {
      id: 1,
      text: t('style.sourcePreviewPrevious'),
      translation: t('style.translationPreviewPrevious'),
    },
    {
      id: 2,
      text: t('style.sourcePreviewCurrent'),
      translation: t('style.translationPreviewCurrent'),
    },
    {
      id: 3,
      text: t('style.sourcePreviewWrapOff'),
      translation: t('style.translationPreviewWrapOff'),
    },
    {
      id: 4,
      text: t('style.sourcePreviewRecentLines'),
      translation: t('style.translationPreviewRecentLines'),
    },
  ]
  const requested = Number.isFinite(style.value.line_count)
    ? Math.round(style.value.line_count)
    : 2
  const visibleCount = style.value.show_prev
    ? Math.min(4, Math.max(1, requested))
    : 1

  return samples.slice(-visibleCount)
})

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

/* ── Preview Surface ── */
.preview-surface {
  padding: var(--space-5);
  border-radius: var(--radius-xl);
  background: var(--md-sys-color-surface-container);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.preview-header {
  margin-bottom: var(--space-5);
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

.preview-title,
.panel-title {
  margin: 0;
  font-size: var(--text-xl);
  font-weight: 600;
  color: var(--md-sys-color-on-surface);
}

.preview-stage {
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: var(--radius-lg);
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

.preview-entry {
  display: flex;
  flex-direction: column;
  gap: 2px;
  text-align: center;
}

.preview-entry + .preview-entry {
  margin-top: 8px;
}

.preview-line {
  display: block;
  line-height: 1.45;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}

.preview-line-translation {
  line-height: 1.4;
}

.preview-line-nowrap {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  overflow-wrap: normal;
  direction: rtl;
  text-align: left;
}

.preview-line-inner {
  display: inline;
}

.preview-line-nowrap > .preview-line-inner {
  display: inline-block;
  max-width: 100%;
  direction: ltr;
}

/* ── Controls Grid ── */
.controls-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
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

/* ── Range & Color Controls ── */
.ctrl-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.ctrl-label {
  min-width: 82px;
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface-variant);
}

.ctrl-value {
  min-width: 64px;
  text-align: right;
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--md-sys-color-primary);
}

.range-input {
  flex: 1;
  accent-color: var(--md-sys-color-primary);
}

.color-input {
  width: 40px;
  height: 40px;
  border: none;
  border-radius: var(--radius-md);
  cursor: pointer;
  background: transparent;
  padding: 0;
}

.color-input::-webkit-color-swatch-wrapper {
  padding: 0;
}

.color-input::-webkit-color-swatch {
  border: 2px solid var(--md-sys-color-outline-variant);
  border-radius: var(--radius-md);
}

/* ── Toggle Switch ── */
.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.toggle-label {
  font-size: var(--text-sm);
  color: var(--md-sys-color-on-surface);
}

.toggle-switch {
  position: relative;
  width: 52px;
  height: 32px;
  border: none;
  border-radius: 999px;
  background: var(--md-sys-color-surface-variant);
  cursor: pointer;
  transition: background 0.2s ease;
}

.toggle-switch:hover {
  background: color-mix(in srgb, var(--md-sys-color-surface-variant) 90%, var(--md-sys-color-on-surface));
}

.toggle-switch.active {
  background: var(--md-sys-color-primary);
}

.toggle-thumb {
  position: absolute;
  top: 4px;
  left: 4px;
  width: 24px;
  height: 24px;
  border-radius: 999px;
  background: var(--md-sys-color-outline);
  transition: transform 0.2s ease, background 0.2s ease;
}

.toggle-switch.active .toggle-thumb {
  transform: translateX(20px);
  background: var(--md-sys-color-on-primary);
}

/* ── Form Controls ── */
.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.field-label {
  font-size: var(--text-sm);
  font-weight: 500;
  color: var(--md-sys-color-on-surface-variant);
}

.control-select {
  min-height: var(--input-h-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--md-sys-color-outline);
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
  cursor: pointer;
}

.control-select:hover {
  border-color: var(--md-sys-color-on-surface);
}

.control-select:focus {
  outline: 2px solid var(--md-sys-color-primary);
  outline-offset: 2px;
}

/* ── Perf Note ── */
.perf-note {
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  background: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
  font-size: var(--text-xs);
  line-height: 1.6;
}

/* ── Responsive ── */
@media (max-width: 1080px) {
  .controls-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 720px) {
  .controls-grid {
    grid-template-columns: 1fr;
  }

  .ctrl-row {
    flex-wrap: wrap;
  }

  .ctrl-label {
    width: 100%;
  }
}
</style>
