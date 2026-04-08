use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize)]
pub struct RunTaskHeader {
    pub action: String,
    pub task_id: String,
    pub streaming: String,
}

#[derive(Serialize)]
pub struct RunTaskParameters {
    pub format: String,
    pub sample_rate: u32,
    pub transcription_enabled: bool,
    pub translation_enabled: bool,
    pub source_language: Option<String>,
    pub translation_target_languages: Vec<String>,
    pub max_end_silence: u32,
}

#[derive(Serialize)]
pub struct RunTaskPayload {
    pub task_group: String,
    pub task: String,
    pub function: String,
    pub model: String,
    pub parameters: RunTaskParameters,
    pub input: serde_json::Value,
}

#[derive(Serialize)]
pub struct RunTaskMessage {
    pub header: RunTaskHeader,
    pub payload: RunTaskPayload,
}

impl RunTaskMessage {
    pub fn new(
        task_id: &str,
        source_language: Option<String>,
        target_language: &str,
        max_end_silence: u32,
    ) -> Self {
        Self {
            header: RunTaskHeader {
                action: "run-task".into(),
                task_id: task_id.into(),
                streaming: "duplex".into(),
            },
            payload: RunTaskPayload {
                task_group: "audio".into(),
                task: "asr".into(),
                function: "recognition".into(),
                model: "gummy-realtime-v1".into(),
                parameters: RunTaskParameters {
                    format: "pcm".into(),
                    sample_rate: 16000,
                    transcription_enabled: true,
                    translation_enabled: !target_language.is_empty(),
                    source_language,
                    translation_target_languages: if target_language.is_empty() {
                        vec![]
                    } else {
                        vec![target_language.into()]
                    },
                    max_end_silence,
                },
                input: serde_json::json!({}),
            },
        }
    }
}

#[derive(Serialize)]
pub struct FinishTaskMessage {
    pub header: RunTaskHeader,
    pub payload: serde_json::Value,
}

impl FinishTaskMessage {
    pub fn new(task_id: &str) -> Self {
        Self {
            header: RunTaskHeader {
                action: "finish-task".into(),
                task_id: task_id.into(),
                streaming: "duplex".into(),
            },
            payload: serde_json::json!({ "input": {} }),
        }
    }
}

pub fn new_task_id() -> String {
    Uuid::new_v4().to_string()
}

#[derive(Deserialize, Debug, Clone)]
pub struct ServerEventHeader {
    pub task_id: String,
    pub event: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct TranscriptionResult {
    pub sentence_id: u32,
    pub begin_time: u64,
    pub end_time: u64,
    pub text: String,
    pub sentence_end: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct TranslationResult {
    pub sentence_id: u32,
    pub text: String,
    pub lang: String,
    pub sentence_end: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ResultOutput {
    pub transcription: Option<TranscriptionResult>,
    pub translations: Option<Vec<TranslationResult>>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ResultPayload {
    pub output: Option<ResultOutput>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ServerEvent {
    pub header: ServerEventHeader,
    pub payload: Option<ResultPayload>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_result_generated_with_translation() {
        let json = r#"{
            "header": {"task_id": "abc-123", "event": "result-generated"},
            "payload": {
                "output": {
                    "transcription": {
                        "sentence_id": 3,
                        "begin_time": 1200,
                        "end_time": 3400,
                        "text": "识别出的文本",
                        "sentence_end": false
                    },
                    "translations": [
                        {
                            "sentence_id": 3,
                            "text": "Recognized text",
                            "lang": "en",
                            "sentence_end": false
                        }
                    ]
                }
            }
        }"#;

        let event: ServerEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.header.event, "result-generated");

        let output = event.payload.as_ref().unwrap().output.as_ref().unwrap();
        let transcription = output.transcription.as_ref().unwrap();
        assert_eq!(transcription.sentence_id, 3);
        assert_eq!(transcription.text, "识别出的文本");
        assert!(!transcription.sentence_end);

        let translation = &output.translations.as_ref().unwrap()[0];
        assert_eq!(translation.text, "Recognized text");
        assert_eq!(translation.lang, "en");
    }

    #[test]
    fn parse_task_started() {
        let json = r#"{"header": {"task_id": "abc", "event": "task-started"}}"#;
        let event: ServerEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.header.event, "task-started");
    }

    #[test]
    fn parse_task_finished() {
        let json = r#"{"header": {"task_id": "abc", "event": "task-finished"}, "payload": {"output": {}}}"#;
        let event: ServerEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.header.event, "task-finished");
    }

    #[test]
    fn parse_task_finished_with_usage_payload() {
        // Server sends usage stats without an output field; must not panic.
        let json = r#"{"header": {"task_id": "abc", "event": "task-finished"}, "payload": {"usage": {"input_duration": 5000}}}"#;
        let event: ServerEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.header.event, "task-finished");
        assert!(event.payload.unwrap().output.is_none());
    }

    #[test]
    fn run_task_message_serializes_correctly() {
        let msg = RunTaskMessage::new("test-id", Some("zh".into()), "en", 800);
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("gummy-realtime-v1"));
        assert!(json.contains("run-task"));
        assert!(json.contains("\"en\""));
    }

    #[test]
    fn finish_task_message_serializes() {
        let msg = FinishTaskMessage::new("test-id");
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("finish-task"));
        assert!(json.contains("test-id"));
    }
}
