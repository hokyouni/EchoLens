export type AudioSource = 'system_output' | 'microphone'
export type MacOsAudioBackend = 'screen_capture_kit' | 'black_hole'
export type EngineStatus = 'stopped' | 'starting' | 'running' | 'stopping'
export type OverlayReason = 'user' | 'engine_start' | 'engine_stop'
export type ScreenRecordingPermissionStatus = 'granted' | 'denied' | 'restart_required'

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
  max_width: number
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
  engine_running: boolean
  caption_bounds: OverlayBounds | null
  caption_rail_bounds: OverlayBounds | null
  last_action: string | null
  last_error: string | null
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
  max_width: 580,
  show_prev: true,
  show_translation: true,
}
