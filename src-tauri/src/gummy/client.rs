use crate::debug::emit_debug;
use crate::gummy::protocol::{new_task_id, FinishTaskMessage, RunTaskMessage, ServerEvent};
use crate::types::{AppConfig, LatencyMetrics};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use futures_util::{SinkExt, StreamExt};
use tauri::{AppHandle, Emitter};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::time::{timeout, Duration};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{http::Request, Message},
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;
use std::collections::VecDeque;
use std::time::Instant;

const WS_URL: &str = "wss://dashscope.aliyuncs.com/api-ws/v1/inference";
const TASK_STARTED_TIMEOUT: Duration = Duration::from_secs(15);
const PING_INTERVAL: Duration = Duration::from_secs(5);
const METRICS_EMIT_INTERVAL: Duration = Duration::from_secs(3);
const PING_PAYLOAD: &[u8] = b"EL";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptionEvent {
    pub sentence_id: u32,
    pub text: String,
    pub translation: String,
    pub begin_time: u64,
    pub end_time: u64,
    pub sentence_end: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionError {
    pub message: String,
    pub started: bool,
    pub retryable: bool,
}

impl SessionError {
    fn before_start(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            started: false,
            retryable: true,
        }
    }

    fn after_start(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            started: true,
            retryable: true,
        }
    }

    fn before_start_fatal(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            started: false,
            retryable: false,
        }
    }

    fn after_start_fatal(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            started: true,
            retryable: false,
        }
    }
}

pub async fn run_session(
    api_key: &str,
    config: &AppConfig,
    mut audio_rx: broadcast::Receiver<Vec<u8>>,
    caption_tx: mpsc::Sender<CaptionEvent>,
    token: CancellationToken,
    started_signal: Option<oneshot::Sender<()>>,
    app: AppHandle,
) -> Result<(), SessionError> {
    let mut started_signal = started_signal;
    let request = Request::builder()
        .uri(WS_URL)
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Host", "dashscope.aliyuncs.com")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", generate_ws_key())
        .body(())
        .map_err(|_| SessionError::before_start_fatal("Failed to build WebSocket request"))?;

    let connect_result = timeout(Duration::from_secs(30), connect_async(request)).await;

    let (ws_stream, _) = match connect_result {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => return Err(SessionError::before_start("WebSocket connect failed")),
        Err(_) => {
            return Err(SessionError::before_start(
                "WebSocket connect timeout after 30 seconds",
            ))
        }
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
    let run_task_json = serde_json::to_string(&run_task)
        .map_err(|error| SessionError::before_start_fatal(error.to_string()))?;

    write
        .send(Message::Text(run_task_json.into()))
        .await
        .map_err(|error| SessionError::before_start(format!("Failed to send run-task: {error}")))?;

    emit_debug(&app, "info", "run-task sent to server");
    let task_started_deadline = tokio::time::sleep(TASK_STARTED_TIMEOUT);
    tokio::pin!(task_started_deadline);

    loop {
        tokio::select! {
            _ = token.cancelled() => return Ok(()),
            _ = &mut task_started_deadline => {
                let error_msg = format!(
                    "task-started timeout after {} seconds",
                    TASK_STARTED_TIMEOUT.as_secs(),
                );
                emit_debug(&app, "warn", &error_msg);
                return Err(SessionError::before_start(error_msg));
            }
            message = read.next() => {
                match message {
                    Some(Ok(Message::Text(text))) => {
                        let event: ServerEvent = serde_json::from_str(&text)
                            .map_err(|error| SessionError::before_start_fatal(error.to_string()))?;

                        match event.header.event.as_str() {
                            "task-started" => {
                                if let Some(signal) = started_signal.take() {
                                    let _ = signal.send(());
                                }
                                emit_debug(&app, "info", "task-started received from server");
                                let _ = app.emit("engine:error", "");
                                break;
                            }
                            "task-failed" => {
                                let error_msg = format!("Task failed before start: {text}");
                                emit_debug(&app, "error", &error_msg);
                                return Err(SessionError::before_start_fatal(error_msg));
                            }
                            _ => {}
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        emit_debug(&app, "warn", "WebSocket connection closed before task-started");
                        return Err(SessionError::before_start("Connection closed before task-started"));
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        let error_msg = format!("WebSocket error: {error}");
                        emit_debug(&app, "error", &error_msg);
                        return Err(SessionError::before_start(error_msg));
                    }
                    None => {
                        emit_debug(&app, "warn", "WebSocket connection closed before task-started");
                        return Err(SessionError::before_start("Connection closed before task-started"));
                    }
                }
            }
        }
    }

    let finish_task_json = serde_json::to_string(&FinishTaskMessage::new(&task_id))
        .map_err(|error| SessionError::after_start_fatal(error.to_string()))?;

    let mut lag_count = 0u64;
    let session_start = Instant::now();

    // Latency tracking
    let mut ping_interval = tokio::time::interval(PING_INTERVAL);
    let mut ping_sent_at: Option<Instant> = None;
    let mut rtt_ema_ms: f64 = 100.0;
    let mut pipeline_delay_samples: VecDeque<f64> = VecDeque::with_capacity(20);
    let mut pipeline_delay_ema_ms: f64 = 0.0;
    let mut metrics_interval = tokio::time::interval(METRICS_EMIT_INTERVAL);
    let mut first_metrics = true;

    loop {
        tokio::select! {
            _ = token.cancelled() => {
                let _ = write.send(Message::Text(finish_task_json.clone().into())).await;
                break;
            }
            _ = ping_interval.tick() => {
                ping_sent_at = Some(Instant::now());
                let _ = write.send(Message::Ping(PING_PAYLOAD.to_vec())).await;
            }
            _ = metrics_interval.tick() => {
                let jitter = compute_jitter(&pipeline_delay_samples);
                let quality = classify_quality(pipeline_delay_ema_ms, jitter);
                if !first_metrics || pipeline_delay_ema_ms > 0.0 {
                    let metrics = LatencyMetrics {
                        ws_rtt_ms: rtt_ema_ms.round() as u32,
                        pipeline_delay_ms: pipeline_delay_ema_ms.round() as u32,
                        jitter_ms: jitter.round() as u32,
                        quality: quality.to_string(),
                    };
                    let _ = app.emit("latency:metrics", &metrics);
                }
                if first_metrics {
                    first_metrics = false;
                }
            }
            chunk = audio_rx.recv() => {
                match chunk {
                    Ok(bytes) => {
                        write
                            .send(Message::Binary(bytes.into()))
                            .await
                            .map_err(|error| SessionError::after_start(format!("Audio send failed: {error}")))?;
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        lag_count += n;
                        emit_debug(&app, "warn", &format!("Audio buffer lagged {} times, some audio may be dropped", lag_count));
                        let _ = app.emit("engine:error", "Audio buffer overflow — some words may be missing");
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
                            .map_err(|error| SessionError::after_start_fatal(error.to_string()))?;

                        if event.header.event == "task-failed" {
                            let error_msg = format!("Task failed: {text}");
                            emit_debug(&app, "error", &error_msg);
                            return Err(SessionError::after_start_fatal(error_msg));
                        }

                        // Compute pipeline delay from result-generated events
                        if event.header.event == "result-generated" {
                            if let Some(ref payload) = event.payload {
                                if let Some(ref output) = payload.output {
                                    if let Some(ref transcription) = output.transcription {
                                        let preview: String = transcription.text.chars().take(20).collect();
                                        emit_debug(&app, "info", &format!("Caption: {}...", preview));

                                        let server_audio_ms = transcription.end_time as f64;
                                        let local_elapsed_ms = session_start.elapsed().as_millis() as f64;
                                        let pipeline_delay = (local_elapsed_ms - server_audio_ms).max(0.0);
                                        if pipeline_delay > 0.0 && pipeline_delay < 10000.0 {
                                            update_pipeline_ema(pipeline_delay, &mut pipeline_delay_ema_ms, &mut pipeline_delay_samples);
                                        }
                                    }
                                }
                            }
                        }

                        handle_event(event, &caption_tx).await;
                    }
                    Some(Ok(Message::Pong(data))) => {
                        if data == PING_PAYLOAD {
                            if let Some(sent) = ping_sent_at.take() {
                                let rtt = sent.elapsed().as_millis() as f64;
                                rtt_ema_ms = rtt_ema_ms * 0.8 + rtt * 0.2;
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        let error_msg = "WebSocket connection closed unexpectedly";
                        emit_debug(&app, "warn", error_msg);
                        return Err(SessionError::after_start(error_msg));
                    }
                    None => {
                        let error_msg = "WebSocket connection closed unexpectedly";
                        emit_debug(&app, "warn", error_msg);
                        return Err(SessionError::after_start(error_msg));
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        let error_msg = format!("WebSocket error: {error}");
                        emit_debug(&app, "error", &error_msg);
                        return Err(SessionError::after_start(error_msg));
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

fn update_pipeline_ema(value: f64, ema: &mut f64, samples: &mut VecDeque<f64>) {
    samples.push_back(value);
    if samples.len() > 20 {
        samples.pop_front();
    }
    if *ema == 0.0 {
        *ema = value;
    } else {
        *ema = *ema * 0.8 + value * 0.2;
    }
}

fn compute_jitter(samples: &VecDeque<f64>) -> f64 {
    if samples.len() < 2 {
        return 0.0;
    }
    let mean: f64 = samples.iter().sum::<f64>() / samples.len() as f64;
    samples.iter().map(|d| (d - mean).abs()).sum::<f64>() / samples.len() as f64
}

fn classify_quality(pipeline_delay_ms: f64, jitter_ms: f64) -> &'static str {
    let jitter_penalty = if jitter_ms > pipeline_delay_ms * 0.5 && pipeline_delay_ms > 0.0 { 1 } else { 0 };
    let base_tier = match pipeline_delay_ms as u32 {
        0..=299 => 0,
        300..=599 => 1,
        600..=1199 => 2,
        _ => 3,
    };
    match (base_tier + jitter_penalty).min(3) {
        0 => "excellent",
        1 => "good",
        2 => "degraded",
        _ => "poor",
    }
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
        let non_result: ServerEvent =
            serde_json::from_str(r#"{"header": {"task_id": "task-1", "event": "task-started"}}"#)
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
        assert!(key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=')));
        assert!(key.ends_with("=="));
    }

    #[test]
    fn session_error_marks_whether_streaming_started() {
        let before_start = SessionError::before_start("connect failed");
        let after_start = SessionError::after_start("socket closed");
        let fatal = SessionError::before_start_fatal("invalid api key");

        assert_eq!(before_start.message, "connect failed");
        assert!(!before_start.started);
        assert!(before_start.retryable);
        assert_eq!(after_start.message, "socket closed");
        assert!(after_start.started);
        assert!(after_start.retryable);
        assert_eq!(fatal.message, "invalid api key");
        assert!(!fatal.started);
        assert!(!fatal.retryable);
    }
}
