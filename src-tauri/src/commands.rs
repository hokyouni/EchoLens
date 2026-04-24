use crate::config as cfg_module;
use crate::credentials;
use crate::types::{AppConfig, CaptionItem};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;

pub type EngineState = Arc<Mutex<crate::engine::manager::EngineManager>>;

#[tauri::command]
pub async fn engine_start(
    app: AppHandle,
    state: State<'_, EngineState>,
    overlay_state: State<'_, crate::overlay::OverlayState>,
) -> Result<(), String> {
    let api_key = credentials::get_api_key()
        .map_err(|error| error.to_string())?
        .ok_or("API key not configured. Please set your DashScope API key in Settings.")?;

    let config_path = get_config_path(&app)?;
    let config = cfg_module::load(&config_path).map_err(|error| error.to_string())?;

    let shared = Arc::clone(state.inner());
    let mut manager = shared.lock().await;
    manager
        .start(shared.clone(), app.clone(), config, api_key)
        .await?;
    drop(manager);

    if let Err(error) = crate::overlay::handle_engine_starting(&app, overlay_state.inner()) {
        crate::overlay::report_engine_overlay_follow_up_error(&app, "start", &error);
    }
    Ok(())
}

#[tauri::command]
pub async fn engine_stop(
    app: AppHandle,
    state: State<'_, EngineState>,
    overlay_state: State<'_, crate::overlay::OverlayState>,
) -> Result<(), String> {
    // First, signal cancellation while holding the lock
    let task_handle = {
        let mut manager = state.lock().await;
        manager.stop().await;
        manager.take_task_handle()
    };
    let had_task_handle = task_handle.is_some();

    // Then, wait for the task without holding the lock to avoid deadlock
    if let Some(handle) = task_handle {
        let _ = handle.await;
    }

    // The engine task already syncs overlay shutdown on normal teardown and
    // failure paths. Only apply the fallback here when there was no task to wait
    // on, so we do not emit duplicate engine-stopped overlay state.
    if !had_task_handle {
        if let Err(error) = crate::overlay::handle_engine_stopped(&app, overlay_state.inner()) {
            crate::overlay::report_engine_overlay_follow_up_error(&app, "stop", &error);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn engine_status(state: State<'_, EngineState>) -> Result<String, String> {
    let manager = state.lock().await;
    Ok(status_label(&manager.status).to_string())
}

fn status_label(status: &crate::engine::manager::EngineStatus) -> &'static str {
    match status {
        crate::engine::manager::EngineStatus::Stopped => "stopped",
        crate::engine::manager::EngineStatus::Starting => "starting",
        crate::engine::manager::EngineStatus::Running => "running",
        crate::engine::manager::EngineStatus::Stopping => "stopping",
    }
}

#[tauri::command]
pub async fn config_get(app: AppHandle) -> Result<AppConfig, String> {
    let path = get_config_path(&app)?;
    cfg_module::load(&path).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn config_set(app: AppHandle, config: AppConfig) -> Result<(), String> {
    let path = get_config_path(&app)?;
    cfg_module::save(&path, &config).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn key_set(key: String) -> Result<(), String> {
    credentials::set_api_key(&key).map_err(|error| format!("Failed to store API key: {error}"))
}

#[tauri::command]
pub async fn key_delete() -> Result<(), String> {
    credentials::delete_api_key().map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn key_status() -> Result<bool, String> {
    credentials::has_api_key().map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn caption_log_clear(
    app: AppHandle,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    let caption_log = {
        let manager = state.lock().await;
        Arc::clone(&manager.caption_log)
    };
    caption_log.lock().await.clear();
    let _ = app.emit("caption:clear", ());
    Ok(())
}

#[tauri::command]
pub async fn caption_log_get(state: State<'_, EngineState>) -> Result<Vec<CaptionItem>, String> {
    let caption_log = {
        let manager = state.lock().await;
        Arc::clone(&manager.caption_log)
    };
    let log = caption_log.lock().await;
    Ok(log.items.clone())
}

#[tauri::command]
pub async fn caption_export_srt(state: State<'_, EngineState>) -> Result<String, String> {
    let caption_log = {
        let manager = state.lock().await;
        Arc::clone(&manager.caption_log)
    };
    let log = caption_log.lock().await;
    Ok(crate::caption::export::to_srt(&log.items))
}

#[tauri::command]
pub async fn caption_export_json(state: State<'_, EngineState>) -> Result<String, String> {
    let caption_log = {
        let manager = state.lock().await;
        Arc::clone(&manager.caption_log)
    };
    let log = caption_log.lock().await;
    serde_json::to_string_pretty(&log.items).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn check_mic_permission() -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};

        // SAFETY: AVMediaTypeAudio is a static constant defined by AVFoundation framework.
        // The authorizationStatusForMediaType method is a thread-safe class method that
        // queries the system's authorization status.
        let status = unsafe {
            let media_type = AVMediaTypeAudio
                .as_ref()
                .ok_or_else(|| "AVMediaTypeAudio not available".to_string())?;
            AVCaptureDevice::authorizationStatusForMediaType(media_type)
        };

        let status_str = match status {
            AVAuthorizationStatus::NotDetermined => "not_determined",
            AVAuthorizationStatus::Restricted | AVAuthorizationStatus::Denied => "denied",
            AVAuthorizationStatus::Authorized => "granted",
            _ => "unknown",
        };

        Ok(status_str.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok("granted".to_string())
    }
}

#[tauri::command]
pub async fn window_focus_control(app: AppHandle) -> Result<(), String> {
    let control = app
        .get_webview_window("control")
        .ok_or("Control window not found".to_string())?;

    control
        .show()
        .map_err(|error| format!("Failed to show control window: {error}"))?;
    crate::window::order_window_front(&control)?;
    control
        .set_focus()
        .map_err(|error| format!("Failed to focus control window: {error}"))
}

fn get_config_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("config.json"))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::manager::EngineStatus;

    #[test]
    fn engine_status_label_is_plain_snake_case() {
        assert_eq!(status_label(&EngineStatus::Stopped), "stopped");
        assert_eq!(status_label(&EngineStatus::Starting), "starting");
        assert_eq!(status_label(&EngineStatus::Running), "running");
        assert_eq!(status_label(&EngineStatus::Stopping), "stopping");
    }
}
