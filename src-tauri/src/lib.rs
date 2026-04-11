pub mod audio;
pub mod caption;
pub mod commands;
pub mod config;
pub mod credentials;
pub mod debug;
pub mod engine;
pub mod gummy;
pub mod overlay;
pub mod types;
pub mod window;

use std::sync::{Arc, Mutex as StdMutex};
use tauri::Manager;
use tauri::WindowEvent;
// tokio::sync::Mutex is used here because commands hold the lock across .await points
// (e.g., while awaiting WebSocket sends in engine_start/stop).
use tokio::sync::Mutex;

pub fn run() {
    tracing_subscriber::fmt::init();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init());
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());
    #[cfg(not(target_os = "macos"))]
    let builder = builder;

    builder
        .on_window_event(|window, event| {
            if window.label() != "caption" {
                return;
            }

            match event {
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    let _ = overlay::reconcile_caption_window_geometry(&window.app_handle());
                }
                _ => {}
            }
        })
        .setup(|app| {
            let engine_manager = Arc::new(Mutex::new(engine::manager::EngineManager::new()));
            let overlay_state = Arc::new(StdMutex::new(overlay::OverlayRuntimeState::default()));
            app.manage(engine_manager);
            app.manage(overlay_state.clone());
            #[cfg(target_os = "macos")]
            window::configure_overlay_panels(app.handle()).map_err(std::io::Error::other)?;
            // Register NSWorkspace activeSpaceDidChange observer so the overlay
            // window is re-raised whenever the user switches Spaces (including
            // switching to or from a dedicated full-screen app Space).
            overlay::start_space_change_watcher(app.handle().clone(), overlay_state);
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
            commands::window_focus_control,
            overlay::overlay_get_state,
            overlay::overlay_show,
            overlay::overlay_hide,
            overlay::overlay_set_click_through,
            overlay::overlay_set_always_on_top,
            overlay::overlay_sync_bounds,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
