use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Serialize)]
pub struct DebugLog {
    pub level: String,
    pub msg: String,
    pub ts: u64,
}

pub fn emit_debug(app: &AppHandle, level: &str, msg: &str) {
    let log = DebugLog {
        level: level.to_string(),
        msg: msg.to_string(),
        ts: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64,
    };
    let _ = app.emit("debug:log", log);
}
