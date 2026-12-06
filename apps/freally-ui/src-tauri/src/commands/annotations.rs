//! Build 8 (TASK-044 to TASK-046): tags, notes and collections. The
//! indexer keeps them beside its index (`annotations.*`, `collections.*`);
//! the app only asks, and what can be stored is the indexer's to decide.
//! Nothing here touches a file on disk: a tag, a note or a place in a
//! collection is written beside the index, never into the file.

use serde_json::{Value, json};

use crate::daemon;

/// What each of `paths` carries, and every tag and collection in use.
#[tauri::command]
pub async fn annotations_get(paths: Vec<String>) -> Result<Value, String> {
    daemon::ask("annotations.get", json!({ "paths": paths })).await
}

/// Add `add` to every file in `paths` and take `remove` away.
#[tauri::command]
pub async fn annotations_tags(
    paths: Vec<String>,
    add: Vec<String>,
    remove: Vec<String>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    daemon::ask_void(
        "annotations.tags",
        json!({ "paths": paths, "add": add, "remove": remove }),
    )
    .await
}

/// Set the file's note; an empty one takes it away.
#[tauri::command]
pub async fn annotations_note(path: String, note: String) -> Result<(), String> {
    crate::remote::local_files_only()?;
    daemon::ask_void("annotations.note", json!({ "path": path, "note": note })).await
}

/// Add `paths` to the collection `name`, making it if it is new.
#[tauri::command]
pub async fn collections_add(name: String, paths: Vec<String>) -> Result<(), String> {
    crate::remote::local_files_only()?;
    daemon::ask_void("collections.add", json!({ "name": name, "paths": paths })).await
}

/// Take `paths` out of the collection `name`.
#[tauri::command]
pub async fn collections_remove(name: String, paths: Vec<String>) -> Result<(), String> {
    crate::remote::local_files_only()?;
    daemon::ask_void(
        "collections.remove",
        json!({ "name": name, "paths": paths }),
    )
    .await
}

#[tauri::command]
pub async fn collections_rename(from: String, to: String) -> Result<(), String> {
    daemon::ask_void("collections.rename", json!({ "from": from, "to": to })).await
}

/// Delete a collection; its files are untouched.
#[tauri::command]
pub async fn collections_delete(name: String) -> Result<(), String> {
    daemon::ask_void("collections.delete", json!({ "name": name })).await
}
