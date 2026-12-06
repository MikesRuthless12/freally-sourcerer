//! Options › Search From Another PC (Build 13, TASK-070): the server another PC on the
//! home network searches. The indexer runs it (`freally-indexd/src/lan.rs`); these pass the
//! panel's presses through.

use crate::daemon;

#[tauri::command]
pub async fn network_status() -> Result<serde_json::Value, String> {
    daemon::ask("network.status", serde_json::Value::Null).await
}

/// Turns it on at `bind`:`port` (each the default when absent). The first time, the answer
/// carries the new token, this once.
#[tauri::command]
pub async fn network_start(
    bind: Option<String>,
    port: Option<u16>,
) -> Result<serde_json::Value, String> {
    daemon::ask(
        "network.start",
        serde_json::json!({ "bind": bind, "port": port }),
    )
    .await
}

#[tauri::command]
pub async fn network_stop() -> Result<serde_json::Value, String> {
    daemon::ask("network.stop", serde_json::Value::Null).await
}

/// A new token, returned this once; the old one stops working.
#[tauri::command]
pub async fn network_new_token() -> Result<serde_json::Value, String> {
    daemon::ask("network.new_token", serde_json::Value::Null).await
}
