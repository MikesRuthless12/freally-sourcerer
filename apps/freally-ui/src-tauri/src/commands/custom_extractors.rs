//! Lenses → Custom panel — Wasm-sandboxed community extractors (PRD §8.20).

use serde::Deserialize;

use crate::daemon;

#[tauri::command]
pub async fn custom_extractors_list() -> Result<Vec<freally_rpc::CustomExtractorEntry>, String> {
    let daemon = daemon::require()?;
    daemon
        .ask("custom_extractors.list", serde_json::Value::Null)
        .await
        .map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct SetTrustedArgs {
    pub id: String,
    pub trusted: bool,
}

#[tauri::command]
pub async fn custom_extractors_set_trusted(args: SetTrustedArgs) -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void(
            "custom_extractors.set_trusted",
            serde_json::json!({ "id": args.id, "trusted": args.trusted }),
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn custom_extractors_refresh_hashes() -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void("custom_extractors.refresh_hashes", serde_json::Value::Null)
        .await
        .map_err(|e| e.to_string())
}
