//! Folders panel — Indexes → Folders (PRD §8.13).

use crate::daemon;

#[tauri::command]
pub async fn folders_list() -> Result<Vec<freally_rpc::WatchedFolder>, String> {
    daemon::ask("folders.list", serde_json::Value::Null).await
}

#[tauri::command]
pub async fn folders_add(folder: freally_rpc::WatchedFolder) -> Result<(), String> {
    daemon::ask_void(
        "folders.add",
        serde_json::to_value(folder).map_err(|e| e.to_string())?,
    )
    .await
}

#[tauri::command]
pub async fn folders_remove(id: String) -> Result<(), String> {
    daemon::ask_void("folders.remove", serde_json::json!({ "id": id })).await
}

#[tauri::command]
pub async fn folders_update(folder: freally_rpc::WatchedFolder) -> Result<(), String> {
    daemon::ask_void(
        "folders.update",
        serde_json::to_value(folder).map_err(|e| e.to_string())?,
    )
    .await
}

#[tauri::command]
pub async fn folders_rescan(id: String) -> Result<(), String> {
    daemon::ask_void("folders.rescan", serde_json::json!({ "id": id })).await
}

#[tauri::command]
pub async fn folders_rescan_all() -> Result<(), String> {
    daemon::ask_void("folders.rescan_all", serde_json::Value::Null).await
}
