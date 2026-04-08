use crate::debug::emit_debug;
use crate::gummy::protocol::{FinishTaskMessage, RunTaskMessage, ServerEvent, new_task_id};
use crate::types::AppConfig;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures_util::{SinkExt, StreamExt};
use tauri::AppHandle;
use tokio::sync::{broadcast, mpsc};
use tokio::time::{timeout, Duration};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message, http::Request},
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const WS_URL: &str = "wss://dashscope.aliyuncs.com/api-ws/v1/inference";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptionEvent {
    pub sentence_id: u32,
    pub text: String,
    pub translation: String,
    pub begin_time: u64,
    pub end_time: u64,
    pub sentence_end: bool,
}

pub async fn run_session(
    api_key: &str,
    config: &AppConfig,
    mut audio_rx: broadcast::Receiver<Vec<u8>>,
    caption_tx: mpsc::Sender<CaptionEvent>,
    token: CancellationToken,
    app: AppHandle,
) -> Result<(), String> {
    let request = Request::builder()
        .uri(WS_URL)
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Host", "dashscope.aliyuncs.com")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", generate_ws_key())
        .body(())
        .map_err(|_| "Failed to build WebSocket request".to_string())?;

    let connect_result = timeout(Duration::from_secs(30), connect_async(request)).await;

    let (ws_stream, _) = match connect_result {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => return Err("WebSocket connect failed".to_string()),
        Err(_) => return Err("WebSocket connect timeout after 30 seconds".to_string()),
    };

    emit_debug(&app, "info", "WebSocket connected");

    let (mut write, mut read) = ws_stream.split();
    let task_id = new_task_id();
    let run_task = RunTaskMessage::new(
        &task_id,
        config.source_language.clone(),
        if config.translation_enabled {
            &config.target_language
        } else {
            ""
        },
        config.max_end_silence_ms,
    );
    let run_task_json = serde_json::to_string(&run_task).map_err(|error| error.to_string())?;

    write
        .send(Message::Text(run_task_json.into()))
        .await
        .map_err(|error| format!("Failed to send run-task: {error}"))?;

    emit_debug(&app, "info", "run-task sent to server");

    loop {
        tokio::select! {
            _ = token.cancelled() => return Ok(()),
            message = read.next() => {
                match message {
                    Some(Ok(Message::Text(text))) => {
                        let event: ServerEvent = serde_json::from_str(&text)
                            .map_err(|error| error.to_string())?;

                        match event.header.event.as_str() {
                            "task-started" => {
                                emit_debug(&app, "info", "task-started received from server");
                                break;
                            }
                            "task-failed" => {
                                let error_msg = format!("Task failed before start: {text}");
                                emit_debug(&app, "error", &error_msg);
                                return Err(error_msg);
                            }
                            _ => {}
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        emit_debug(&app, "warn", "WebSocket connection closed before task-started");
                        return Err("Connection closed before task-started".into())
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        let error_msg = format!("WebSocket error: {error}");
                        emit_debug(&app, "error", &error_msg);
                        return Err(error_msg);
                    }
                    None => {
                        emit_debug(&app, "warn", "WebSocket connection closed before task-started");
                        return Err("Connection closed before task-started".into())
                    }
                }
            }
        }
    }

    let finish_task_json = serde_json::to_string(&FinishTaskMessage::new(&task_id))
        .map_err(|error| error.to_string())?;

    let mut lag_count = 0u64;

    loop {
        tokio::select! {
            _ = token.cancelled() => {
                let _ = write.send(Message::Text(finish_task_json.clone().into())).await;
                break;
            }
            chunk = audio_rx.recv() => {
                match chunk {
                    Ok(bytes) => {
                        write
                            .send(Message::Binary(bytes.into()))
                            .await
                            .map_err(|error| format!("Audio send failed: {error}"))?;
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        lag_count += n;
                        if lag_count % 10 == 1 {
                            emit_debug(&app, "warn", &format!("Audio buffer lagged {} times, some audio may be dropped", lag_count));
                        }
                        continue;
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        let _ = write.send(Message::Text(finish_task_json.clone().into())).await;
                        break;
                    }
                }
            }
            message = read.next() => {
                match message {
                    Some(Ok(Message::Text(text))) => {
                        let event = serde_json::from_str::<ServerEvent>(&text)
                            .map_err(|error| error.to_string())?;

                        if event.header.event == "task-failed" {
                            let error_msg = format!("Task failed: {text}");
                            emit_debug(&app, "error", &error_msg);
                            return Err(error_msg);
                        }

                        // Emit debug log for caption results
                        if event.header.event == "result-generated" {
                            if let Some(ref payload) = event.payload {
                                if let Some(ref output) = payload.output {
                                    if let Some(ref transcription) = output.transcription {
                                        let preview: String = transcription.text.chars().take(20).collect();
                                        emit_debug(&app, "info", &format!("Caption: {}...", preview));
                                    }
                                }
                            }
                        }

                        handle_event(event, &caption_tx).await;
                    }
                    Some(Ok(Message::Close(_))) => {
                        emit_debug(&app, "warn", "WebSocket connection closed");
                        break;
                    }
                    None => {
                        emit_debug(&app, "warn", "WebSocket connection closed");
                        break;
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        let error_msg = format!("WebSocket error: {error}");
                        emit_debug(&app, "error", &error_msg);
                        return Err(error_msg);
                    }
                }
            }
        }
    }

    Ok(())
}

async fn handle_event(event: ServerEvent, tx: &mpsc::Sender<CaptionEvent>) {
    if event.header.event != "result-generated" {
        return;
    }

    let Some(payload) = event.payload else {
        return;
    };

    let Some(output) = payload.output else {
        return;
    };

    let Some(transcription) = output.transcription else {
        return;
    };

    let translation = output
        .translations
        .as_ref()
        .and_then(|translations| translations.first())
        .map(|translation| translation.text.clone())
        .unwrap_or_default();

    let _ = tx
        .send(CaptionEvent {
            sentence_id: transcription.sentence_id,
            text: transcription.text,
            translation,
            begin_time: transcription.begin_time,
            end_time: transcription.end_time,
            sentence_end: transcription.sentence_end,
        })
        .await;
}

fn generate_ws_key() -> String {
    STANDARD.encode(Uuid::new_v4().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gummy::protocol::ServerEvent;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn handle_event_forwards_transcription_and_first_translation() {
        let event: ServerEvent = serde_json::from_str(
            r#"{
                "header": {"task_id": "task-1", "event": "result-generated"},
                "payload": {
                    "output": {
                        "transcription": {
                            "sentence_id": 7,
                            "begin_time": 1200,
                            "end_time": 3400,
                            "text": "hello world",
                            "sentence_end": true
                        },
                        "translations": [
                            {
                                "sentence_id": 7,
                                "text": "hola mundo",
                                "lang": "es",
                                "sentence_end": true
                            },
                            {
                                "sentence_id": 7,
                                "text": "bonjour le monde",
                                "lang": "fr",
                                "sentence_end": true
                            }
                        ]
                    }
                }
            }"#,
        )
        .unwrap();
        let (tx, mut rx) = mpsc::channel(1);

        handle_event(event, &tx).await;

        let caption = rx.recv().await.unwrap();
        assert_eq!(caption.sentence_id, 7);
        assert_eq!(caption.text, "hello world");
        assert_eq!(caption.translation, "hola mundo");
        assert_eq!(caption.begin_time, 1200);
        assert_eq!(caption.end_time, 3400);
        assert!(caption.sentence_end);
    }

    #[tokio::test]
    async fn handle_event_ignores_non_result_events_and_missing_transcription() {
        let non_result: ServerEvent = serde_json::from_str(
            r#"{"header": {"task_id": "task-1", "event": "task-started"}}"#,
        )
        .unwrap();
        let missing_transcription: ServerEvent = serde_json::from_str(
            r#"{
                "header": {"task_id": "task-1", "event": "result-generated"},
                "payload": {
                    "output": {
                        "translations": [
                            {
                                "sentence_id": 7,
                                "text": "hola mundo",
                                "lang": "es",
                                "sentence_end": true
                            }
                        ]
                    }
                }
            }"#,
        )
        .unwrap();
        let (tx, mut rx) = mpsc::channel(1);

        handle_event(non_result, &tx).await;
        handle_event(missing_transcription, &tx).await;

        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn generate_ws_key_has_websocket_key_shape() {
        let key = generate_ws_key();

        assert_eq!(key.len(), 24);
        assert!(key.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=')));
        assert!(key.ends_with("=="));
    }
}
