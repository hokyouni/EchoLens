// placeholder
use tauri::State;
use std::sync::Arc;
use tokio::sync::Mutex;

pub type EngineState = Arc<Mutex<crate::engine::manager::EngineManager>>;

#[tauri::command]
pub async fn engine_start(state: State<'_, EngineState>) -> Result<(), String> { Ok(()) }
#[tauri::command]
pub async fn engine_stop(state: State<'_, EngineState>) -> Result<(), String> { Ok(()) }
#[tauri::command]
pub async fn engine_status(state: State<'_, EngineState>) -> Result<String, String> { Ok("stopped".into()) }
#[tauri::command]
pub async fn config_get(state: State<'_, EngineState>) -> Result<String, String> { Ok("{}".into()) }
#[tauri::command]
pub async fn config_set(_json: String, state: State<'_, EngineState>) -> Result<(), String> { Ok(()) }
#[tauri::command]
pub async fn key_set(_key: String) -> Result<(), String> { Ok(()) }
#[tauri::command]
pub async fn key_delete() -> Result<(), String> { Ok(()) }
#[tauri::command]
pub async fn key_status() -> Result<bool, String> { Ok(false) }
#[tauri::command]
pub async fn caption_log_clear(state: State<'_, EngineState>) -> Result<(), String> { Ok(()) }
#[tauri::command]
pub async fn caption_export_srt(state: State<'_, EngineState>) -> Result<String, String> { Ok(String::new()) }
#[tauri::command]
pub async fn caption_export_json(state: State<'_, EngineState>) -> Result<String, String> { Ok(String::new()) }
