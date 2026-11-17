//! Volumes panel commands — Indexes → Volumes (PRD §8.12).

use crate::daemon;

#[tauri::command]
pub async fn volumes_list() -> Result<Vec<freally_rpc::VolumeInfo>, String> {
    daemon::ask("volumes.list", serde_json::Value::Null).await
}

/// SRC-M14 — every device Freally has indexed, attached or not.
#[tauri::command]
pub async fn catalogs_list() -> Result<Vec<freally_rpc::CatalogInfo>, String> {
    daemon::ask("catalogs.list", serde_json::Value::Null).await
}

#[tauri::command]
pub async fn volumes_update(update: freally_rpc::VolumeUpdate) -> Result<(), String> {
    daemon::ask_void(
        "volumes.update",
        serde_json::to_value(update).map_err(|e| e.to_string())?,
    )
    .await
}

#[tauri::command]
pub async fn volumes_recreate_journal(id: String) -> Result<(), String> {
    daemon::ask_void("volumes.recreate_journal", serde_json::json!({ "id": id })).await
}

#[tauri::command]
pub async fn volumes_reset_stream(id: String) -> Result<(), String> {
    daemon::ask_void("volumes.reset_stream", serde_json::json!({ "id": id })).await
}

#[tauri::command]
pub async fn volumes_upgrade_fanotify() -> Result<(), String> {
    daemon::ask_void("volumes.upgrade_fanotify", serde_json::Value::Null).await
}

#[tauri::command]
pub async fn volumes_remove(id: String) -> Result<(), String> {
    daemon::ask_void("volumes.remove", serde_json::json!({ "id": id })).await
}
