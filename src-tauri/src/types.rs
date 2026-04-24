use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct LatencyMetrics {
    pub ws_rtt_ms: u32,
    pub pipeline_delay_ms: u32,
    pub jitter_ms: u32,
    pub quality: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CaptionItem {
    pub sentence_id: u32,
    pub text: String,
    pub translation: String,
    pub begin_time: u64,
    pub end_time: u64,
    pub sentence_end: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AudioSource {
    SystemOutput,
    Microphone,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MacOsAudioBackend {
    ScreenCaptureKit,
    BlackHole,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CaptionStyle {
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
    pub text_color: String,
    pub trans_color: String,
    pub prev_opacity: f32,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub blur_radius: u8,
    pub border_radius: u8,
    pub padding_h: u8,
    pub padding_v: u8,
    pub position: CaptionPosition,
    pub line_count: u8,
    pub line_break: bool,
    pub show_prev: bool,
    pub show_translation: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CaptionPosition {
    Floating { x: i32, y: i32 },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppConfig {
    pub audio_source: AudioSource,
    pub macos_audio_backend: MacOsAudioBackend,
    pub source_language: Option<String>,
    pub translation_enabled: bool,
    pub target_language: String,
    pub caption_style: CaptionStyle,
    pub ui_language: String,
    pub chunk_ms: u32,
    pub vad_enabled: bool,
    pub max_end_silence_ms: u32,
}

impl Default for CaptionStyle {
    fn default() -> Self {
        Self {
            font_family: "system-ui".into(),
            font_size: 2.0,
            font_weight: 500,
            text_color: "#ffffff".into(),
            trans_color: "#6A9BCC".into(),
            prev_opacity: 0.35,
            bg_color: "#0a0a0a".into(),
            bg_opacity: 0.78,
            blur_radius: 0,
            border_radius: 12,
            padding_h: 20,
            padding_v: 8,
            position: CaptionPosition::Floating { x: 0, y: 0 },
            line_count: 2,
            line_break: true,
            show_prev: true,
            show_translation: true,
        }
    }
}

impl CaptionStyle {
    pub fn sanitize(&mut self) {
        self.font_family = self
            .font_family
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == ',' || *c == '\'')
            .collect();
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            audio_source: AudioSource::SystemOutput,
            macos_audio_backend: MacOsAudioBackend::ScreenCaptureKit,
            source_language: None,
            translation_enabled: false,
            target_language: "en".into(),
            caption_style: CaptionStyle::default(),
            ui_language: "zh".into(),
            chunk_ms: 100,
            vad_enabled: false,
            max_end_silence_ms: 800,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_item_round_trips() {
        let item = CaptionItem {
            sentence_id: 3,
            text: "识别文本".into(),
            translation: "Recognized text".into(),
            begin_time: 1200,
            end_time: 3400,
            sentence_end: true,
        };
        let json = serde_json::to_string(&item).unwrap();
        let back: CaptionItem = serde_json::from_str(&json).unwrap();
        assert_eq!(item, back);
    }

    #[test]
    fn app_config_default_serializes() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, back);
    }

    #[test]
    fn caption_position_floating_serializes() {
        let pos = CaptionPosition::Floating { x: 100, y: 200 };
        let json = serde_json::to_string(&pos).unwrap();
        assert_eq!(json, r#"{"type":"floating","x":100,"y":200}"#);

        let back: CaptionPosition =
            serde_json::from_str(r#"{"type":"floating","x":50,"y":80}"#).unwrap();
        assert_eq!(back, CaptionPosition::Floating { x: 50, y: 80 });
    }

    #[test]
    fn audio_source_serializes_snake_case() {
        let src = AudioSource::SystemOutput;
        let json = serde_json::to_string(&src).unwrap();
        assert_eq!(json, r#""system_output""#);
    }

    #[test]
    fn macos_audio_backend_uses_snake_case_json_contract() {
        let backend = MacOsAudioBackend::ScreenCaptureKit;
        let json = serde_json::to_string(&backend).unwrap();
        assert_eq!(json, r#""screen_capture_kit""#);

        let back: MacOsAudioBackend = serde_json::from_str(r#""black_hole""#).unwrap();
        assert_eq!(back, MacOsAudioBackend::BlackHole);
    }

    #[test]
    fn caption_style_deserializes_missing_fields_with_defaults() {
        let style: CaptionStyle = serde_json::from_str(r#"{"font_size":1.25}"#).unwrap();

        assert_eq!(
            style,
            CaptionStyle {
                font_size: 1.25,
                ..CaptionStyle::default()
            }
        );
    }

    #[test]
    fn app_config_deserializes_missing_fields_with_defaults() {
        let cfg: AppConfig = serde_json::from_str(r#"{"target_language":"ja"}"#).unwrap();

        assert_eq!(
            cfg,
            AppConfig {
                target_language: "ja".into(),
                ..AppConfig::default()
            }
        );
    }

    #[test]
    fn app_config_matches_external_json_contract() {
        let json = r##"{
            "audio_source":"microphone",
            "macos_audio_backend":"black_hole",
            "source_language":"zh",
            "translation_enabled":true,
            "target_language":"en",
            "caption_style":{
                "font_family":"Inter",
                "font_size":1.125,
                "font_weight":600,
                "text_color":"#ffffff",
                "trans_color":"#88bbff",
                "prev_opacity":0.4,
                "bg_color":"#101010",
                "bg_opacity":0.8,
                "blur_radius":6,
                "border_radius":16,
                "padding_h":24,
                "padding_v":10,
                "position":{"type":"floating","x":100,"y":200},
                "line_count":3,
                "line_break":false,
                "show_prev":false,
                "show_translation":true
            },
            "ui_language":"en",
            "chunk_ms":150,
            "vad_enabled":true,
            "max_end_silence_ms":1200
        }"##;

        let cfg: AppConfig = serde_json::from_str(json).unwrap();
        assert_eq!(
            cfg,
            AppConfig {
                audio_source: AudioSource::Microphone,
                macos_audio_backend: MacOsAudioBackend::BlackHole,
                source_language: Some("zh".into()),
                translation_enabled: true,
                target_language: "en".into(),
                caption_style: CaptionStyle {
                    font_family: "Inter".into(),
                    font_size: 1.125,
                    font_weight: 600,
                    text_color: "#ffffff".into(),
                    trans_color: "#88bbff".into(),
                    prev_opacity: 0.4,
                    bg_color: "#101010".into(),
                    bg_opacity: 0.8,
                    blur_radius: 6,
                    border_radius: 16,
                    padding_h: 24,
                    padding_v: 10,
                    position: CaptionPosition::Floating { x: 100, y: 200 },
                    line_count: 3,
                    line_break: false,
                    show_prev: false,
                    show_translation: true,
                },
                ui_language: "en".into(),
                chunk_ms: 150,
                vad_enabled: true,
                max_end_silence_ms: 1200,
            }
        );
    }
}
