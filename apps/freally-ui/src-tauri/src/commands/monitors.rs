//! Build 9 (TASK-052): monitors. The indexer keeps them beside its index
//! (`monitors.*`) and answers from the index the journal keeps current; the
//! app only asks. None is added, and each is paused, while Privacy Mode is
//! on (the indexer's to say).

use serde_json::{Value, json};

use super::query::{QuerySearchOpts, search_params};
use crate::daemon;

/// Keep watching the search on screen under `name`, read as it was run.
#[tauri::command]
pub async fn monitors_add(
    name: String,
    source: String,
    filter: Option<String>,
    strict_everything: Option<bool>,
    search_opts: Option<QuerySearchOpts>,
    natural_sort: Option<bool>,
) -> Result<Value, String> {
    let mut params = search_params(
        &source,
        filter.as_deref(),
        strict_everything,
        search_opts,
        natural_sort,
    )?;
    params["name"] = json!(name);
    daemon::ask("monitors.add", params).await
}

/// Every monitor and how many new files it has.
#[tauri::command]
pub async fn monitors_list() -> Result<Value, String> {
    daemon::ask("monitors.list", json!({})).await
}

/// The files new to a monitor since it was last opened, then marked seen.
#[tauri::command]
pub async fn monitors_open(name: String) -> Result<Value, String> {
    daemon::ask("monitors.open", json!({ "name": name })).await
}

#[tauri::command]
pub async fn monitors_delete(name: String) -> Result<Value, String> {
    daemon::ask("monitors.delete", json!({ "name": name })).await
}
