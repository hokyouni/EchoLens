export type AudioSource = 'system_output' | 'microphone'
export type MacOsAudioBackend = 'screen_capture_kit' | 'black_hole'
export type EngineStatus = 'stopped' | 'starting' | 'running' | 'stopping'
export type OverlayReason = 'user' | 'engine_start' | 'engine_stop'

export interface CaptionItem {
  sentence_id: number
  text: string
  translation: string
  begin_time: number
  end_time: number
  sentence_end: boolean
}

export type CaptionPosition = { type: 'floating'; x: number; y: number }

export interface CaptionStyle {
  font_family: string
  font_size: number
  font_weight: number
  text_color: string
  trans_color: string
  prev_opacity: number
  bg_color: string
  bg_opacity: number
  blur_radius: number
  border_radius: number
  padding_h: number
  padding_v: number
  position: CaptionPosition
  line_count: number
  active_source_rows: number
  active_translation_rows: number
  line_break: boolean
  show_prev: boolean
  show_translation: boolean
}

export interface AppConfig {
  audio_source: AudioSource
  macos_audio_backend: MacOsAudioBackend
  source_language: string | null
  translation_enabled: boolean
  target_language: string
  caption_style: CaptionStyle
  ui_language: string
  chunk_ms: number
  vad_enabled: boolean
  max_end_silence_ms: number
}

export interface OverlayBounds {
  x: number
  y: number
  width: number
  height: number
}

export interface OverlayEvent {
  action: string
  ts: number
  error: string | null
}

export interface OverlayState {
  visible: boolean
  manual_hidden_this_run: boolean
  click_through: boolean
  always_on_top: boolean
  visible_on_all_workspaces_requested: boolean
  fullscreen_assist_active: boolean
  engine_starting: boolean
  engine_running: boolean
  caption_bounds: OverlayBounds | null
  caption_rail_bounds: OverlayBounds | null
  last_action: string | null
  last_error: string | null
}

export type SentencePhase = 'streaming' | 'complete' | 'fading' | 'expired' | 'stale'

export interface AdaptiveProfile {
  minRenderIntervalMs: number
  volatileOpacity: number
  baseHoldMultiplier: number
  fadeMs: number
  minScrollDurationMs: number
  maxScrollDurationMs: number
  contextRatio: number
  staleThresholdMs: number
  scrollMode: 'smooth' | 'step'
}

export interface LatencyMetrics {
  ws_rtt_ms: number
  pipeline_delay_ms: number
  jitter_ms: number
  quality: 'excellent' | 'good' | 'degraded' | 'poor'
}

export interface AdaptiveSentence {
  id: number
  text: string
  translation: string
  confirmedText: string
  volatileText: string
  phase: SentencePhase
  scrollOffset: number
  scrollDuration: number
}

export const ADAPTIVE_PROFILES: Record<string, AdaptiveProfile> = {
  excellent: {
    minRenderIntervalMs: 0,
    volatileOpacity: 0.82,
    baseHoldMultiplier: 0.8,
    fadeMs: 250,
    minScrollDurationMs: 80,
    maxScrollDurationMs: 350,
    contextRatio: 0.15,
    staleThresholdMs: 4000,
    scrollMode: 'smooth',
  },
  good: {
    minRenderIntervalMs: 50,
    volatileOpacity: 0.75,
    baseHoldMultiplier: 1.0,
    fadeMs: 400,
    minScrollDurationMs: 120,
    maxScrollDurationMs: 500,
    contextRatio: 0.18,
    staleThresholdMs: 5000,
    scrollMode: 'smooth',
  },
  degraded: {
    minRenderIntervalMs: 100,
    volatileOpacity: 0.68,
    baseHoldMultiplier: 1.3,
    fadeMs: 600,
    minScrollDurationMs: 180,
    maxScrollDurationMs: 650,
    contextRatio: 0.22,
    staleThresholdMs: 7000,
    scrollMode: 'step',
  },
  poor: {
    minRenderIntervalMs: 180,
    volatileOpacity: 0.60,
    baseHoldMultiplier: 1.8,
    fadeMs: 800,
    minScrollDurationMs: 250,
    maxScrollDurationMs: 800,
    contextRatio: 0.25,
    staleThresholdMs: 10000,
    scrollMode: 'step',
  },
}

export const DEFAULT_CAPTION_STYLE: CaptionStyle = {
  font_family: 'system-ui',
  font_size: 2.0,
  font_weight: 500,
  text_color: '#ffffff',
  trans_color: '#6A9BCC',
  prev_opacity: 0.35,
  bg_color: '#0a0a0a',
  bg_opacity: 0.78,
  blur_radius: 0,
  border_radius: 12,
  padding_h: 20,
  padding_v: 8,
  position: { type: 'floating', x: 0, y: 0 },
  line_count: 2,
  active_source_rows: 2,
  active_translation_rows: 1,
  line_break: true,
  show_prev: true,
  show_translation: true,
}
