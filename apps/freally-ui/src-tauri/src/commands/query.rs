//! Query commands routed through the real `freally-indexd` RPC.
//!
//! - `query_parse` stays in-process — tokenization runs at keystroke
//!   rate and the daemon round-trip would dominate the budget.
//! - `query_run` returns a handle synchronously and streams results
//!   via Tauri events `query:batch` / `query:done` (the daemon emits
//!   them; `daemon.rs` re-emits each notification onto the Tauri
//!   bus).
//! - `query_cancel` and `query_lens_timings` route to the daemon.

use freally_query::{ParseOpts as RealParseOpts, ParseReport, parse_to_report_with};
use serde::{Deserialize, Serialize};

use crate::daemon;

#[derive(Debug, Clone, Deserialize)]
pub struct ParseOpts {
    pub strict_everything: bool,
    /// Search › Enable Regex: the box reads the search as the daemon will,
    /// one pattern, or its highlighting would mark a regex up as words.
    #[serde(default)]
    pub regex: bool,
}

/// Hard cap on query source length. Anything larger is rejected at the
/// boundary so a hostile deep-link or paste cannot DoS the parser.
pub const MAX_QUERY_SOURCE_LEN: usize = 64_000;

/// Truncate a query to [`MAX_QUERY_SOURCE_LEN`], on a character
/// boundary.
///
/// Three commands take a query string, and this was written out at each
/// of them. The backtrack is the kind of loop that gets an off-by-one
/// fix in one copy and not the others.
fn bound_source(source: &str) -> &str {
    if source.len() <= MAX_QUERY_SOURCE_LEN {
        return source;
    }
    let mut end = MAX_QUERY_SOURCE_LEN;
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    &source[..end]
}

/// The search box's report, read as the indexer reads the search: with the
/// saved macros (Build 9, TASK-050), so a macro is never marked unknown.
#[tauri::command]
pub fn query_parse(
    source: String,
    opts: ParseOpts,
    store: tauri::State<'_, crate::commands::settings::SettingsStore>,
) -> ParseReport {
    let bounded = bound_source(&source);
    let real_opts = RealParseOpts {
        strict_everything: opts.strict_everything,
        regex: opts.regex,
    };
    parse_to_report_with(bounded, real_opts, &saved_macros(&store))
}

/// The macros as the settings keep them; none when there are none or the
/// list cannot be read (it was checked when it was kept).
fn saved_macros(store: &crate::commands::settings::SettingsStore) -> freally_query::Macros {
    let list = store
        .state
        .lock()
        .ok()
        .and_then(|s| s.extras.get("macros").cloned());
    list.and_then(|v| serde_json::from_value::<Vec<freally_query::Macro>>(v).ok())
        .and_then(|l| freally_query::Macros::new(&l).ok())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRunHandle {
    pub handle: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct PerLensLimits {
    pub filename: u32,
    pub content: u32,
    pub audio: u32,
    pub similarity: u32,
}

/// The match-mode flags the UI sends alongside every query.
///
/// Tauri silently drops invoke arguments the command does not declare,
/// so these need a landing spot here even though the command does
/// nothing but forward them. SRC-M23 sent them from TypeScript and
/// taught the daemon's `QueryRunParams` to read them, but nothing in
/// between ever carried them, so every flag reached the executor as its
/// `serde(default)` and the whole `Search →` menu moved a checkmark and
/// changed nothing.
///
/// The field names are the daemon's wire names, not the settings keys —
/// `query.ts` does that rename on the way out, which is why this struct
/// can be forwarded wholesale rather than field-by-field.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct QuerySearchOpts {
    pub match_case: bool,
    pub whole_word: bool,
    pub match_path: bool,
    pub match_diacritics: bool,
    pub match_phonetic: bool,
    pub ignore_punctuation: bool,
    pub ignore_whitespace: bool,
    /// Search › Enable Regex. A parse option on the daemon's side rather
    /// than a match mode, carried here with the flags all the same: this
    /// struct is what crosses from the page, and a field it does not
    /// declare is dropped without a word (found 2026-11-17).
    pub regex: bool,
    /// Build 9 (TASK-053): the person agreed to a checksum that reads more
    /// than is read without asking.
    pub wide_checksums_ok: bool,
}

/// What a search asks the daemon, the same for the search and for its
/// statistics: a summary computed under other parameters would describe a
/// different set of files than the one on screen. A snapshot (Build 9)
/// keeps the search as it was run, so it asks with the same.
pub(crate) fn search_params(
    source: &str,
    filter: Option<&str>,
    strict_everything: Option<bool>,
    search_opts: Option<QuerySearchOpts>,
    natural_sort: Option<bool>,
) -> Result<serde_json::Value, String> {
    let mut params =
        serde_json::to_value(search_opts.unwrap_or_default()).map_err(|e| e.to_string())?;
    params["source"] = serde_json::json!(bound_source(source));
    // The kinds (Filters toolbar, sidebar, Search menu), read apart from
    // the source so Enable Regex never reads them as part of its pattern.
    params["filter"] = serde_json::json!(bound_source(filter.unwrap_or_default()));
    params["strict_everything"] = serde_json::json!(strict_everything.unwrap_or(false));
    // SRC-M24. Absent means on, matching both the setting's default and
    // `SortSpec::default()`; sending `false` here is what actually turns
    // the daemon's natural comparator off for `freally search --json`.
    params["natural_sort"] = serde_json::json!(natural_sort.unwrap_or(true));
    Ok(params)
}

#[tauri::command]
pub async fn query_run(
    source: String,
    filter: Option<String>,
    strict_everything: Option<bool>,
    per_lens_limits: Option<PerLensLimits>,
    search_opts: Option<QuerySearchOpts>,
    natural_sort: Option<bool>,
    property_columns: Option<Vec<String>>,
) -> Result<QueryRunHandle, String> {
    let daemon = daemon::require()?;
    let mut params = search_params(
        &source,
        filter.as_deref(),
        strict_everything,
        search_opts,
        natural_sort,
    )?;
    if let Some(limits) = per_lens_limits {
        params["per_lens_limits"] = serde_json::json!({
            "filename": limits.filename,
            "content": limits.content,
            "audio": limits.audio,
            "similarity": limits.similarity,
        });
    }
    // SRC-N06. Only the property columns actually on screen; a profile
    // with none sends an empty list, and the daemon then never touches
    // the property cache for this query.
    params["property_columns"] = serde_json::json!(property_columns.unwrap_or_default());
    let res: freally_rpc::QueryRunHandle = daemon
        .ask("query.run", params)
        .await
        .map_err(|e| e.to_string())?;
    Ok(QueryRunHandle { handle: res.handle })
}

/// SRC-N07 — the statistics popover's data.
///
/// Takes the same parameters `query_run` does because it answers about
/// the same set: the match mode changes what matched, so a summary
/// computed under a different one would describe a different search.
#[tauri::command]
pub async fn query_stats(
    source: String,
    filter: Option<String>,
    strict_everything: Option<bool>,
    search_opts: Option<QuerySearchOpts>,
    natural_sort: Option<bool>,
) -> Result<freally_rpc::ResultStats, String> {
    let daemon = daemon::require()?;
    let params = search_params(
        &source,
        filter.as_deref(),
        strict_everything,
        search_opts,
        natural_sort,
    )?;
    daemon
        .ask("query.stats", params)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn query_cancel(handle: String) -> Result<(), String> {
    let daemon = daemon::require()?;
    daemon
        .ask_void("query.cancel", serde_json::json!({ "handle": handle }))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn query_lens_timings(handle: String) -> Result<freally_rpc::LensTimings, String> {
    let daemon = daemon::require()?;
    daemon
        .ask(
            "query.lens_timings",
            serde_json::json!({ "handle": handle }),
        )
        .await
        .map_err(|e| e.to_string())
}
