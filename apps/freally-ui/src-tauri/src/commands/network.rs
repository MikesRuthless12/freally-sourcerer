//! Network panels — HTTP/HTTPS Server + ETP/FTP API (PRD §8.21–§8.22).

use serde::Deserialize;

use crate::daemon;

#[tauri::command]
pub async fn network_status() -> Result<serde_json::Value, String> {
    daemon::ask("network.status", serde_json::Value::Null).await
}

#[derive(Debug, Deserialize)]
pub struct StartHttpsArgs {
    pub bind: String,
    pub port: u16,
    #[serde(default)]
    pub force_https: bool,
    #[serde(default)]
    pub legacy_auth: bool,
}

#[tauri::command]
pub async fn network_start_https(args: StartHttpsArgs) -> Result<serde_json::Value, String> {
    daemon::ask(
        "network.start_https",
        serde_json::json!({
            "bind": args.bind,
            "port": args.port,
            "force_https": args.force_https,
            "legacy_auth": args.legacy_auth,
        }),
    )
    .await
}

#[tauri::command]
pub async fn network_stop_https() -> Result<(), String> {
    daemon::ask_void("network.stop_https", serde_json::Value::Null).await
}

#[tauri::command]
pub async fn network_regen_token() -> Result<serde_json::Value, String> {
    daemon::ask("network.regen_token", serde_json::Value::Null).await
}

#[derive(Debug, Deserialize)]
pub struct StartApiArgs {
    pub port: u16,
    #[serde(default)]
    pub legacy_ftp: bool,
}

#[tauri::command]
pub async fn network_start_api(args: StartApiArgs) -> Result<(), String> {
    daemon::ask_void(
        "network.start_api",
        serde_json::json!({
            "port": args.port,
            "legacy_ftp": args.legacy_ftp,
        }),
    )
    .await
}

#[tauri::command]
pub async fn network_stop_api() -> Result<(), String> {
    daemon::ask_void("network.stop_api", serde_json::Value::Null).await
}
