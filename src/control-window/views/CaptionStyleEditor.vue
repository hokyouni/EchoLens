<template>
  <div class="studio-page">
    <section class="preview-card">
      <div class="preview-head">
        <div>
          <div class="eyebrow">{{ t('style.sectionEditor') }}</div>
          <h1>{{ t('style.editor') }}</h1>
        </div>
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

    <section class="studio-grid">
      <article class="panel-card">
        <div class="panel-kicker">{{ t('style.sectionText') }}</div>
        <h2>{{ t('style.text') }}</h2>
        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.fontSize') }}</span>
          <input
            :value="style.font_size"
            type="range"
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
            @input="onColorInput('text_color', $event)"
            @change="persistStyle"
          />
        </div>
        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.translationColor') }}</span>
          <input
            :value="style.trans_color"
            type="color"
            @input="onColorInput('trans_color', $event)"
            @change="persistStyle"
          />
        </div>
        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.previousFade') }}</span>
          <input
            :value="style.prev_opacity"
            type="range"
            min="0"
            max="0.8"
            step="0.05"
            @input="onRangeInput('prev_opacity', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ Math.round(style.prev_opacity * 100) }}%</span>
        </div>
      </article>

      <article class="panel-card">
        <div class="panel-kicker">{{ t('style.sectionSurface') }}</div>
        <h2>{{ t('style.bg') }}</h2>
        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.surfaceColor') }}</span>
          <input
            :value="style.bg_color"
            type="color"
            @input="onColorInput('bg_color', $event)"
            @change="persistStyle"
          />
        </div>
        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.surfaceOpacity') }}</span>
          <input
            :value="style.bg_opacity"
            type="range"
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
            min="0"
            max="24"
            @input="onRangeInput('blur_radius', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ style.blur_radius }}px</span>
        </div>
        <div class="perf-note" :class="{ visible: style.blur_radius > 0 }">
          {{ t('style.blurWarning') }}
        </div>
        <div class="ctrl-row">
          <span class="ctrl-label">{{ t('style.borderRadius') }}</span>
          <input
            :value="style.border_radius"
            type="range"
            min="0"
            max="32"
            @input="onRangeInput('border_radius', $event)"
            @change="persistStyle"
          />
          <span class="ctrl-value">{{ style.border_radius }}px</span>
        </div>
      </article>

      <article class="panel-card">
        <div class="panel-kicker">{{ t('style.sectionWindow') }}</div>
        <h2>{{ t('style.window') }}</h2>
        <label class="field">
          <span>{{ t('style.recentLines') }}</span>
          <select
            :value="style.line_count"
            @change="onLineCountChange"
          >
            <option :value="1">1</option>
            <option :value="2">2</option>
            <option :value="3">3</option>
            <option :value="4">4</option>
          </select>
        </label>
        <div class="toggle-row">
          <span>{{ t('style.showPreviousLine') }}</span>
          <input
            :checked="style.show_prev"
            type="checkbox"
            @change="onToggleChange('show_prev', $event)"
          />
        </div>
        <div class="toggle-row">
          <span>{{ t('style.showTranslation') }}</span>
          <input
            :checked="style.show_translation"
            type="checkbox"
            @change="onToggleChange('show_translation', $event)"
          />
        </div>
        <div class="toggle-row">
          <span>{{ t('style.wrapLongCaption') }}</span>
          <input
            :checked="style.line_break"
            type="checkbox"
            @change="onToggleChange('line_break', $event)"
          />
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

async function onToggleChange(key: ToggleStyleKey, event: Event) {
  const input = event.target as HTMLInputElement
  await previewStyle({ [key]: input.checked } as Partial<CaptionStyle>)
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

.field {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.field span {
  color: var(--ink-soft);
  font-size: var(--text-sm);
}

.field select {
  min-height: var(--input-h-md);
  border-radius: var(--radius-md);
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, 0.88);
  color: var(--ink);
  padding: 0 var(--input-px);
  font-size: var(--text-md);
  font-family: inherit;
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
