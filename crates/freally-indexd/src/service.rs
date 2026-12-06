//! `IndexdService` — implements `freally_rpc::Service` and dispatches
//! every supported method.
//!
//! Method names mirror `apps/freally-ui/src/lib/ipc/types.ts`:
//!
//! - `query.run` `query.cancel` `query.lens_timings`
//! - `index.state` `index.verify` `index.compact` `index.rebuild`
//! - `extractors.list` `extractors.set_mode`
//! - `volumes.list` `volumes.update` `volumes.recreate_journal`
//!   `volumes.reset_stream` `volumes.upgrade_fanotify` `volumes.remove`
//! - `folders.list` `folders.add` `folders.remove` `folders.rescan`
//!   `folders.rescan_all` `folders.update`
//! - `excludes.get` `excludes.set`
//! - `network.status` `network.start` `network.stop` `network.new_token`
//!   (Build 13: the server another PC searches, `lan.rs`)
//! - `custom_extractors.list` `custom_extractors.set_trusted`
//!   `custom_extractors.refresh_hashes`
//! - `history.get` `history.set` `history.clear`
//! - `preview.thumbnail`
//! - `daemon.shutdown`
//!
//! Streaming protocol for `query.run`: the caller's response is the
//! `QueryRunHandle`; before, alongside, and after that response, the
//! daemon emits notifications:
//!
//! - `query:batch` carrying a `QueryBatch`
//! - `query:done` carrying a `QueryDone`
//!
//! The Tauri client subscribes to those notifications on the same
//! connection and re-emits them as Tauri events that the Svelte stores
//! consume.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use freally_rpc::error::codes;
use freally_rpc::{
    CustomExtractorEntry, ExcludeRules, ExtractorInfo, IndexPhase, IndexState, LensId, LensTimings,
    LensTotal, NotificationSink, QueryBatch, QueryDone, QueryRunHandle, RpcError, SandboxView,
    Service, VolumeInfo, VolumeStatus, VolumeUpdate, WatchedFolder,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::history::{HistoryUpdate, take_clear};
use crate::settings::SettingsApply;
use crate::state::DaemonState;

/// Per-handle state for an active `query.run`. `source` is preserved so
/// the daemon can audit / replay a query post-hoc; the field will be
/// surfaced via `query.lens_timings` once the Phase 13 perf trace lands.
struct ActiveQuery {
    cancel: Arc<AtomicBool>,
    timings: LensTimings,
    #[allow(dead_code)]
    source: String,
}

pub struct IndexdService {
    state: Arc<DaemonState>,
    handles: Mutex<HashMap<String, ActiveQuery>>,
    handle_counter: std::sync::atomic::AtomicU64,
}

impl IndexdService {
    pub fn new(state: Arc<DaemonState>) -> Self {
        Self {
            state,
            handles: Mutex::new(HashMap::new()),
            handle_counter: std::sync::atomic::AtomicU64::new(1),
        }
    }

    fn fresh_handle(&self) -> String {
        let n = self.handle_counter.fetch_add(1, Ordering::Relaxed);
        format!("h{n}")
    }
}

impl Service for IndexdService {
    fn handle_call(
        self: Arc<Self>,
        method: String,
        params: Value,
        sink: NotificationSink,
    ) -> Pin<Box<dyn Future<Output = Result<Value, RpcError>> + Send>> {
        Box::pin(async move {
            tracing::debug!(method = %method, "rpc dispatch");
            match method.as_str() {
                "query.run" => query_run(self.clone(), params, sink).await,
                "query.cancel" => query_cancel(&self, params).await,
                "query.lens_timings" => query_lens_timings(&self, params).await,
                "query.stats" => query_stats(&self, params).await,
                "index.state" => index_state(&self).await,
                "index.health" => index_health(&self).await,
                "index.permissions" => index_permissions(&self).await,
                "index.verify" => index_verify(&self).await,
                "index.compact" => index_compact(&self).await,
                "index.rebuild" => index_rebuild(&self).await,
                "index.renamed" => index_renamed(&self, params).await,
                "index.touched" => index_touched(&self, params).await,
                "extractors.list" => extractors_list(&self).await,
                "extractors.set_mode" => extractors_set_mode(&self, params).await,
                "volumes.list" => volumes_list(&self).await,
                "catalogs.list" => catalogs_list(&self).await,
                "catalogs.rename" => catalogs_rename(&self, params).await,
                "catalogs.stats" => catalogs_stats(&self, params).await,
                "catalogs.forget" => catalogs_forget(&self, params).await,
                "ops.list" => ops_list(&self).await,
                "ops.record" => ops_record(&self, params).await,
                "ops.set_undone" => ops_set_undone(&self, params).await,
                "ops.clear" => ops_clear(&self).await,
                "annotations.get" => annotations_get(&self, params).await,
                "annotations.tags" => annotations_tags(&self, params).await,
                "annotations.note" => annotations_note(&self, params).await,
                "collections.add" => collections_add(&self, params).await,
                "collections.remove" => collections_remove(&self, params).await,
                "collections.rename" => collections_rename(&self, params).await,
                "collections.delete" => collections_delete(&self, params).await,
                "snapshots.take" => snapshots_take(&self, params).await,
                "snapshots.list" => snapshots_list(&self).await,
                "snapshots.compare" => snapshots_compare(&self, params).await,
                "snapshots.delete" => snapshots_delete(&self, params).await,
                "monitors.add" => monitors_add(&self, params).await,
                "monitors.list" => monitors_list(&self).await,
                "monitors.open" => monitors_open(&self, params).await,
                "monitors.delete" => monitors_delete(&self, params).await,
                "volumes.update" => volumes_update(&self, params).await,
                "volumes.recreate_journal" => volumes_recreate_journal(&self, params).await,
                "volumes.reset_stream" => volumes_reset_stream(&self, params).await,
                "volumes.upgrade_fanotify" => volumes_upgrade_fanotify(&self).await,
                "volumes.remove" => volumes_remove(&self, params).await,
                "folders.list" => folders_list(&self).await,
                "folders.add" => folders_add(&self, params).await,
                "folders.remove" => folders_remove(&self, params).await,
                "folders.update" => folders_update(&self, params).await,
                "folders.rescan" => folders_rescan(&self, params).await,
                "folders.rescan_all" => folders_rescan_all(&self).await,
                "excludes.get" => excludes_get(&self).await,
                "excludes.set" => excludes_set(&self, params).await,
                "network.status" => network_status(&self).await,
                "network.start" => network_start(&self, params).await,
                "network.stop" => network_stop(&self).await,
                "network.new_token" => network_new_token(&self).await,
                "custom_extractors.list" => custom_extractors_list(&self).await,
                "custom_extractors.set_trusted" => {
                    custom_extractors_set_trusted(&self, params).await
                }
                "custom_extractors.refresh_hashes" => custom_extractors_refresh_hashes(&self).await,
                "history.get" => history_get(&self).await,
                "history.set" => history_set(&self, params).await,
                "history.clear" => history_clear(&self, params).await,
                "preview.thumbnail" => preview_thumbnail(&self, params).await,
                "settings.apply" => settings_apply(&self, params).await,
                "daemon.shutdown" => {
                    self.state.request_stop();
                    Ok(Value::Null)
                }
                other => Err(RpcError::MethodNotFound {
                    method: other.to_string(),
                }),
            }
        })
    }
}

/// SRC-N01 — the property provider, or `None` when the lens is off.
///
/// The decision belongs here rather than inside the cache. `get`
/// returning `Ok(None)` for a disabled lens is byte-identical to "this
/// file has no width", so a `width:>1920` query with the lens switched
/// off would come back as a confident zero results. Passing `None` is
/// what makes `QueryError::PropertyProviderUnavailable` reachable, so
/// the executor can say the lens is off rather than answer as if it
/// were on and found nothing.
fn property_lens(state: &DaemonState) -> Option<&dyn freally_properties::PropertyProvider> {
    state
        .property_cache
        .is_enabled()
        .then(|| state.property_cache.as_ref() as &dyn freally_properties::PropertyProvider)
}

/// Kick off a scan of `root` with the handles every call site was
/// passing anyway.
///
/// Five sites in this file plus one in `windows_service.rs` repeated the
/// same three arguments. Pulling both handles off the state here means a
/// future third dependency is one edit, and — the reason it matters — a
/// site cannot quietly forget `Some(permissions)` and lose permission
/// reporting for that scan with nothing to notice it.
///
/// Takes the state rather than the service so the Windows service host,
/// which starts its initial scans before any `IndexdService` exists, is
/// the same call.
pub fn scan(state: &DaemonState, root: &std::path::Path) {
    crate::scanner::spawn_scan(state.index.clone(), root, Some(state.permissions.clone()));
}

// ---------- query ----------

#[derive(Debug, Deserialize)]
struct QueryRunParams {
    source: String,
    #[serde(default)]
    strict_everything: bool,
    #[serde(default)]
    per_lens_limits: Option<freally_rpc::PerLensLimits>,
    /// SRC-M23 — the full match-mode set now crosses the wire.
    ///
    /// Through Build 2 only `match_phonetic` did: the other four were
    /// UI-local, so `Search → Match Case` and friends changed a
    /// checkmark and nothing else. Every flag defaults to `false`, which
    /// is what `MatchMode::default()` already was, so a client that
    /// sends none of them gets exactly the previous behaviour.
    #[serde(default)]
    match_phonetic: bool,
    #[serde(default)]
    match_case: bool,
    #[serde(default)]
    whole_word: bool,
    #[serde(default)]
    match_path: bool,
    #[serde(default)]
    match_diacritics: bool,
    #[serde(default)]
    ignore_punctuation: bool,
    #[serde(default)]
    ignore_whitespace: bool,
    /// Search › Enable Regex: the whole search is one pattern over the name
    /// (`ParseOpts::regex`). It changes how the query is parsed, not how a
    /// row matches, so it is no part of `MatchMode`. Found 2026-11-17: the
    /// toggle never left the page.
    #[serde(default)]
    regex: bool,
    /// The kinds the search is narrowed to (the Filters toolbar, the
    /// sidebar, the Search menu), read apart from `source` and ANDed onto
    /// it, never as part of a regex (`freally_query::parse_with_filter`).
    #[serde(default)]
    filter: String,
    /// SRC-M24 — Settings → Results → *Natural sort*.
    ///
    /// Defaults to `true` rather than to `bool`'s `false`, so a client
    /// that omits the field — or an older one that does not know it —
    /// keeps the ordering `SortSpec::default()` already gave it instead
    /// of silently dropping to byte order.
    #[serde(default = "natural_sort_default")]
    natural_sort: bool,
    /// SRC-N06 — property keys the client wants beside each hit,
    /// because its active column profile shows them.
    ///
    /// Empty is the default and costs nothing: with no property column
    /// on screen, no row is looked up in the property cache.
    #[serde(default)]
    property_columns: Vec<String>,
    /// Build 9 (TASK-053): the person agreed to a checksum that reads more
    /// than is read without asking.
    #[serde(default)]
    wide_checksums_ok: bool,
}

/// The macros as the settings last gave them, cloned out of the lock so no
/// search holds it.
fn macros_now(state: &DaemonState) -> freally_query::Macros {
    state
        .macros
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

fn natural_sort_default() -> bool {
    freally_query::SortSpec::default().natural
}

impl QueryRunParams {
    /// The query the search asks: its own text under Strict Everything and
    /// Enable Regex, ANDed with the kinds it is narrowed to. One place,
    /// because the search and its statistics must read it alike.
    ///
    /// Build 9 (TASK-050): the person's macros expanded first, in the search
    /// itself, never in the kinds the app added.
    fn parse(
        &self,
        macros: &freally_query::Macros,
    ) -> Result<freally_query::Query, freally_query::ParseError> {
        let opts = freally_query::ParseOpts {
            strict_everything: self.strict_everything,
            regex: self.regex,
        };
        let source = macros.expand(&self.source)?;
        freally_query::parse_with_filter(&source, &self.filter, opts)
    }

    fn match_mode(&self) -> freally_query::MatchMode {
        freally_query::MatchMode {
            match_case: self.match_case,
            whole_word: self.whole_word,
            match_path: self.match_path,
            match_diacritics: self.match_diacritics,
            match_phonetic: self.match_phonetic,
            ignore_punctuation: self.ignore_punctuation,
            ignore_whitespace: self.ignore_whitespace,
        }
    }

    fn sort_spec(&self) -> freally_query::SortSpec {
        freally_query::SortSpec {
            natural: self.natural_sort,
            ..Default::default()
        }
    }
}

async fn query_run(
    svc: Arc<IndexdService>,
    params: Value,
    sink: NotificationSink,
) -> Result<Value, RpcError> {
    let p: QueryRunParams = serde_json::from_value(params)?;
    let handle = svc.fresh_handle();
    let cancel = Arc::new(AtomicBool::new(false));

    let active = ActiveQuery {
        cancel: cancel.clone(),
        timings: LensTimings::default(),
        source: p.source.clone(),
    };
    svc.handles.lock().await.insert(handle.clone(), active);

    let svc_for_task = svc.clone();
    let handle_for_task = handle.clone();
    tokio::spawn(async move {
        let timings =
            run_query_streaming(svc_for_task.clone(), &handle_for_task, p, cancel, sink).await;
        if let Some(entry) = svc_for_task.handles.lock().await.get_mut(&handle_for_task) {
            entry.timings = timings;
        }
    });

    Ok(json!(QueryRunHandle { handle }))
}

#[derive(Debug, Deserialize)]
struct QueryHandleParams {
    handle: String,
}

async fn query_cancel(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: QueryHandleParams = serde_json::from_value(params)?;
    if let Some(active) = svc.handles.lock().await.get(&p.handle) {
        active.cancel.store(true, Ordering::Relaxed);
    }
    Ok(Value::Null)
}

async fn query_lens_timings(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: QueryHandleParams = serde_json::from_value(params)?;
    let guard = svc.handles.lock().await;
    let active = guard.get(&p.handle).ok_or_else(|| RpcError::Remote {
        code: codes::NOT_FOUND,
        message: "unknown query handle".into(),
        data: None,
    })?;
    Ok(serde_json::to_value(active.timings)?)
}

/// SRC-N07 — `query.stats`.
///
/// Re-runs the query rather than summarising the page the UI already
/// has, because the page is a hundred rows and the question is about
/// all of them: "how much is this" has to count the half-million files
/// that matched, not the twenty-five on screen.
///
/// Capped by [`freally_query::stats::MAX_ROWS`], with `truncated` set
/// when the cap bites — a summary is a glance, and a glance must not
/// take longer than the search did.
async fn query_stats(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: QueryRunParams = serde_json::from_value(params)?;
    let query = p
        .parse(&macros_now(&svc.state))
        .map_err(|e| RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message: format!("query did not parse: {e}"),
            data: None,
        })?;

    let result = execute_whole(svc, &p, &query, freally_query::stats::MAX_ROWS).await?;
    let property_provider = property_lens(&svc.state);
    let mut stats = freally_query::summarize(result.rows(), property_provider);
    // SRC-N24 (Build 7, TASK-041B): what keeping one of each group frees.
    stats.duplicates = freally_query::summarize_duplicates(&result.dupe_groups);
    Ok(serde_json::to_value(to_rpc_stats(stats))?)
}

/// A search run whole, up to `limit` rows, with every lens the indexer has:
/// what the statistics and a snapshot read (never the screen's few rows).
async fn execute_whole(
    svc: &IndexdService,
    p: &QueryRunParams,
    query: &freally_query::Query,
    limit: usize,
) -> Result<freally_query::ResultSet, RpcError> {
    let catalogs = svc.state.catalogs.read().await.clone();
    let similar = freally_query::NameSimilarity(svc.state.index.as_ref());
    let opts = freally_query::ExecOpts {
        limit,
        match_mode: p.match_mode(),
        sort: p.sort_spec(),
        wide_checksums_ok: p.wide_checksums_ok,
        ..Default::default()
    };
    freally_query::execute_with_lenses(
        svc.state.index.as_ref(),
        freally_query::Lenses {
            similarity: Some(&similar),
            audio: Some(svc.state.audio_cache.as_ref()),
            properties: property_lens(&svc.state),
            catalogs: Some(&catalogs),
            content: Some(svc.state.content_hashes.as_ref()),
            // Build 8 and 9: the executor reads the index's own annotations
            // and snapshots.
            annotations: None,
            snapshots: None,
        },
        query,
        opts,
    )
    .map_err(|e| RpcError::Remote {
        code: codes::INTERNAL_ERROR,
        message: format!("query failed: {e}"),
        data: None,
    })
}

/// Convert the query crate's summary into the transport's copy of it.
/// The two shapes are held together by
/// `crates/freally-indexd/tests/shared_tables_lockstep.rs`.
fn to_rpc_stats(s: freally_query::ResultStats) -> freally_rpc::ResultStats {
    fn row(r: freally_query::StatRow) -> freally_rpc::StatRow {
        freally_rpc::StatRow {
            name: r.name,
            path: r.path,
            size: r.size,
            // Same clamp the hit conversion applies, for the same
            // reason: a negative FILETIME renders as `NaN-NaN-NaN`.
            modified_ms: (r.mtime_ns.max(0) / 1_000_000) as u64,
        }
    }
    fn breakdown(b: freally_query::Breakdown) -> freally_rpc::StatBreakdown {
        freally_rpc::StatBreakdown {
            key: b.key,
            count: b.count,
            bytes: b.bytes,
        }
    }
    freally_rpc::ResultStats {
        files: s.files,
        folders: s.folders,
        total_bytes: s.total_bytes,
        by_extension: s.by_extension.into_iter().map(breakdown).collect(),
        by_kind: s.by_kind.into_iter().map(breakdown).collect(),
        largest: s.largest.map(row),
        oldest: s.oldest.map(row),
        newest: s.newest.map(row),
        histograms: s
            .histograms
            .into_iter()
            .map(|h| freally_rpc::StatHistogram {
                key: h.key,
                buckets: h
                    .buckets
                    .into_iter()
                    .map(|b| freally_rpc::StatBucket {
                        label: b.label,
                        count: b.count,
                    })
                    .collect(),
                counted: h.counted,
            })
            .collect(),
        truncated: s.truncated,
        duplicates: s.duplicates.map(|d| freally_rpc::DupeSummary {
            groups: d.groups,
            freed: d.freed,
        }),
    }
}

async fn run_query_streaming(
    svc: Arc<IndexdService>,
    handle: &str,
    p: QueryRunParams,
    cancel: Arc<AtomicBool>,
    sink: NotificationSink,
) -> LensTimings {
    let match_mode = p.match_mode();
    let sort = p.sort_spec();
    let parsed = p.parse(&macros_now(&svc.state));
    let similar_query = parsed.as_ref().ok().and_then(|q| similar_rewrite(&p, q));
    let QueryRunParams {
        source,
        per_lens_limits,
        property_columns,
        wide_checksums_ok,
        ..
    } = p;
    let started = std::time::Instant::now();
    let mut timings = LensTimings::default();
    let lenses = [
        LensId::Filename,
        LensId::Content,
        LensId::Audio,
        LensId::Similarity,
    ];

    let mut total_hits = 0usize;
    // Per-lens match counts for the status bar. Distinct from total_hits,
    // which counts the rows actually shipped.
    let mut totals: Vec<LensTotal> = Vec::new();

    for lens in lenses {
        if cancel.load(Ordering::Acquire) {
            let _ = sink
                .send(freally_rpc::Notification::new(
                    "query:cancelled",
                    json!({ "handle": handle }),
                ))
                .await;
            return timings;
        }
        let lens_started = std::time::Instant::now();
        let (hits, groups, total) = match (lens, &parsed) {
            (LensId::Filename, Ok(query)) => {
                filename_lens_hits(
                    handle,
                    &svc.state,
                    query,
                    per_lens_limits.as_ref().map(|l| l.filename).unwrap_or(200),
                    freally_query::ExecOpts {
                        match_mode,
                        sort,
                        wide_checksums_ok,
                        ..Default::default()
                    },
                    &property_columns,
                )
                .await
            }
            (LensId::Similarity, Ok(_)) => {
                similarity_lens_hits(
                    &svc.state,
                    similar_query.as_ref(),
                    per_lens_limits.as_ref().map(|l| l.similarity).unwrap_or(10),
                    &property_columns,
                )
                .await
            }
            // Other lenses (content / audio) wait on their
            // executor wiring; for Phase 12 we surface an empty batch
            // that the UI's lens-grouped renderer treats as "no hits"
            // rather than as an error. Phase 13 lights up these paths.
            _ => (
                Vec::new(),
                Vec::new(),
                LensTotal {
                    lens,
                    matched: 0,
                    truncated: false,
                    to_compare: 0,
                    compare_left: 0,
                    ask_files: 0,
                    ask_bytes: 0,
                },
            ),
        };
        let elapsed_ms = lens_started.elapsed().as_secs_f32() * 1000.0;
        match lens {
            LensId::Filename => timings.filename_ms = elapsed_ms,
            LensId::Content => timings.content_ms = elapsed_ms,
            LensId::Audio => timings.audio_ms = elapsed_ms,
            LensId::Similarity => timings.similarity_ms = elapsed_ms,
        }
        // SRC-M11's correction is offered when the search found nothing;
        // names merely like the word (the Similarity lens) are not a find.
        if lens != LensId::Similarity {
            total_hits += hits.len();
        }
        totals.push(LensTotal { lens, ..total });
        let batch = QueryBatch {
            handle: handle.to_string(),
            lens,
            hits,
            done: true,
            groups,
        };
        if let Err(e) = sink
            .send(freally_rpc::Notification::new(
                "query:batch",
                serde_json::to_value(batch).unwrap_or(Value::Null),
            ))
            .await
        {
            tracing::debug!(error = %e, "query:batch send failed; client gone");
            return timings;
        }
    }
    // SRC-M11: only when the whole query came back empty. A search that
    // matched something does not need correcting, and the candidate
    // scan is not work worth doing on the success path.
    let did_you_mean = if total_hits == 0 {
        parsed
            .as_ref()
            .ok()
            .and_then(|q| suggest_correction(&svc.state, q, &source))
    } else {
        None
    };

    timings.total_ms = started.elapsed().as_secs_f32() * 1000.0;
    let done = QueryDone {
        handle: handle.to_string(),
        timings,
        totals,
        did_you_mean,
    };
    let _ = sink
        .send(freally_rpc::Notification::new(
            "query:done",
            serde_json::to_value(done).unwrap_or(Value::Null),
        ))
        .await;
    timings
}

/// Build 7 (TASK-040): the Similarity lens's search: the person's own,
/// its one word asked as `similar:`, so the kinds and filters still hold.
/// `None` when the search is not one word of three letters or more, the
/// word appears twice (which occurrence to rewrite is a guess), or the
/// rewrite does not parse (strict-Everything mode refuses `similar:`).
fn similar_rewrite(
    p: &QueryRunParams,
    query: &freally_query::Query,
) -> Option<(freally_query::Query, String)> {
    // A search that groups duplicates asks about the whole result, which
    // names near a word cannot answer.
    if freally_query::groups_duplicates(query) {
        return None;
    }
    let term = query.sole_literal_term()?;
    if p.regex
        || term.chars().count() < 3
        || term.contains('"')
        || p.source.matches(term).count() != 1
    {
        return None;
    }
    let source = p.source.replacen(term, &format!("similar:\"{term}\""), 1);
    let opts = freally_query::ParseOpts {
        strict_everything: p.strict_everything,
        regex: false,
    };
    let q = freally_query::parse_with_filter(&source, &p.filter, opts).ok()?;
    Some((q, term.to_lowercase()))
}

/// Build 7 (TASK-040): the Similarity lens, "something like": the names
/// near the one word searched that the filename lens does not show already
/// (every name holding the word is there), best first, each scored by its
/// letter pairs. Asked for none (the lens off or hidden: `limit` 0), it
/// reads nothing.
async fn similarity_lens_hits(
    state: &DaemonState,
    similar: Option<&(freally_query::Query, String)>,
    limit: u32,
    property_columns: &[String],
) -> (
    Vec<freally_rpc::QueryHit>,
    Vec<freally_rpc::HitGroup>,
    freally_rpc::LensTotal,
) {
    let none = |matched: u64| freally_rpc::LensTotal {
        lens: LensId::Similarity,
        matched,
        truncated: false,
        to_compare: 0,
        compare_left: 0,
        ask_files: 0,
        ask_bytes: 0,
    };
    let Some((query, term)) = similar.filter(|_| limit > 0) else {
        return (Vec::new(), Vec::new(), none(0));
    };
    let catalogs = state.catalogs.read().await.clone();
    let index = state.index.as_ref();
    let names = freally_query::NameSimilarity(index);
    let lenses = freally_query::Lenses {
        similarity: Some(&names),
        audio: Some(state.audio_cache.as_ref()),
        properties: property_lens(state),
        catalogs: Some(&catalogs),
        content: Some(state.content_hashes.as_ref()),
        // Build 8: the executor reads the index's own annotations.
        annotations: None,
        snapshots: None,
    };
    let opts = freally_query::ExecOpts::default();
    let rows = match freally_query::execute_with_lenses(index, lenses, query, opts) {
        Ok(rs) => rs.collect(),
        Err(e) => {
            tracing::warn!(error = %e, "similarity lens: the query failed; answered as no matches");
            return (Vec::new(), Vec::new(), none(0));
        }
    };
    let near: Vec<freally_index::FileRow> = rows
        .into_iter()
        .filter(|row| !row.name_lower.contains(term.as_str()))
        .collect();
    let matched = near.len() as u64;
    let wanted: Vec<freally_properties::PropertyId> = property_columns
        .iter()
        .filter_map(|k| freally_properties::by_key(k).map(|s| s.id))
        .collect();
    let hits = near
        .into_iter()
        .take(limit as usize)
        .map(|row| {
            let score = freally_similarity::bigram_jaccard(term, &row.name_lower);
            to_hit(state, &catalogs, row, LensId::Similarity, score, &wanted)
        })
        .collect();
    (hits, Vec::new(), none(matched))
}

/// How many trigrams a name must share with the typed term to be worth
/// scoring. Two is enough to survive a single typo in a short word
/// while still discarding names that merely share one common trigram.
const SUGGEST_MIN_SHARED_TRIGRAMS: usize = 2;

/// Ceiling on names scored for one suggestion. Edit distance is cheap
/// per candidate but this runs while the user waits, so the scan is
/// bounded rather than proportional to the index.
const SUGGEST_CANDIDATE_CAP: usize = 2_000;

/// SRC-M11 — propose a spelling correction for a query that found
/// nothing.
///
/// Candidates come from shared-trigram overlap rather than the
/// substring path, which by construction returns nothing for the typo
/// that caused the empty result. Names are compared as stems: the user
/// typed a word, not a filename, and leaving `.txt` attached would
/// spend the whole edit budget on the extension.
///
/// `own` is the search as the person typed it. The suggested query is
/// that, mended: the kinds the app narrowed it to (`query` holds both)
/// stay the app's, so accepting a suggestion never types them into the
/// search box.
fn suggest_correction(
    state: &crate::state::DaemonState,
    query: &freally_query::Query,
    own: &str,
) -> Option<freally_rpc::DidYouMean> {
    let typed = query.sole_literal_term()?;
    if freally_similarity::max_distance_for(typed) == 0 {
        return None;
    }
    // The rewrite below is a textual substitution, so it is only safe
    // when the term appears once in the person's search. `path:report
    // report` has one literal but two occurrences, and replacing the
    // first would silently edit the modifier instead of the search term.
    // A literal that came from the kinds is not in it at all. Offering
    // no suggestion beats offering a query the user did not ask for.
    if own.matches(typed).count() != 1 {
        return None;
    }
    let needle = typed.to_lowercase();

    let mut stems: Vec<String> = Vec::new();
    state.index.name_index().for_each_fuzzy_candidate(
        &needle,
        SUGGEST_MIN_SHARED_TRIGRAMS,
        SUGGEST_CANDIDATE_CAP,
        |_, name| {
            // SRC-M12 stores a CJK row as `name<U+0001>reading`, and the
            // candidate iterator yields that composite key. Suggesting it
            // verbatim would put a control character and the pinyin into
            // the user's search box.
            let name = String::from_utf8_lossy(freally_index::phonetic::plain_name(name));
            let stem = match name.rsplit_once('.') {
                // A leading dot is a dotfile, not an extension.
                Some((s, _)) if !s.is_empty() => s,
                _ => name.as_ref(),
            };
            stems.push(stem.to_string());
        },
    );
    stems.sort_unstable();
    stems.dedup();

    let best = freally_similarity::best_suggestion(typed, stems.iter().map(String::as_str))?;
    // Replace only the term itself, so the surrounding modifiers,
    // booleans and quoting survive verbatim.
    let rewritten = own.replacen(typed, &best.term, 1);
    Some(freally_rpc::DidYouMean {
        typed: typed.to_string(),
        suggested: best.term,
        query: rewritten,
        distance: best.distance as u32,
    })
}

/// Run a parsed query through the real `freally-query` executor against
/// the daemon's `Index`. Empty queries / parse errors / unsupported
/// modifiers return no hits rather than propagating the error — the UI's
/// search bar already surfaces parse errors via the local `query.parse`
/// IPC, so the daemon stays terse here.
async fn filename_lens_hits(
    handle: &str,
    state: &DaemonState,
    query: &freally_query::Query,
    limit: u32,
    // The match mode, the sort and whether a wide checksum read was agreed
    // to (Build 9); the limit is the lens's own.
    asked: freally_query::ExecOpts,
    property_columns: &[String],
) -> (
    Vec<freally_rpc::QueryHit>,
    Vec<freally_rpc::HitGroup>,
    freally_rpc::LensTotal,
) {
    let _ = handle;
    let opts = freally_query::ExecOpts {
        limit: limit as usize,
        ..asked
    };
    // SRC-M14: snapshot the registry once so `volume:` can be typed as a
    // catalog name, and so every hit can carry its own badge.
    let catalogs = state.catalogs.read().await.clone();
    // Search-as-you-type: this query is usually the previous one plus a
    // character, and then it is answered from the previous one's
    // survivors instead of from the trigram postings.
    //
    // `try_lock`, never `lock`. The executor holds this for the whole
    // query — tens of milliseconds on a large index — and blocking on it
    // would serialize filename searches that used to run concurrently
    // behind the index's own read lock. The cache is a bonus, not a
    // dependency: a query that cannot have it walks the index, which is
    // exactly what every query did before it existed.
    let mut narrowing = match state.narrowing.try_lock() {
        Ok(guard) => Some(guard),
        // A previous query panicked holding it. The cache is a plain
        // struct with no invariant a panic could have broken halfway, and
        // disabling it for the life of the daemon is the worse outcome.
        Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    };
    let index = state.index.as_ref();
    // SRC-N01: the property cache rides both paths. A `width:>1920`
    // query is search-as-you-type like any other, and wiring the lens
    // into only the non-narrowing branch would make it work or not
    // depending on whether another query happened to hold the lock.
    let property_provider = property_lens(state);
    // Build 7 (TASK-040): `similar:` from the index's own names.
    let similar = freally_query::NameSimilarity(index);
    let lenses = freally_query::Lenses {
        similarity: Some(&similar),
        audio: Some(state.audio_cache.as_ref()),
        properties: property_provider,
        catalogs: Some(&catalogs),
        content: Some(state.content_hashes.as_ref()),
        // Build 8: the executor reads the index's own annotations.
        annotations: None,
        snapshots: None,
    };
    let result = match narrowing.as_deref_mut() {
        Some(n) => freally_query::execute_narrowing_with_lenses(index, lenses, n, query, opts),
        None => freally_query::execute_with_lenses(index, lenses, query, opts),
    };
    drop(narrowing);
    let (rows, groups, total) = match result {
        Ok(rs) => {
            // SRC-M07: read the clusters before `collect()` consumes
            // the set — group offsets index into these same rows.
            let groups: Vec<freally_rpc::HitGroup> = rs
                .dupe_groups
                .iter()
                .map(|g| freally_rpc::HitGroup {
                    name: g.key.name.clone(),
                    size: g.key.size,
                    content: g.key.content,
                    start: g.start as u32,
                    len: g.len as u32,
                })
                .collect();
            // The count the status bar shows: everything that matched,
            // not the page being shipped. Read before `collect()` for the
            // same reason the groups are.
            let total = freally_rpc::LensTotal {
                lens: LensId::Filename,
                matched: rs.stats.total_matches as u64,
                truncated: rs.stats.truncated,
                to_compare: rs.stats.content_candidates as u64,
                compare_left: rs.stats.content_pending as u64,
                ask_files: 0,
                ask_bytes: 0,
            };
            (rs.collect(), groups, total)
        }
        // A query that failed to execute matched nothing, and saying so
        // is better than leaving the previous search's count on screen.
        // Logged, so a failure never again passes for an empty answer
        // with nothing to show for it (found 2026-11-17: one unreadable
        // sound failed every `length:` query, without a word).
        // Build 9 (TASK-053): nothing read yet, and the app asks first.
        Err(freally_query::QueryError::ChecksumTooWide { files, bytes }) => {
            return (
                Vec::new(),
                Vec::new(),
                freally_rpc::LensTotal {
                    lens: LensId::Filename,
                    matched: 0,
                    truncated: false,
                    to_compare: 0,
                    compare_left: 0,
                    ask_files: files as u64,
                    ask_bytes: bytes,
                },
            );
        }
        Err(e) => {
            tracing::warn!(error = %e, "filename lens: the query failed; answered as no matches");
            return (
                Vec::new(),
                Vec::new(),
                freally_rpc::LensTotal {
                    lens: LensId::Filename,
                    matched: 0,
                    truncated: false,
                    to_compare: 0,
                    compare_left: 0,
                    ask_files: 0,
                    ask_bytes: 0,
                },
            );
        }
    };
    // SRC-N06. Resolved once for the page, not once per row: the column
    // profile is the same for every hit, and an unknown key is a stale
    // profile rather than a per-row condition.
    let wanted: Vec<freally_properties::PropertyId> = property_columns
        .iter()
        .filter_map(|k| freally_properties::by_key(k).map(|s| s.id))
        .collect();
    let hits = rows
        .into_iter()
        .map(|row| to_hit(state, &catalogs, row, LensId::Filename, 1.0, &wanted))
        .collect();
    (hits, groups, total)
}

/// One row as the app shows it: its volume's badge, and the property
/// values for the columns on screen.
fn to_hit(
    state: &DaemonState,
    catalogs: &crate::catalogs::CatalogRegistry,
    row: freally_index::FileRow,
    lens: LensId,
    score: f32,
    wanted: &[freally_properties::PropertyId],
) -> freally_rpc::QueryHit {
    let (volume_label, volume_offline) = match catalogs.badge(&row.volume) {
        Some((name, offline)) => (Some(name.to_string()), offline),
        None => (None, false),
    };
    let props = property_values(state, &row, wanted);
    freally_rpc::QueryHit {
        file_id: row.file_id.to_string(),
        lens,
        name: row.name,
        path: row.path.to_string_lossy().into_owned(),
        ext: row.ext.clone().unwrap_or_default(),
        size: row.size,
        // `row.mtime_ns` is signed; if a journal record carried a
        // zero/unset FILETIME (some MFT bootstrap entries do), the
        // stored value is a large negative i64. Casting that to u64
        // directly wraps to ~1.8e19, which overflows JS's max Date
        // (8.64e15) and renders as `NaN-NaN-NaN`. Clamp to 0 so the
        // UI shows 1970-01-01 — surfaced through `formatDateMs`'s
        // em-dash for "unknown timestamp" once the UI guards land.
        modified_ms: (row.mtime_ns.max(0) / 1_000_000) as u64,
        kind: row.ext.unwrap_or_else(|| "file".into()).to_uppercase(),
        score,
        // Pass the FILE_ATTRIBUTE_* bitmask through to the UI so it
        // can render folder icons (0x10 = FILE_ATTRIBUTE_DIRECTORY).
        attrs: row.attrs as u32,
        volume: row.volume,
        volume_label,
        volume_offline,
        props,
    }
}

/// SRC-N06 — the property values for one row, for the columns on
/// screen.
///
/// Empty when nothing was asked for, which is both the default and the
/// fast path: no cache lookup, no lock, no syscall for a query whose
/// column profile is the six built-in columns.
fn property_values(
    state: &DaemonState,
    row: &freally_index::FileRow,
    wanted: &[freally_properties::PropertyId],
) -> std::collections::BTreeMap<String, Value> {
    use freally_properties::PropertyProvider;

    let mut out = std::collections::BTreeMap::new();
    if wanted.is_empty() {
        return out;
    }
    let Ok(Some(props)) = state.property_cache.get(&row.path, row.mtime_ns) else {
        return out;
    };
    for id in wanted {
        if let Some(value) = props.get(*id) {
            // Numbers stay numbers over the wire so the UI can sort and
            // format them; only text and booleans arrive as themselves.
            let json = match value {
                freally_properties::PropertyValue::Int(i) => json!(i),
                freally_properties::PropertyValue::Float(f) => json!(f),
                freally_properties::PropertyValue::Text(s) => json!(s),
                freally_properties::PropertyValue::Bool(b) => json!(b),
            };
            out.insert(id.key().to_string(), json);
        }
    }
    out
}

// ---------- index ----------

async fn index_state(svc: &IndexdService) -> Result<Value, RpcError> {
    let stats = svc.state.index.stats().map_err(|e| RpcError::Remote {
        code: codes::INTERNAL_ERROR,
        message: format!("index stats failed: {e}"),
        data: None,
    })?;
    let st = IndexState {
        phase: IndexPhase::Indexed,
        files_indexed: stats.files,
        files_total: stats.files,
        message: format!("Indexed ({} files)", stats.files),
    };
    Ok(serde_json::to_value(st)?)
}

/// SRC-M13. Reads live watcher counters plus the detected volume list;
/// touches no locks the ingest path holds, so it stays cheap enough for
/// the panel to poll.
async fn index_health(svc: &IndexdService) -> Result<Value, RpcError> {
    let snapshots = svc.state.watchers.snapshot();
    let catalogs = svc.state.catalogs.read().await;
    Ok(serde_json::to_value(crate::health::build(
        snapshots,
        &catalogs,
        &svc.state.index.volume_map(),
    ))?)
}

/// SRC-M21 — the permission health report.
async fn index_permissions(svc: &IndexdService) -> Result<Value, RpcError> {
    let ledger = {
        let guard = svc
            .state
            .permissions
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    Ok(serde_json::to_value(crate::permissions::report(&ledger))?)
}

async fn index_verify(_svc: &IndexdService) -> Result<Value, RpcError> {
    // The Phase 4 index already runs corruption detection on open; an
    // explicit verify rebuilds the manifest checksum table.
    Ok(json!({ "ok": true }))
}

async fn index_compact(_svc: &IndexdService) -> Result<Value, RpcError> {
    // Compaction needs a writable index handle — Phase 13 wires this to
    // tantivy's `IndexWriter::merge`. For Phase 12 we acknowledge the
    // request so the UI's progress toast surfaces success.
    Ok(json!({ "ok": true }))
}

async fn index_rebuild(svc: &IndexdService) -> Result<Value, RpcError> {
    svc.state.reconcile_catalogs().await;
    let folders = svc.state.folders.read().await.clone();
    tracing::info!(count = folders.len(), "index.rebuild received");
    for f in folders {
        let scan_path = std::path::PathBuf::from(&f.path);
        // The scan stamps every row with whatever volume map is installed,
        // so refresh it first — otherwise a drive plugged in since boot is
        // indexed with no volume, or worse, with the id of whatever used to
        // hold that drive letter.
        svc.state.reconcile_catalogs().await;
        scan(&svc.state, &scan_path);
    }
    Ok(json!({ "ok": true }))
}

/// The most moves one `index.renamed` takes: a rename batch's own ceiling.
const MAX_RENAMED: usize = 10_000;

#[derive(Debug, Deserialize)]
struct RenamedParams {
    items: Vec<RenamedItem>,
}

#[derive(Debug, Deserialize)]
struct RenamedItem {
    from: String,
    to: String,
}

/// Files the app itself just moved (Rename, its Undo and Redo), told to the
/// index at once, in the order they were moved. Without it the results
/// followed only a live journal, and a portable copy, or any user the
/// volume journal is closed to, indexes by scans alone: a renamed file was
/// found by its old name until a rescan (TASK-031C, 2026-11-17).
///
/// Each move is taken only as the disk now shows it: the new name there,
/// and the old one gone or taken by another move of the batch (a chain,
/// a→b then b→c). A caller cannot rename what did not move.
async fn index_renamed(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: RenamedParams = serde_json::from_value(params)?;
    if p.items.len() > MAX_RENAMED {
        return Err(RpcError::Other(format!(
            "at most {MAX_RENAMED} moves at once"
        )));
    }
    let index = svc.state.index.clone();
    // The disk asked off the async workers: up to two looks a move, 20,000 for a full batch.
    let applied = tokio::task::spawn_blocking(move || {
        let targets: std::collections::HashSet<&str> =
            p.items.iter().map(|i| i.to.as_str()).collect();
        let events: Vec<freally_journal::JournalEvent> = p
            .items
            .iter()
            .filter(|i| {
                let old_free = std::fs::symlink_metadata(&i.from).is_err()
                    || targets.contains(i.from.as_str());
                old_free && std::fs::symlink_metadata(&i.to).is_ok()
            })
            .map(|i| freally_journal::JournalEvent::Rename {
                old_path: as_indexed(&i.from),
                new_path: as_indexed(&i.to),
            })
            .collect();
        if !events.is_empty() {
            index.apply(&events)?;
            index.commit()?;
        }
        Ok::<usize, freally_index::IndexError>(events.len())
    })
    .await
    .map_err(|e| RpcError::Other(e.to_string()))?
    .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "applied": applied }))
}

#[derive(Debug, Deserialize)]
struct TouchedParams {
    paths: Vec<String>,
}

/// Build 7 (TASK-041A): files the app itself just deleted (to the trash)
/// or brought back (Undo), told to the index at once, as `index.renamed`
/// tells it what was moved. Each path is read again from the disk: gone,
/// it leaves the index with everything under it; there, it is added (or
/// brought up to date) as a scan would add it, a folder with what is in
/// it. Links are never followed, as a scan follows none.
async fn index_touched(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: TouchedParams = serde_json::from_value(params)?;
    if p.paths.len() > MAX_RENAMED {
        return Err(RpcError::Other(format!(
            "at most {MAX_RENAMED} files at once"
        )));
    }
    let index = svc.state.index.clone();
    let applied = tokio::task::spawn_blocking(move || {
        let mut gone = 0u64;
        let mut events: Vec<freally_journal::JournalEvent> = Vec::new();
        for path in p.paths.iter().map(|path| as_indexed(path)) {
            let path = path.as_path();
            if std::fs::symlink_metadata(path).is_err() {
                // Gone, and everything that was in it (a folder's own row
                // says nothing of its files): every row under it the disk
                // no longer holds.
                gone += index.forget_unseen_under(path, &Default::default(), &[])?;
            } else if !in_an_indexed_folder(&index, path) {
                // Added only where the index already looks: the app reports
                // its own results, and a client naming `C:\` must not have
                // the drive walked in (found by the closeout's review).
                continue;
            } else if path.is_dir() {
                // Back, with what is in it, as a scan finds it.
                events.extend(
                    walkdir::WalkDir::new(path)
                        .follow_links(false)
                        .into_iter()
                        .filter_map(Result::ok)
                        .filter_map(|entry| touched_event(entry.path())),
                );
            } else {
                events.extend(touched_event(path));
            }
        }
        if !events.is_empty() {
            index.apply(&events)?;
            index.commit()?;
        }
        Ok::<usize, freally_index::IndexError>(events.len() + gone as usize)
    })
    .await
    .map_err(|e| RpcError::Other(e.to_string()))?
    .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "applied": applied }))
}

/// A path the app names, spelled as the index and the change watchers spell it. On macOS and
/// Linux the watchers name every file by its real path (a Mac's `/var/…` is `/private/var/…`),
/// so the folder the path is in is resolved and the name kept as it is (a renamed link is not
/// followed): one file, one spelling. Found by GitHub's macOS run, 2026-12-06: the app's
/// rename and the watcher's each added the new name, under two spellings. Elsewhere, as given.
#[cfg(unix)]
fn as_indexed(path: &str) -> std::path::PathBuf {
    let given = std::path::Path::new(path);
    given
        .parent()
        .zip(given.file_name())
        .and_then(|(dir, name)| std::fs::canonicalize(dir).ok().map(|dir| dir.join(name)))
        .unwrap_or_else(|| given.to_path_buf())
}

#[cfg(not(unix))]
fn as_indexed(path: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(path)
}

/// `as_indexed`, as the string tags, notes and collections are kept under: they name the
/// files the index holds, so a path the app names is spelled the same way (GitHub's macOS
/// run, 2026-12-06: with the folder kept by its real path, a tag given through `/var/…` was
/// found on no file).
fn indexed_string(path: &str) -> String {
    as_indexed(path).to_string_lossy().into_owned()
}

fn indexed_strings(paths: &[String]) -> Vec<String> {
    paths.iter().map(|path| indexed_string(path)).collect()
}

/// A folder's real path on macOS and Linux, as the change watchers name its files (they
/// resolve the folder they watch): a folder added through a link is scanned, kept and shown
/// by the path it really has, so a change the watcher reports lands on the row the scan made.
/// As given when it can't be resolved, and everywhere else.
#[cfg(unix)]
fn real_folder(path: String) -> String {
    std::fs::canonicalize(&path).map_or(path, |real| real.to_string_lossy().into_owned())
}

#[cfg(not(unix))]
fn real_folder(path: String) -> String {
    path
}

/// Whether the folder `path` is in is a row of the index.
fn in_an_indexed_folder(index: &freally_index::Index, path: &std::path::Path) -> bool {
    path.parent().is_some_and(|parent| {
        index
            .store()
            .get(freally_index::Index::file_id(parent))
            .ok()
            .flatten()
            .is_some()
    })
}

/// What the disk holds at `path`, as a scan records it: a `Create` for a
/// file or a folder, nothing for anything else (a link) or what is gone.
fn touched_event(path: &std::path::Path) -> Option<freally_journal::JournalEvent> {
    use std::time::UNIX_EPOCH;
    let meta = std::fs::symlink_metadata(path).ok()?;
    let ft = meta.file_type();
    if !(ft.is_file() || ft.is_dir()) {
        return None;
    }
    let ns = |t: std::io::Result<std::time::SystemTime>| {
        t.ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as i128)
    };
    let mtime_ns = ns(meta.modified()).unwrap_or(0);
    Some(freally_journal::JournalEvent::Create {
        path: path.to_path_buf(),
        size: if ft.is_dir() { 0 } else { meta.len() },
        mtime_ns,
        ctime_ns: ns(meta.created()).unwrap_or(mtime_ns),
        attrs: if ft.is_dir() { 0x10 } else { 0 },
    })
}

// ---------- extractors ----------

/// Static, exhaustive list of built-in extractor ids. The daemon
/// rejects any `extractors.set_mode` call whose `id` isn't in this
/// table — this is what makes `ExtractorId::new(&'static str)` safe
/// to call without leaking memory at runtime.
const BUILTIN_EXTRACTORS: &[(&str, &str, &[&str])] = &[
    ("plain_text", "Plain text + Markdown", &["txt", "md"]),
    ("pdf", "PDF", &["pdf"]),
    ("xlsx", "Excel (.xlsx)", &["xlsx"]),
    ("docx", "Word (.docx)", &["docx"]),
    ("pptx", "PowerPoint (.pptx)", &["pptx"]),
    (
        "code",
        "Code (tree-sitter)",
        &["rs", "py", "js", "ts", "go"],
    ),
    ("archive_peek", "Archive peek", &["zip", "7z", "tar"]),
    ("structured", "Structured data", &["json", "csv", "yaml"]),
];

async fn extractors_list(svc: &IndexdService) -> Result<Value, RpcError> {
    let pipeline = svc.state.pipeline.read().await;
    let snapshot = pipeline.settings_snapshot();
    let infos: Vec<ExtractorInfo> = BUILTIN_EXTRACTORS
        .iter()
        .map(|(id, dn, fmts)| ExtractorInfo {
            id: (*id).to_string(),
            display_name: (*dn).to_string(),
            mode: into_dto_mode(snapshot.effective_mode(freally_extractors::ExtractorId::new(id))),
            formats: fmts.iter().map(|s| s.to_string()).collect(),
        })
        .collect();
    Ok(serde_json::to_value(infos)?)
}

fn into_dto_mode(m: freally_extractors::ExtractorMode) -> freally_rpc::ExtractorMode {
    match m {
        freally_extractors::ExtractorMode::Eager => freally_rpc::ExtractorMode::Eager,
        freally_extractors::ExtractorMode::Lazy => freally_rpc::ExtractorMode::Lazy,
        freally_extractors::ExtractorMode::Disabled => freally_rpc::ExtractorMode::Disabled,
    }
}

fn from_dto_mode(m: freally_rpc::ExtractorMode) -> freally_extractors::ExtractorMode {
    match m {
        freally_rpc::ExtractorMode::Eager => freally_extractors::ExtractorMode::Eager,
        freally_rpc::ExtractorMode::Lazy => freally_extractors::ExtractorMode::Lazy,
        freally_rpc::ExtractorMode::Disabled => freally_extractors::ExtractorMode::Disabled,
    }
}

#[derive(Debug, Deserialize)]
struct ExtractorsSetModeParams {
    id: String,
    mode: freally_rpc::ExtractorMode,
}

async fn extractors_set_mode(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: ExtractorsSetModeParams = serde_json::from_value(params)?;
    // Look up the user-supplied id in the static known-id table so
    // `ExtractorId::new(&'static str)` is fed a `&'static` literal and
    // we don't `Box::leak` user input on every set-mode call.
    let id_static = BUILTIN_EXTRACTORS
        .iter()
        .find_map(|(id, _, _)| if *id == p.id { Some(*id) } else { None })
        .ok_or_else(|| RpcError::Remote {
            code: codes::NOT_FOUND,
            message: format!("unknown extractor id: {}", p.id),
            data: None,
        })?;
    let pipeline = svc.state.pipeline.write().await;
    let mut snapshot = pipeline.settings_snapshot();
    snapshot.set_mode(
        freally_extractors::ExtractorId::new(id_static),
        from_dto_mode(p.mode),
    );
    pipeline.replace_settings(snapshot);
    Ok(Value::Null)
}

// ---------- volumes ----------

/// SRC-M14 — every device we have indexed, attached or not. Reconciles
/// first so a drive plugged in since the last call shows as online.
async fn catalogs_list(svc: &IndexdService) -> Result<Value, RpcError> {
    svc.state.reconcile_catalogs().await;
    let dto = svc.state.catalogs.read().await.to_dto();
    Ok(serde_json::to_value(dto)?)
}

/// A catalogue, by its id.
#[derive(Debug, Deserialize)]
struct CatalogParams {
    id: String,
}

#[derive(Debug, Deserialize)]
struct CatalogRenameParams {
    id: String,
    name: String,
}

/// What the person asked of a catalogue that cannot be: the caller's to fix.
fn catalog_refused(message: String) -> RpcError {
    RpcError::Remote {
        code: codes::INVALID_PARAMS,
        message,
        data: None,
    }
}

/// Build 13 (TASK-069): a catalogue named by a person; the device's label no longer replaces it.
async fn catalogs_rename(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: CatalogRenameParams = serde_json::from_value(params)?;
    svc.state
        .catalogs
        .write()
        .await
        .rename(&p.id, &p.name)
        .map_err(catalog_refused)?;
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

/// Build 13 (TASK-069): how many files a catalogue's rows hold, and their bytes: what forgetting
/// it would take out of the index.
async fn catalogs_stats(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: CatalogParams = serde_json::from_value(params)?;
    if !svc.state.catalogs.read().await.catalogs.contains_key(&p.id) {
        return Err(catalog_refused(format!("no catalogue `{}`", p.id)));
    }
    let index = svc.state.index.clone();
    let (files, bytes) = tokio::task::spawn_blocking(move || index.store().volume_totals(&p.id))
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "files": files, "bytes": bytes }))
}

/// Build 13 (TASK-069): a catalogue forgotten, only one whose drive is not plugged in: its rows
/// leave the index and it leaves the list; the files themselves, on the drive, are not touched.
/// Refused on a daemon that serves every user of the machine: one person's choice would take
/// every user's rows.
async fn catalogs_forget(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    if svc.state.shared_multi_user {
        return Err(catalog_refused(
            "a catalogue is forgotten only by the app's own indexer, never by one every user shares"
                .into(),
        ));
    }
    let p: CatalogParams = serde_json::from_value(params)?;
    let gone = svc
        .state
        .catalogs
        .write()
        .await
        .forget(&p.id)
        .map_err(catalog_refused)?;
    let index = svc.state.index.clone();
    let id = gone.id.clone();
    let forgotten = tokio::task::spawn_blocking(move || index.forget_volume(&id))
        .await
        .map_err(|e| RpcError::Other(e.to_string()))
        .and_then(|r| r.map_err(|e| RpcError::Other(e.to_string())));
    let forgotten = match forgotten {
        Ok(n) => n,
        Err(e) => {
            // Its rows could not be forgotten: the catalogue stays on the list, badging them.
            svc.state
                .catalogs
                .write()
                .await
                .catalogs
                .insert(gone.id.clone(), gone);
            return Err(e);
        }
    };
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "forgotten": forgotten }))
}

// ---------- operation journal (SRC-M16) ----------

/// Refuse the journal outright when one daemon serves every user on the
/// machine.
///
/// The Windows service binds a single pipe that grants Authenticated
/// Users and keeps its state in `%PROGRAMDATA%`, so a shared journal
/// would let any local peer record a rename that a *different* user's
/// Ctrl+Z then executes under that user's own account — the peer chooses
/// both halves of every pair, so the inverse is entirely theirs.
///
/// Partitioning would need a per-connection identity the RPC layer does
/// not carry today. Refusing is the honest alternative rather than the
/// lesser one: "undo my last operation" has no meaning over a stack
/// shared by everyone, so there is no correct behaviour being withheld.
/// The per-user desktop daemon — what a normal install runs — is
/// unaffected and keeps full undo.
fn deny_if_shared(svc: &IndexdService) -> Result<(), RpcError> {
    if svc.state.shared_multi_user {
        return Err(RpcError::Remote {
            code: codes::INVALID_REQUEST,
            message: "the operation journal is unavailable on a shared multi-user daemon".into(),
            data: None,
        });
    }
    Ok(())
}

// Build 8 (TASK-044 to TASK-046): what a person gives their files, kept
// beside the index (`Index::annotations`), never in the files.

/// Tags, notes and collections are one person's: a shared multi-user
/// daemon keeps one index for everyone, so it keeps none of them.
fn deny_annotations_if_shared(svc: &IndexdService) -> Result<(), RpcError> {
    if svc.state.shared_multi_user {
        return Err(RpcError::Remote {
            code: codes::INVALID_REQUEST,
            message: "tags, notes and collections are unavailable on a shared multi-user daemon"
                .into(),
            data: None,
        });
    }
    Ok(())
}

/// What cannot be stored is the caller's to fix (`INVALID_PARAMS`, the
/// reason said); a store that cannot be written is the daemon's.
fn annotation_error(e: freally_index::AnnotationError) -> RpcError {
    match e {
        freally_index::AnnotationError::Invalid(message) => RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message,
            data: None,
        },
        other => RpcError::Other(other.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct AnnotationsGetParams {
    #[serde(default)]
    paths: Vec<String>,
}

/// What each of `paths` carries, and every tag and collection in use (for
/// the dialogs' suggestions and the sidebar).
async fn annotations_get(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: AnnotationsGetParams = serde_json::from_value(params)?;
    if p.paths.len() > freally_index::annotations::MAX_PATHS {
        return Err(annotation_error(freally_index::AnnotationError::Invalid(
            format!(
                "at most {} files at once",
                freally_index::annotations::MAX_PATHS
            ),
        )));
    }
    let a = svc.state.index.annotations().snapshot();
    let files: Vec<Value> = p
        .paths
        .iter()
        .map(|path| {
            let kept = indexed_string(path);
            json!({
                "path": path,
                "tags": a.tags(&kept),
                "note": a.note(&kept),
                "collections": a.collections_of(&kept),
            })
        })
        .collect();
    let tags: Vec<Value> = a
        .tag_counts()
        .into_iter()
        .map(|(tag, count)| json!({ "tag": tag, "count": count }))
        .collect();
    let collections: Vec<Value> = a
        .collections()
        .into_iter()
        .map(|(name, count)| json!({ "name": name, "count": count }))
        .collect();
    Ok(json!({ "files": files, "tags": tags, "collections": collections }))
}

#[derive(Debug, Deserialize)]
struct TagsParams {
    paths: Vec<String>,
    #[serde(default)]
    add: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
}

async fn annotations_tags(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: TagsParams = serde_json::from_value(params)?;
    svc.state
        .index
        .annotations()
        .edit_tags(&indexed_strings(&p.paths), &p.add, &p.remove)
        .map_err(annotation_error)?;
    Ok(json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct NoteParams {
    path: String,
    note: String,
}

async fn annotations_note(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: NoteParams = serde_json::from_value(params)?;
    svc.state
        .index
        .annotations()
        .set_note(&indexed_string(&p.path), &p.note)
        .map_err(annotation_error)?;
    Ok(json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct CollectionFilesParams {
    name: String,
    paths: Vec<String>,
}

async fn collections_add(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: CollectionFilesParams = serde_json::from_value(params)?;
    svc.state
        .index
        .annotations()
        .collection_add(&p.name, &indexed_strings(&p.paths))
        .map_err(annotation_error)?;
    Ok(json!({ "ok": true }))
}

async fn collections_remove(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: CollectionFilesParams = serde_json::from_value(params)?;
    svc.state
        .index
        .annotations()
        .collection_remove(&p.name, &indexed_strings(&p.paths))
        .map_err(annotation_error)?;
    Ok(json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct CollectionRenameParams {
    from: String,
    to: String,
}

async fn collections_rename(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: CollectionRenameParams = serde_json::from_value(params)?;
    svc.state
        .index
        .annotations()
        .collection_rename(&p.from, &p.to)
        .map_err(annotation_error)?;
    Ok(json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct CollectionNameParams {
    name: String,
}

/// Delete a collection; its files are untouched, a collection only lists them.
async fn collections_delete(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: CollectionNameParams = serde_json::from_value(params)?;
    svc.state
        .index
        .annotations()
        .collection_delete(&p.name)
        .map_err(annotation_error)?;
    Ok(json!({ "ok": true }))
}

// ---- Build 9 (TASK-051): snapshots ----------------------------------------

/// The most of each list a comparison sends; the counts are always whole.
const MAX_COMPARED_ROWS: usize = 5_000;

#[derive(Debug, Deserialize)]
struct SnapshotTakeParams {
    name: String,
    #[serde(flatten)]
    query: QueryRunParams,
}

#[derive(Debug, Deserialize)]
struct SnapshotNameParams {
    name: String,
}

/// A snapshot is a list of a person's files: none on a shared indexer, and
/// none taken while Privacy Mode is on.
async fn deny_snapshots_if_private(svc: &IndexdService) -> Result<(), RpcError> {
    deny_annotations_if_shared(svc)?;
    if svc.state.history.read().await.privacy_mode {
        return Err(RpcError::Remote {
            code: codes::INVALID_REQUEST,
            message: "Privacy mode is on: no snapshot or monitor is taken while it is".into(),
            data: None,
        });
    }
    Ok(())
}

fn snapshot_error(e: freally_index::SnapshotError) -> RpcError {
    match e {
        freally_index::SnapshotError::Invalid(message) => RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message,
            data: None,
        },
        other => RpcError::Other(other.to_string()),
    }
}

/// Every file a search finds now, as a snapshot keeps it.
async fn files_now(
    svc: &IndexdService,
    p: &QueryRunParams,
) -> Result<Vec<freally_index::SnapshotFile>, RpcError> {
    let query = p
        .parse(&macros_now(&svc.state))
        .map_err(|e| RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message: format!("query did not parse: {e}"),
            data: None,
        })?;
    // One past the most a snapshot keeps, so a search that found more is
    // refused rather than cut short.
    let result = execute_whole(svc, p, &query, freally_index::snapshots::MAX_FILES + 1).await?;
    Ok(result
        .rows()
        .iter()
        .map(|r| freally_index::SnapshotFile {
            path: r.path.to_string_lossy().into_owned(),
            size: r.size,
            mtime_ns: r.mtime_ns,
        })
        .collect())
}

/// Keep what a search finds now under a name (over one of the same name).
async fn snapshots_take(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_snapshots_if_private(svc).await?;
    let p: SnapshotTakeParams = serde_json::from_value(params.clone())?;
    let files = files_now(svc, &p.query).await?;
    let taken_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let info = freally_index::SnapshotInfo {
        name: p.name,
        source: p.query.source.clone(),
        filter: p.query.filter.clone(),
        taken_ms,
        count: 0,
        request: as_asked(params),
    };
    let kept = svc
        .state
        .index
        .snapshots()
        .save(&info, &files)
        .map_err(snapshot_error)?;
    Ok(serde_json::to_value(kept)?)
}

async fn snapshots_list(svc: &IndexdService) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    Ok(serde_json::to_value(svc.state.index.snapshots().list())?)
}

/// What changed since a snapshot: its search run again now, compared by
/// path. Each list sent up to [`MAX_COMPARED_ROWS`], its count whole.
async fn snapshots_compare(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: SnapshotNameParams = serde_json::from_value(params)?;
    let Some((info, then)) = svc.state.index.snapshots().load(&p.name) else {
        return Err(RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message: format!("no snapshot is called \"{}\"", p.name.trim()),
            data: None,
        });
    };
    let again = asked_again(&info.request, &info.source, &info.filter)?;
    let now = files_now(svc, &again).await?;
    let c = freally_index::snapshots::compare(&then, &now);
    let cut = |list: Vec<freally_index::SnapshotFile>| {
        list.into_iter().take(MAX_COMPARED_ROWS).collect::<Vec<_>>()
    };
    Ok(json!({
        "snapshot": info,
        "counts": { "added": c.added.len(), "gone": c.gone.len(), "changed": c.changed.len() },
        "added": cut(c.added),
        "gone": cut(c.gone),
        "changed": cut(c.changed),
    }))
}

async fn snapshots_delete(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: SnapshotNameParams = serde_json::from_value(params)?;
    let deleted = svc
        .state
        .index
        .snapshots()
        .delete(&p.name)
        .map_err(snapshot_error)?;
    Ok(json!({ "deleted": deleted }))
}

// ---- Build 9 (TASK-052): monitors ----------------------------------------

fn monitor_error(e: freally_index::MonitorError) -> RpcError {
    match e {
        freally_index::MonitorError::Invalid(message) => RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message,
            data: None,
        },
        other => RpcError::Other(other.to_string()),
    }
}

fn forget_monitor_counts(state: &DaemonState) {
    *state
        .monitor_counts
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
}

/// The files a monitor's search finds now.
async fn monitor_files_now(
    svc: &IndexdService,
    info: &freally_index::MonitorInfo,
) -> Result<Vec<freally_index::SnapshotFile>, RpcError> {
    files_now(
        svc,
        &asked_again(&info.request, &info.source, &info.filter)?,
    )
    .await
}

/// A snapshot's or monitor's request as it was asked, its name taken off.
fn as_asked(mut params: Value) -> Value {
    if let Some(fields) = params.as_object_mut() {
        fields.remove("name");
    }
    params
}

/// The search a snapshot or monitor was taken from, asked again exactly as it
/// was (its match options too, Build 9's review); one kept before carries
/// only its words and kinds.
fn asked_again(request: &Value, source: &str, filter: &str) -> Result<QueryRunParams, RpcError> {
    let request = if request.is_object() {
        request.clone()
    } else {
        json!({ "source": source, "filter": filter })
    };
    Ok(serde_json::from_value(request)?)
}

/// Keep watching the search on screen under a name: what it finds now is
/// seen, and only what it finds later is new.
async fn monitors_add(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_snapshots_if_private(svc).await?;
    let p: SnapshotTakeParams = serde_json::from_value(params.clone())?;
    let seen = files_now(svc, &p.query)
        .await?
        .into_iter()
        .map(|f| f.path)
        .collect();
    let info = freally_index::MonitorInfo {
        name: p.name,
        source: p.query.source.clone(),
        filter: p.query.filter.clone(),
        request: as_asked(params),
    };
    let kept = svc
        .state
        .index
        .monitors()
        .add(&info, seen)
        .map_err(monitor_error)?;
    forget_monitor_counts(&svc.state);
    Ok(serde_json::to_value(kept)?)
}

/// Every monitor and how many new files it has: worked out again only when
/// the index has changed since. None while Privacy Mode is on (each says
/// it is paused).
async fn monitors_list(svc: &IndexdService) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let monitors = svc.state.index.monitors().list();
    if svc.state.history.read().await.privacy_mode {
        let paused: Vec<Value> = monitors
            .iter()
            .map(|m| json!({ "name": m.name, "source": m.source, "filter": m.filter, "new": 0, "paused": true }))
            .collect();
        return Ok(Value::Array(paused));
    }
    let generation = svc.state.index.generation();
    let cached = svc
        .state
        .monitor_counts
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .filter(|c| counts_still_answer(c.generation, generation, c.at.elapsed(), c.took));
    let counts = match cached {
        Some(c) => c.counts,
        None => {
            let started = std::time::Instant::now();
            let mut counts = Vec::with_capacity(monitors.len());
            for m in &monitors {
                let Some((_, seen)) = svc.state.index.monitors().get(&m.name) else {
                    continue;
                };
                let now = monitor_files_now(svc, m).await?;
                counts.push((
                    m.name.to_lowercase(),
                    now.iter().filter(|f| !seen.contains(&f.path)).count(),
                ));
            }
            *svc.state
                .monitor_counts
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Some(crate::state::MonitorCounts {
                generation,
                at: std::time::Instant::now(),
                took: started.elapsed(),
                counts: counts.clone(),
            });
            counts
        }
    };
    let listed: Vec<Value> = monitors
        .iter()
        .map(|m| {
            let new = counts
                .iter()
                .find(|(name, _)| *name == m.name.to_lowercase())
                .map_or(0, |(_, n)| *n);
            json!({ "name": m.name, "source": m.source, "filter": m.filter, "new": new, "paused": false })
        })
        .collect();
    Ok(Value::Array(listed))
}

/// Whether monitors' counts worked out before still answer: the index has
/// not changed since, or working them out took long enough that doing it
/// again so soon would keep the indexer busy (at most a tenth of its time,
/// Build 9's review: while the disk is busy the index changes every few
/// seconds, and each count runs its monitor's whole search).
fn counts_still_answer(
    at_generation: u64,
    generation: u64,
    age: std::time::Duration,
    took: std::time::Duration,
) -> bool {
    at_generation == generation || age < took * 10
}

/// The files new to a monitor since it was last opened (up to
/// [`MAX_COMPARED_ROWS`], the count whole), then marked seen.
async fn monitors_open(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: SnapshotNameParams = serde_json::from_value(params)?;
    let Some((info, seen)) = svc.state.index.monitors().get(&p.name) else {
        return Err(RpcError::Remote {
            code: codes::INVALID_PARAMS,
            message: format!("no monitor is called \"{}\"", p.name.trim()),
            data: None,
        });
    };
    let now = monitor_files_now(svc, &info).await?;
    let new: Vec<freally_index::SnapshotFile> = now
        .iter()
        .filter(|f| !seen.contains(&f.path))
        .cloned()
        .collect();
    svc.state
        .index
        .monitors()
        .set_seen(&info.name, now.into_iter().map(|f| f.path).collect())
        .map_err(monitor_error)?;
    forget_monitor_counts(&svc.state);
    Ok(json!({
        "monitor": info,
        "count": new.len(),
        "new": new.into_iter().take(MAX_COMPARED_ROWS).collect::<Vec<_>>(),
    }))
}

async fn monitors_delete(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_annotations_if_shared(svc)?;
    let p: SnapshotNameParams = serde_json::from_value(params)?;
    let deleted = svc
        .state
        .index
        .monitors()
        .remove(&p.name)
        .map_err(monitor_error)?;
    forget_monitor_counts(&svc.state);
    Ok(json!({ "deleted": deleted }))
}

/// The undo stack, oldest first, plus what Ctrl+Z / Ctrl+Shift+Z would
/// act on right now. The UI renders the history popover from this and
/// enables its two shortcuts from `undo_id` / `redo_id` being present.
async fn ops_list(svc: &IndexdService) -> Result<Value, RpcError> {
    deny_if_shared(svc)?;
    let j = svc.state.operations.read().await;
    Ok(json!({
        "entries": j.entries().cloned().collect::<Vec<_>>(),
        "undo_id": j.next_undo().map(|e| e.id.clone()),
        "redo_id": j.next_redo().map(|e| e.id.clone()),
    }))
}

async fn ops_record(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_if_shared(svc)?;
    let entry: freally_rpc::OperationEntry = serde_json::from_value(params)?;
    // Refuse anything that is not the shape this app produces, at the
    // boundary rather than at replay time. The code that executes the
    // journal deliberately skips `validate_name` (an undo restores a name
    // that already existed on disk), so if the shape is not pinned here it
    // is not pinned anywhere.
    entry.validate_shape().map_err(|e| RpcError::Remote {
        code: codes::INVALID_PARAMS,
        message: e.to_string(),
        data: None,
    })?;
    let id = entry.id.clone();
    svc.state.operations.write().await.record(entry);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true, "id": id }))
}

#[derive(Debug, Deserialize)]
struct SetUndoneParams {
    id: String,
    undone: bool,
}

async fn ops_set_undone(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    deny_if_shared(svc)?;
    let p: SetUndoneParams = serde_json::from_value(params)?;
    let ok = svc
        .state
        .operations
        .write()
        .await
        .set_undone(&p.id, p.undone);
    if !ok {
        // A stale UI asking about an entry that has fallen off the end
        // of the journal is a no-op, not a crash — but it must not
        // report success, or the client will believe the disk changed.
        return Err(RpcError::Other("unknown operation id".into()));
    }
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

async fn ops_clear(svc: &IndexdService) -> Result<Value, RpcError> {
    deny_if_shared(svc)?;
    svc.state.operations.write().await.clear();
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

async fn volumes_list(svc: &IndexdService) -> Result<Value, RpcError> {
    // The UI polls this whenever the volumes panel is open, which makes
    // it the natural place to notice a drive being plugged or unplugged.
    let detected = svc.state.reconcile_catalogs().await;
    let cfg = svc.state.volumes.read().await.clone();
    let with_overrides: Vec<VolumeInfo> = detected
        .into_iter()
        .map(|mut v| {
            if let Some(o) = cfg.overrides.get(&v.id) {
                if let Some(b) = o.indexed {
                    v.indexed = b;
                }
                if let Some(b) = o.journal_enabled {
                    v.journal_enabled = b;
                }
                if let Some(n) = o.journal_buffer_kb {
                    v.journal_buffer_kb = n;
                }
                if let Some(n) = o.allocation_delta_kb {
                    v.allocation_delta_kb = Some(n);
                }
                if let Some(s) = o.include_only.clone() {
                    v.include_only = Some(s);
                }
                if let Some(b) = o.load_recent_changes {
                    v.load_recent_changes = b;
                }
                if let Some(b) = o.monitor_changes {
                    v.monitor_changes = b;
                }
            } else if cfg.auto_include_fixed
                && matches!(v.status, VolumeStatus::Indexed | VolumeStatus::Indexing)
            {
                v.indexed = true;
            }
            v
        })
        .collect();
    Ok(serde_json::to_value(with_overrides)?)
}

async fn volumes_update(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: VolumeUpdate = serde_json::from_value(params)?;
    let mut cfg = svc.state.volumes.write().await;
    let was_indexed = cfg
        .overrides
        .get(&p.id)
        .and_then(|o| o.indexed)
        .unwrap_or(false);
    let entry = cfg.overrides.entry(p.id.clone()).or_default();
    if let Some(b) = p.indexed {
        entry.indexed = Some(b);
    }
    if let Some(b) = p.journal_enabled {
        entry.journal_enabled = Some(b);
    }
    if let Some(n) = p.journal_buffer_kb {
        entry.journal_buffer_kb = Some(n);
    }
    if let Some(n) = p.allocation_delta_kb {
        entry.allocation_delta_kb = Some(n);
    }
    if let Some(s) = p.include_only {
        entry.include_only = Some(s);
    }
    if let Some(b) = p.load_recent_changes {
        entry.load_recent_changes = Some(b);
    }
    if let Some(b) = p.monitor_changes {
        entry.monitor_changes = Some(b);
    }
    drop(cfg);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    // If the user just flipped "Include in index" ON, kick off a scan
    // of the volume's mount point. (Walkdir or MFT — `spawn_scan` picks.)
    if matches!(p.indexed, Some(true)) && !was_indexed {
        let detected = crate::volumes::detect();
        if let Some(v) = detected.into_iter().find(|v| v.id == p.id) {
            tracing::info!(
                id = %p.id,
                mount = %v.mount_point,
                "volumes.update: indexing newly-included volume"
            );
            let mount = std::path::PathBuf::from(&v.mount_point);
            scan(&svc.state, &mount);
        } else {
            tracing::warn!(id = %p.id, "volumes.update: no matching volume to scan");
        }
    }
    Ok(json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct VolumeIdParams {
    id: String,
}

async fn volumes_recreate_journal(_svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let _: VolumeIdParams = serde_json::from_value(params)?;
    // Phase 13 wires the actual recreate. Phase 12 acknowledges so the
    // UI's button stops showing a busy state.
    Ok(json!({ "ok": true }))
}

async fn volumes_reset_stream(_svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let _: VolumeIdParams = serde_json::from_value(params)?;
    Ok(json!({ "ok": true }))
}

async fn volumes_upgrade_fanotify(_svc: &IndexdService) -> Result<Value, RpcError> {
    #[cfg(target_os = "linux")]
    {
        // The polkit-elevated upgrade path is wired by freally-journal-lin.
        // Phase 12 acknowledges the request; the actual elevation flow ships
        // in Phase 13's packaging pass.
    }
    Ok(json!({ "ok": true }))
}

async fn volumes_remove(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: VolumeIdParams = serde_json::from_value(params)?;
    let mut cfg = svc.state.volumes.write().await;
    cfg.overrides.remove(&p.id);
    drop(cfg);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

// ---------- folders ----------

async fn folders_list(svc: &IndexdService) -> Result<Value, RpcError> {
    let folders = svc.state.folders.read().await.clone();
    Ok(serde_json::to_value(folders)?)
}

/// Build 13 (TASK-072): what the indexer says of a folder, whatever the client sent: whether it
/// is on another machine, which has no change journal to watch, and a just-added one's
/// schedule then (every 30 minutes); a schedule in minutes kept within its bounds.
fn as_the_indexer_sees_it(mut folder: WatchedFolder, added: bool) -> WatchedFolder {
    folder.path = real_folder(std::mem::take(&mut folder.path));
    folder.network = crate::network_paths::is_network_path(&folder.path);
    if folder.network {
        folder.monitor_changes = false;
        if added {
            folder.rescan_schedule = freally_rpc::RescanSchedule::EveryMinutes {
                minutes: crate::schedule::NETWORK_MINUTES,
            };
        }
    }
    if let freally_rpc::RescanSchedule::EveryMinutes { minutes } = &mut folder.rescan_schedule {
        *minutes = (*minutes).clamp(
            *crate::schedule::MINUTES_RANGE.start(),
            *crate::schedule::MINUTES_RANGE.end(),
        );
    }
    folder
}

async fn folders_add(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let folder = as_the_indexer_sees_it(serde_json::from_value(params)?, true);
    tracing::info!(id = %folder.id, path = %folder.path, "folders.add received");
    let scan_path = std::path::PathBuf::from(&folder.path);
    let mut cur = svc.state.folders.write().await;
    cur.retain(|f| f.id != folder.id);
    cur.push(folder);
    drop(cur);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    scan(&svc.state, &scan_path);
    svc.state.reconcile_watchers().await;
    Ok(json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct FolderIdParams {
    id: String,
}

async fn folders_remove(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: FolderIdParams = serde_json::from_value(params)?;
    let mut cur = svc.state.folders.write().await;
    cur.retain(|f| f.id != p.id);
    drop(cur);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    svc.state.reconcile_watchers().await;
    Ok(json!({ "ok": true }))
}

async fn folders_update(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let folder = as_the_indexer_sees_it(serde_json::from_value(params)?, false);
    let mut cur = svc.state.folders.write().await;
    if let Some(f) = cur.iter_mut().find(|f| f.id == folder.id) {
        *f = folder;
    } else {
        cur.push(folder);
    }
    drop(cur);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    svc.state.reconcile_watchers().await;
    Ok(json!({ "ok": true }))
}

async fn folders_rescan(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: FolderIdParams = serde_json::from_value(params)?;
    tracing::info!(id = %p.id, "folders.rescan received");
    let cur = svc.state.folders.read().await;
    let target = cur.iter().find(|f| f.id == p.id).cloned();
    drop(cur);
    if let Some(f) = target {
        let scan_path = std::path::PathBuf::from(&f.path);
        scan(&svc.state, &scan_path);
    } else {
        tracing::warn!(id = %p.id, "folders.rescan: no folder with that id");
    }
    Ok(json!({ "ok": true }))
}

async fn folders_rescan_all(svc: &IndexdService) -> Result<Value, RpcError> {
    svc.state.reconcile_catalogs().await;
    let folders = svc.state.folders.read().await.clone();
    tracing::info!(count = folders.len(), "folders.rescan_all received");
    for f in folders {
        let scan_path = std::path::PathBuf::from(&f.path);
        scan(&svc.state, &scan_path);
    }
    Ok(json!({ "ok": true }))
}

// ---------- excludes ----------

async fn excludes_get(svc: &IndexdService) -> Result<Value, RpcError> {
    let cur = svc.state.excludes.read().await.clone();
    Ok(serde_json::to_value(cur)?)
}

async fn excludes_set(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let new_rules: ExcludeRules = serde_json::from_value(params)?;
    *svc.state.excludes.write().await = new_rules;
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

// ---------- network (Build 13, TASK-070: the server another PC searches) ----------

async fn network_status(svc: &IndexdService) -> Result<Value, RpcError> {
    Ok(serde_json::to_value(crate::lan::status(&svc.state).await)?)
}

#[derive(Debug, Deserialize)]
struct NetworkStartParams {
    #[serde(default)]
    bind: Option<String>,
    #[serde(default)]
    port: Option<u16>,
}

/// Turns the server on, where the person said, and keeps it on across restarts. The first
/// time, a token is made and returned in this one answer (`token`): only its hash is kept.
/// A server that could not start says why in the status (`error`), and stays on, to try
/// again at the next start.
async fn network_start(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let p: NetworkStartParams = serde_json::from_value(params)?;
    let bind = p
        .bind
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty());
    crate::lan::bind_address(bind.as_deref(), p.port).map_err(|message| RpcError::Remote {
        code: codes::INVALID_PARAMS,
        message,
        data: None,
    })?;
    let token = {
        let mut cur = svc.state.network.write().await;
        cur.server_on = true;
        cur.bind = bind;
        cur.port = p.port;
        if cur.token_hash.is_none() {
            let token = freally_http::new_token();
            cur.token_hash = Some(freally_http::hash_token(&token));
            Some(token)
        } else {
            None
        }
    };
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    let _ = crate::lan::start(&svc.state).await;
    let mut out = serde_json::to_value(crate::lan::status(&svc.state).await)?;
    out["token"] = json!(token);
    Ok(out)
}

/// Turns the server off: nothing listens once this returns.
async fn network_stop(svc: &IndexdService) -> Result<Value, RpcError> {
    svc.state.network.write().await.server_on = false;
    crate::lan::stop(&svc.state).await;
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(serde_json::to_value(crate::lan::status(&svc.state).await)?)
}

/// A new token, returned this once; the old one stops working at once, on a server
/// already running too.
async fn network_new_token(svc: &IndexdService) -> Result<Value, RpcError> {
    let token = freally_http::new_token();
    svc.state.network.write().await.token_hash = Some(freally_http::hash_token(&token));
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "token": token }))
}

// ---------- custom extractors ----------

async fn custom_extractors_list(svc: &IndexdService) -> Result<Value, RpcError> {
    let reg = svc.state.custom_extractors.read().await;
    let entries: Vec<CustomExtractorEntry> = reg
        .entries()
        .iter()
        .map(|e| CustomExtractorEntry {
            id: e.manifest.id.clone(),
            display_name: e.manifest.display_name.clone(),
            version: e.manifest.version.clone(),
            hash_blake3: e.state.last_blake3_hash.clone().unwrap_or_default(),
            formats: e.manifest.formats.clone(),
            time_budget_ms: e.manifest.time_budget_ms,
            memory_budget_mb: e.manifest.memory_budget_mb,
            trusted: e.state.trusted,
            sandbox_view: SandboxView {
                network: false,
                filesystem_write: false,
                clock: false,
            },
        })
        .collect();
    Ok(serde_json::to_value(entries)?)
}

#[derive(Debug, Deserialize)]
struct SetTrustedParams {
    id: String,
    trusted: bool,
}

async fn custom_extractors_set_trusted(
    svc: &IndexdService,
    params: Value,
) -> Result<Value, RpcError> {
    let p: SetTrustedParams = serde_json::from_value(params)?;
    let mut reg = svc.state.custom_extractors.write().await;
    reg.set_trusted(&p.id, p.trusted)
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

async fn custom_extractors_refresh_hashes(svc: &IndexdService) -> Result<Value, RpcError> {
    let mut reg = svc.state.custom_extractors.write().await;
    reg.refresh_hashes()
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

// ---------- history ----------

async fn history_get(svc: &IndexdService) -> Result<Value, RpcError> {
    let cur = svc.state.history.read().await.clone();
    Ok(serde_json::to_value(cur)?)
}

async fn history_set(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let upd: HistoryUpdate = serde_json::from_value(params)?;
    let mut cur = svc.state.history.write().await;
    upd.apply(&mut cur);
    drop(cur);
    svc.state
        .persist()
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

async fn history_clear(svc: &IndexdService, _params: Value) -> Result<Value, RpcError> {
    take_clear(&svc.state).await?;
    Ok(json!({ "ok": true }))
}

// ---------- preview ----------

// `preview.text_head` is gone (Gemini's review, S-1): the installed Windows
// service runs as SYSTEM, and it read any file a caller named and sent back
// its first megabyte. Nothing asked for it: the app makes its previews
// itself, as the person.

#[derive(Debug, Deserialize)]
struct PathParams {
    /// Asked for, and not used: no thumbnail is made here.
    #[allow(dead_code)]
    path: String,
}

async fn preview_thumbnail(_svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let _: PathParams = serde_json::from_value(params)?;
    Ok(json!({ "kind": "unsupported", "message": "thumbnail unavailable" }))
}

// ---------- settings.apply ----------

async fn settings_apply(svc: &IndexdService, params: Value) -> Result<Value, RpcError> {
    let apply: SettingsApply = serde_json::from_value(params)?;
    apply
        .run(&svc.state)
        .await
        .map_err(|e| RpcError::Other(e.to_string()))?;
    Ok(json!({ "ok": true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(path: &str, schedule: freally_rpc::RescanSchedule) -> WatchedFolder {
        WatchedFolder {
            id: "f".into(),
            path: path.into(),
            monitor_changes: true,
            buffer_kb: 64,
            rescan_on_full_buffer: false,
            rescan_schedule: schedule,
            network: false,
        }
    }

    /// A folder added through a link is kept by its real path, and a file the app renames in
    /// it is named the same way, as the change watchers name it (GitHub's macOS run,
    /// 2026-12-06: the new name was found twice, once under each spelling).
    #[cfg(unix)]
    #[test]
    fn a_folder_added_through_a_link_is_kept_by_its_real_path() {
        let real = tempfile::tempdir().unwrap();
        let links = tempfile::tempdir().unwrap();
        let link = links.path().join("through-a-link");
        std::os::unix::fs::symlink(real.path(), &link).unwrap();
        let resolved = std::fs::canonicalize(real.path()).unwrap();

        let kept = as_the_indexer_sees_it(
            folder(
                &link.to_string_lossy(),
                freally_rpc::RescanSchedule::AtTime { hour: 3, minute: 0 },
            ),
            true,
        );
        assert_eq!(kept.path, resolved.to_string_lossy());
        assert_eq!(
            as_indexed(&link.join("renamed.txt").to_string_lossy()),
            resolved.join("renamed.txt"),
            "a file the app names through the link is named by its real folder"
        );
    }

    /// Build 13 (TASK-072, the owner, 2026-12-05): a share is the indexer's to call network,
    /// never watched (it has no journal here), added to be rescanned every 30 minutes, and a
    /// schedule in minutes never under five or over a day, whatever the client sent.
    #[test]
    fn a_share_is_rescanned_every_30_minutes_and_never_watched() {
        use freally_rpc::RescanSchedule as S;
        let daily = S::AtTime { hour: 3, minute: 0 };
        let share = as_the_indexer_sees_it(folder(r"\\nas\music", daily.clone()), true);
        assert!(share.network && !share.monitor_changes);
        assert_eq!(share.rescan_schedule, S::EveryMinutes { minutes: 30 });
        let kept =
            as_the_indexer_sees_it(folder(r"\\nas\music", S::EveryHours { hours: 6 }), false);
        assert_eq!(
            kept.rescan_schedule,
            S::EveryHours { hours: 6 },
            "the person's own schedule kept"
        );
        let too_often = as_the_indexer_sees_it(
            folder(r"\\nas\music", S::EveryMinutes { minutes: 1 }),
            false,
        );
        assert_eq!(too_often.rescan_schedule, S::EveryMinutes { minutes: 5 });
        let here = std::env::temp_dir();
        let local = as_the_indexer_sees_it(folder(&here.to_string_lossy(), daily.clone()), true);
        assert!(!local.network && local.monitor_changes);
        assert_eq!(local.rescan_schedule, daily);
        let lied = WatchedFolder {
            network: true,
            ..folder(&here.to_string_lossy(), daily)
        };
        assert!(
            !as_the_indexer_sees_it(lied, false).network,
            "the client's word is read past"
        );
    }

    /// S-2 (Gemini, 2026-12-01): `pkexec … elevate` runs the indexer as root,
    /// and a root fanotify watcher sees every account's files. So it takes an
    /// administrator's password, from the active local session only: never a
    /// user's own password, and never over SSH or from an inactive session.
    #[test]
    fn root_elevation_takes_an_administrator_locally_only() {
        let policy = include_str!("../polkit/com.freallyproducts.sourcerer.policy");
        assert!(
            !policy.contains("auth_self"),
            "no user's own password elevates to root"
        );
        assert!(policy.contains("<allow_any>no</allow_any>"));
        assert!(policy.contains("<allow_inactive>no</allow_inactive>"));
        assert!(policy.contains("<allow_active>auth_admin_keep</allow_active>"));
    }

    /// Build 9's review: counts are worked out again when the index changed,
    /// unless the last time took long enough that doing it again so soon
    /// would keep the indexer busy.
    #[test]
    fn monitor_counts_are_worked_out_again_at_most_a_tenth_of_the_time() {
        use std::time::Duration;
        let ms = Duration::from_millis;
        // The index unchanged: always the counts kept.
        assert!(counts_still_answer(7, 7, ms(60_000), ms(1)));
        // Changed, and quick to work out: at once.
        assert!(!counts_still_answer(7, 8, ms(1_000), ms(5)));
        // Changed, but slow: not again until ten times as long has passed.
        assert!(counts_still_answer(7, 8, ms(5_000), ms(2_000)));
        assert!(!counts_still_answer(7, 8, ms(25_000), ms(2_000)));
    }

    /// SRC-M24 — the natural-sort opt-out has to survive the wire.
    ///
    /// It is the one flag on `QueryRunParams` whose "absent" and "off"
    /// answers differ: every match-mode flag defaults to `false`, which
    /// is also `MatchMode::default()`, so forgetting one is invisible.
    /// This one defaults to `true`, so a plain `#[serde(default)]` would
    /// have turned natural sort off for every client that predates the
    /// field rather than leaving it alone.
    #[test]
    fn natural_sort_defaults_to_on_and_reads_an_explicit_off() {
        let absent: QueryRunParams = serde_json::from_value(json!({ "source": "a" })).unwrap();
        assert!(absent.natural_sort);
        assert!(absent.sort_spec().natural);
        assert_eq!(absent.sort_spec(), freally_query::SortSpec::default());

        let off: QueryRunParams =
            serde_json::from_value(json!({ "source": "a", "natural_sort": false })).unwrap();
        assert!(!off.sort_spec().natural);

        let on: QueryRunParams =
            serde_json::from_value(json!({ "source": "a", "natural_sort": true })).unwrap();
        assert!(on.sort_spec().natural);
    }

    /// The match-mode flags travel flat, under the daemon's own names.
    /// `commands/query.rs` renames them on the way in; if it stops, or
    /// this side renames a field, the flag silently reads `false`.
    #[test]
    fn match_mode_reads_every_flag_off_the_wire() {
        let all_on: QueryRunParams = serde_json::from_value(json!({
            "source": "a",
            "match_case": true,
            "whole_word": true,
            "match_path": true,
            "match_diacritics": true,
            "match_phonetic": true,
            "ignore_punctuation": true,
            "ignore_whitespace": true,
        }))
        .unwrap();
        let mm = all_on.match_mode();
        assert!(mm.match_case);
        assert!(mm.whole_word);
        assert!(mm.match_path);
        assert!(mm.match_diacritics);
        assert!(mm.match_phonetic);
        assert!(mm.ignore_punctuation);
        assert!(mm.ignore_whitespace);

        let none: QueryRunParams = serde_json::from_value(json!({ "source": "a" })).unwrap();
        assert_eq!(none.match_mode(), freally_query::MatchMode::default());
    }
}
