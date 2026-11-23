//! Build 9 (TASK-051): snapshots. The indexer keeps them beside its index
//! (`snapshots.*`) and runs the searches; the app only asks. A snapshot is a
//! list of a person's files: kept on this machine, none taken while Privacy
//! Mode is on (the indexer's to refuse).

use serde_json::{Value, json};

use super::query::{QuerySearchOpts, search_params};
use crate::daemon;

/// Keep what the search on screen finds now under `name`, read as it was
/// run (the same parameters `query_stats` takes).
#[tauri::command]
pub async fn snapshots_take(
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
    daemon::ask("snapshots.take", params).await
}

/// Every snapshot kept, by name, without its files.
#[tauri::command]
pub async fn snapshots_list() -> Result<Value, String> {
    daemon::ask("snapshots.list", json!({})).await
}

/// What was added, what is gone and what changed since the snapshot.
#[tauri::command]
pub async fn snapshots_compare(name: String) -> Result<Value, String> {
    daemon::ask("snapshots.compare", json!({ "name": name })).await
}

#[tauri::command]
pub async fn snapshots_delete(name: String) -> Result<Value, String> {
    daemon::ask("snapshots.delete", json!({ "name": name })).await
}
