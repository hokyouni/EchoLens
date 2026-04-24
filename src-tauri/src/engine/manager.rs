use crate::audio;
use crate::caption::model::CaptionLog;
use crate::debug::emit_debug;
use crate::gummy::client::{self, CaptionEvent};
use crate::types::{AppConfig, CaptionItem};
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{broadcast, mpsc, oneshot, Mutex};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

fn compute_rms(samples: &[u8]) -> f32 {
    if samples.len() < 2 {
        return 0.0;
    }

    let sum: f64 = samples
        .chunks_exact(2)
        .map(|chunk| {
            let sample = i16::from_le_bytes([chunk[0], chunk[1]]) as f64;
            sample * sample
        })
        .sum();

    let count = samples.len() / 2;
    (sum / count as f64).sqrt() as f32 / 32768.0 // Normalize to 0.0-1.0
}

fn next_retry_count(current_retry: u32, started: bool) -> u32 {
    if started {
        1
    } else {
        current_retry + 1
    }
}

const MAX_RETRIES: u32 = 5;
const RETRY_DELAYS_SECS: [u64; MAX_RETRIES as usize] = [1, 2, 4, 8, 16];

fn next_retry_plan(
    current_retry: u32,
    error: &client::SessionError,
) -> Option<(u32, u64)> {
    if !error.retryable {
        return None;
    }

    let retry = next_retry_count(current_retry, error.started);
    if retry > MAX_RETRIES {
        return None;
    }

    let delay = RETRY_DELAYS_SECS
        .get(retry as usize - 1)
        .copied()
        .unwrap_or(*RETRY_DELAYS_SECS.last().unwrap_or(&16));

    Some((retry, delay))
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineStatus {
    Stopped,
    Starting,
    Running,
    Stopping,
}

pub struct EngineManager {
    pub status: EngineStatus,
    cancel: Option<CancellationToken>,
    task_handle: Option<JoinHandle<()>>,
    pub caption_log: Arc<Mutex<CaptionLog>>,
}

impl EngineManager {
    pub fn new() -> Self {
        Self {
            status: EngineStatus::Stopped,
            cancel: None,
            task_handle: None,
            caption_log: Arc::new(Mutex::new(CaptionLog::new())),
        }
    }

    /// Atomically check if engine is stopped and transition to Starting.
    /// Returns Ok(()) if transition succeeded, Err if already running.
    /// This must be called while holding the Mutex lock to ensure atomicity.
    fn try_start(&mut self) -> Result<(), String> {
        if self.status != EngineStatus::Stopped {
            return Err("Engine is already running".into());
        }
        self.status = EngineStatus::Starting;
        Ok(())
    }

    pub async fn start(
        &mut self,
        manager: Arc<Mutex<EngineManager>>,
        app: AppHandle,
        config: AppConfig,
        api_key: String,
    ) -> Result<(), String> {
        // Atomically check status and transition to Starting.
        // The Mutex lock held by the caller ensures no race condition here.
        self.try_start()?;
        let token = CancellationToken::new();
        self.cancel = Some(token.clone());

        let caption_log = Arc::clone(&self.caption_log);
        let handle = tokio::spawn(run_engine(
            manager,
            app,
            config,
            api_key,
            token,
            caption_log,
        ));
        self.task_handle = Some(handle);

        Ok(())
    }

    pub async fn stop(&mut self) {
        if let Some(token) = self.cancel.take() {
            self.status = EngineStatus::Stopping;
            token.cancel();
        }
    }

    /// Take the task handle for waiting outside the mutex lock.
    /// This is used to avoid deadlock when stopping the engine.
    pub fn take_task_handle(&mut self) -> Option<JoinHandle<()>> {
        self.task_handle.take()
    }
}

async fn run_engine(
    manager: Arc<Mutex<EngineManager>>,
    app: AppHandle,
    config: AppConfig,
    api_key: String,
    token: CancellationToken,
    caption_log: Arc<Mutex<CaptionLog>>,
) {
    let _ = app.emit("engine:status", "starting");
    emit_debug(&app, "info", "Engine starting");
    reset_caption_state(&caption_log, &app).await;

    let (audio_tx, _) = broadcast::channel::<Vec<u8>>(256);
    let (caption_tx, mut caption_rx) = mpsc::channel::<CaptionEvent>(64);

    let audio_token = token.clone();
    let audio_config = config.clone();
    let audio_tx_for_capture = audio_tx.clone();
    let (pcm_tx, mut pcm_rx) = mpsc::channel::<Vec<u8>>(64);
    let (startup_tx, startup_rx) = oneshot::channel::<Result<(), String>>();

    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime,
            Err(error) => {
                let message = format!("Failed to create audio runtime: {error}");
                tracing::error!("{message}");
                let _ = startup_tx.send(Err(message));
                return;
            }
        };

        let handle = match runtime.block_on(audio::start_capture(&audio_config, pcm_tx)) {
            Ok(handle) => handle,
            Err(error) => {
                let message = format!("Audio capture failed: {error}");
                tracing::error!("{message}");
                let _ = startup_tx.send(Err(message));
                return;
            }
        };

        let _ = startup_tx.send(Ok(()));

        runtime.block_on(audio_token.cancelled());

        handle.stop();
    });

    match startup_rx.await {
        Ok(Ok(())) => {
            emit_debug(&app, "info", "Audio capture started");
        }
        Ok(Err(error)) => {
            emit_debug(&app, "error", &format!("Engine error: {}", error));
            let _ = app.emit("engine:error", error);
            finish_run(&manager).await;
            let _ = app.emit("engine:status", "stopped");
            sync_overlay_engine_stopped(&app);
            return;
        }
        Err(_) => {
            let error_msg = "Audio capture thread exited before startup completed";
            emit_debug(&app, "error", &format!("Engine error: {}", error_msg));
            let _ = app.emit("engine:error", error_msg);
            finish_run(&manager).await;
            let _ = app.emit("engine:status", "stopped");
            sync_overlay_engine_stopped(&app);
            return;
        }
    }

    let app_for_level = app.clone();
    let mut last_level_emit = Instant::now();
    const LEVEL_EMIT_INTERVAL_MS: u64 = 200;
    let mut first_chunk_emitted = false;

    let pcm_forward_handle = tokio::spawn(async move {
        while let Some(bytes) = pcm_rx.recv().await {
            // Emit debug log for first audio chunk
            if !first_chunk_emitted {
                emit_debug(&app_for_level, "info", "First audio chunk received");
                first_chunk_emitted = true;
            }

            // Emit audio level every 200ms
            if last_level_emit.elapsed().as_millis() as u64 >= LEVEL_EMIT_INTERVAL_MS {
                let rms = compute_rms(&bytes);
                let _ = app_for_level.emit("audio:level", rms);
                last_level_emit = Instant::now();
            }

            // Forward to WebSocket
            let _ = audio_tx_for_capture.send(bytes);
        }
    });

    let app_caption = app.clone();
    let caption_log_for_forward = Arc::clone(&caption_log);
    let caption_forward_handle = tokio::spawn(async move {
        while let Some(event) = caption_rx.recv().await {
            let item = CaptionItem {
                sentence_id: event.sentence_id,
                text: event.text,
                translation: event.translation,
                begin_time: event.begin_time,
                end_time: event.end_time,
                sentence_end: event.sentence_end,
            };

            caption_log_for_forward.lock().await.update(item.clone());
            let _ = app_caption.emit("caption:update", &item);
        }
    });

    emit_debug(&app, "info", "WebSocket session connecting");

    let mut retry = 0u32;
    let app_for_session = app.clone();
    let mut session_started = false;

    loop {
        let result = if session_started {
            // Reconnecting: DashScope starts fresh sentence IDs, so clear old state
            caption_log.lock().await.clear();
            let _ = app.emit("caption:clear", ());
            let _ = app.emit("caption:session-reset", ());

            client::run_session(
                &api_key,
                &config,
                audio_tx.subscribe(),
                caption_tx.clone(),
                token.clone(),
                None,
                app_for_session.clone(),
            )
            .await
        } else {
            let (started_tx, started_rx) = oneshot::channel::<()>();
            let session = client::run_session(
                &api_key,
                &config,
                audio_tx.subscribe(),
                caption_tx.clone(),
                token.clone(),
                Some(started_tx),
                app_for_session.clone(),
            );
            tokio::pin!(session);
            let mut started_rx = Some(started_rx);

            loop {
                if let Some(rx) = started_rx.as_mut() {
                    tokio::select! {
                        started = rx => {
                            if started.is_ok() {
                                session_started = true;
                                mark_running(&manager).await;
                                let _ = app.emit("engine:status", "running");
                                emit_debug(&app, "info", "Realtime session started");
                                sync_overlay_engine_started(&app);
                            }
                            started_rx = None;
                        }
                        result = &mut session => break result,
                    }
                } else {
                    break session.await;
                }
            }
        };

        match result {
            Ok(()) => break,
            Err(_) if token.is_cancelled() => break,
            Err(error) => {
                if let Some((next_retry, delay)) = next_retry_plan(retry, &error) {
                    retry = next_retry;
                    tracing::warn!(
                        "Gummy reconnect attempt {retry}/{MAX_RETRIES} in {delay}s: {}",
                        error.message
                    );
                    emit_debug(
                        &app,
                        "warn",
                        &format!("Reconnecting ({retry}/{MAX_RETRIES})..."),
                    );
                    let _ = app.emit(
                        "engine:error",
                        format!("Reconnecting ({retry}/{MAX_RETRIES})..."),
                    );
                    tokio::select! {
                        _ = token.cancelled() => break,
                        _ = tokio::time::sleep(tokio::time::Duration::from_secs(delay)) => {}
                    }
                } else {
                    let error_msg = if error.retryable {
                        format!("Failed after {MAX_RETRIES} retries: {}", error.message)
                    } else {
                        error.message
                    };
                    emit_debug(&app, "error", &format!("Engine error: {}", error_msg));
                    let _ = app.emit("engine:error", error_msg);
                    break;
                }
            }
        }
    }

    pcm_forward_handle.abort();
    caption_forward_handle.abort();
    finish_run(&manager).await;
    emit_debug(&app, "info", "Engine stopped");
    let _ = app.emit("engine:status", "stopped");
    sync_overlay_engine_stopped(&app);
}

async fn mark_running(manager: &Arc<Mutex<EngineManager>>) {
    manager.lock().await.status = EngineStatus::Running;
}

async fn finish_run(manager: &Arc<Mutex<EngineManager>>) {
    let mut manager = manager.lock().await;
    manager.status = EngineStatus::Stopped;
    manager.cancel = None;
    manager.task_handle = None;
}

async fn reset_caption_state(caption_log: &Arc<Mutex<CaptionLog>>, app: &AppHandle) {
    caption_log.lock().await.clear();
    let _ = app.emit("caption:clear", ());
    let _ = app.emit("caption:session-reset", ());
}

fn sync_overlay_engine_stopped(app: &AppHandle) {
    let overlay_state = app.state::<crate::overlay::OverlayState>();

    if let Err(error) = crate::overlay::handle_engine_stopped(app, overlay_state.inner()) {
        crate::overlay::report_engine_overlay_follow_up_error(app, "stop", &error);
    }
}

fn sync_overlay_engine_started(app: &AppHandle) {
    let overlay_state = app.state::<crate::overlay::OverlayState>();

    if let Err(error) = crate::overlay::handle_engine_started(app, overlay_state.inner()) {
        crate::overlay::report_engine_overlay_follow_up_error(app, "start", &error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    #[test]
    fn new_manager_is_stopped() {
        let mgr = EngineManager::new();
        assert_eq!(mgr.status, EngineStatus::Stopped);
        assert!(mgr.cancel.is_none());
        assert!(mgr.task_handle.is_none());
    }

    #[tokio::test]
    async fn stop_without_start_is_noop() {
        let mut mgr = EngineManager::new();
        mgr.stop().await;
        assert_eq!(mgr.status, EngineStatus::Stopped);
    }

    #[tokio::test]
    async fn finish_run_resets_shared_state_and_clears_cancel() {
        let manager = Arc::new(Mutex::new(EngineManager::new()));
        let token = CancellationToken::new();

        {
            let mut guard = manager.lock().await;
            guard.status = EngineStatus::Stopping;
            guard.cancel = Some(token);
        }

        finish_run(&manager).await;

        let guard = manager.lock().await;
        assert_eq!(guard.status, EngineStatus::Stopped);
        assert!(guard.cancel.is_none());
        assert!(guard.task_handle.is_none());
    }

    #[test]
    fn retry_budget_resets_after_a_started_session_disconnect() {
        assert_eq!(next_retry_count(0, false), 1);
        assert_eq!(next_retry_count(3, false), 4);
        assert_eq!(next_retry_count(4, true), 1);
    }

    #[test]
    fn retry_plan_stops_on_fatal_errors() {
        let error = client::SessionError {
            message: "invalid api key".into(),
            started: false,
            retryable: false,
        };

        assert_eq!(next_retry_plan(0, &error), None);
    }

    #[test]
    fn retry_plan_uses_backoff_for_retryable_errors() {
        let error = client::SessionError {
            message: "connect timeout".into(),
            started: false,
            retryable: true,
        };

        assert_eq!(next_retry_plan(0, &error), Some((1, 1)));
        assert_eq!(next_retry_plan(4, &error), Some((5, 16)));
        assert_eq!(next_retry_plan(5, &error), None);
    }
}
