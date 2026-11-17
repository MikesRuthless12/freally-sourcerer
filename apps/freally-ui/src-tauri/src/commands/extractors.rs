//! Extractors panel — built-in Phase 7-9 extractors. Custom extractors
//! live in `commands/custom_extractors.rs`.

use serde::Deserialize;

use crate::daemon;

#[tauri::command]
pub async fn extractors_list() -> Result<Vec<freally_rpc::ExtractorInfo>, String> {
    let daemon = daemon::require()?;
    daemon
        .ask("extractors.list", serde_json::Value::Null)
        .await
        .map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct SetModeArgs {
    pub id: String,
    pub mode: freally_rpc::ExtractorMode,
}

#[tauri::command]
pub async fn extractors_set_mode(args: SetModeArgs) -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void(
            "extractors.set_mode",
            serde_json::json!({ "id": args.id, "mode": args.mode }),
        )
        .await
        .map_err(|e| e.to_string())
}
