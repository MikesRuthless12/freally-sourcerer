//! History panel (PRD §8.10).

use crate::daemon;

#[tauri::command]
pub async fn history_get() -> Result<serde_json::Value, String> {
    let daemon = daemon::require()?;
    daemon
        .ask("history.get", serde_json::Value::Null)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn history_set(update: serde_json::Value) -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void("history.set", update)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn history_clear() -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void("history.clear", serde_json::Value::Null)
        .await
        .map_err(|e| e.to_string())
}
