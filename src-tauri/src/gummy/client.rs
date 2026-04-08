use crate::gummy::protocol::{FinishTaskMessage, RunTaskMessage, ServerEvent, new_task_id};
use crate::types::AppConfig;
use futures_util::{SinkExt, StreamExt};
use tauri::{AppHandle, Emitter};
use tokio::sync::{broadcast, mpsc};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message, http::Request},
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const WS_URL: &str = "wss://dashscope.aliyuncs.com/api-ws/v1/inference";

#[derive(Clone, serde::Serialize)]
struct DebugLog {
    level: String,
    msg: String,
    ts: u64,
}

fn emit_debug(app: &AppHandle, level: &str, msg: &str) {
    let log = DebugLog {
        level: level.to_string(),
        msg: msg.to_string(),
        ts: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };
    let _ = app.emit("debug:log", log);
}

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
        .map_err(|error| error.to_string())?;

    let (ws_stream, _) = connect_async(request)
        .await
        .map_err(|error| format!("WebSocket connect failed: {error}"))?;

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
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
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
    base64_encode(&Uuid::new_v4().into_bytes())
}

fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(data.len().div_ceil(3) * 4);

    for chunk in data.chunks(3) {
        let b0 = chunk[0];
        let b1 = chunk.get(1).copied().unwrap_or(0);
        let b2 = chunk.get(2).copied().unwrap_or(0);

        encoded.push(ALPHABET[(b0 >> 2) as usize] as char);
        encoded.push(ALPHABET[(((b0 & 0b11) << 4) | (b1 >> 4)) as usize] as char);

        if chunk.len() > 1 {
            encoded.push(ALPHABET[(((b1 & 0b1111) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            encoded.push('=');
        }

        if chunk.len() > 2 {
            encoded.push(ALPHABET[(b2 & 0b0011_1111) as usize] as char);
        } else {
            encoded.push('=');
        }
    }

    encoded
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
    fn base64_encode_matches_standard_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn generate_ws_key_has_websocket_key_shape() {
        let key = generate_ws_key();

        assert_eq!(key.len(), 24);
        assert!(key.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=')));
        assert!(key.ends_with("=="));
    }
}
