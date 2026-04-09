pub mod audio;
pub mod caption;
pub mod commands;
pub mod config;
pub mod credentials;
pub mod debug;
pub mod engine;
pub mod gummy;
pub mod overlay;
pub mod permissions;
pub mod types;
pub mod window;

use std::sync::{Arc, Mutex as StdMutex};
use tauri::Manager;
// tokio::sync::Mutex is used here because commands hold the lock across .await points
// (e.g., while awaiting WebSocket sends in engine_start/stop).
use tokio::sync::Mutex;

pub fn run() {
    tracing_subscriber::fmt::init();
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let engine_manager = Arc::new(Mutex::new(engine::manager::EngineManager::new()));
            let overlay_state = Arc::new(StdMutex::new(overlay::OverlayRuntimeState::default()));
            let screen_recording_permission_state = Arc::new(StdMutex::new(
                permissions::ScreenRecordingPermissionRuntime::new(
                    permissions::current_screen_recording_access_granted(),
                ),
            ));
            app.manage(engine_manager);
            app.manage(overlay_state);
            app.manage(screen_recording_permission_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::engine_start,
            commands::engine_stop,
            commands::engine_status,
            commands::config_get,
            commands::config_set,
            commands::key_set,
            commands::key_delete,
            commands::key_status,
            commands::caption_log_clear,
            commands::caption_log_get,
            commands::caption_export_srt,
            commands::caption_export_json,
            commands::check_mic_permission,
            commands::check_screen_recording_permission,
            commands::request_screen_recording_permission,
            commands::restart_app,
            overlay::overlay_get_state,
            overlay::overlay_show,
            overlay::overlay_hide,
            overlay::overlay_set_click_through,
            overlay::overlay_set_always_on_top,
            overlay::overlay_sync_rail_bounds,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
