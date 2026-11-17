//! Excludes panel — Indexes → Exclude (PRD §8.15).

use crate::daemon;

#[tauri::command]
pub async fn excludes_get() -> Result<freally_rpc::ExcludeRules, String> {
    let daemon = daemon::require()?;
    daemon
        .ask("excludes.get", serde_json::Value::Null)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn excludes_set(rules: freally_rpc::ExcludeRules) -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void(
            "excludes.set",
            serde_json::to_value(rules).map_err(|e| e.to_string())?,
        )
        .await
        .map_err(|e| e.to_string())
}
