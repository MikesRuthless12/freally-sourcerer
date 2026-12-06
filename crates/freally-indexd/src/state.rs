//! Daemon-wide shared state.
//!
//! Holds:
//!
//! - The opened `freally_index::Index`. Open at the standard per-OS
//!   path or a caller-provided override (used by smoke tests).
//! - The `freally_extractors::Pipeline` (with live settings).
//! - The `freally_audio::AudioCache`.
//! - The `freally_similarity::SimilarityIndex` (when one has been
//!   built — Phase 6 only writes it on full rebuild; the daemon reads
//!   it on open).
//! - The `freally-extractor-host::Registry` for community extractors.
//! - The volume / folder / exclude config (persisted to a TOML file).
//! - The HTTP/HTTPS server handle (when started).
//!
//! All fields are wrapped in `tokio::sync::RwLock` or `parking_lot::Mutex`-
//! shaped sync primitives so the RPC service can hand off `&self` clones
//! between dispatched calls without contention bottlenecks.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use freally_audio::AudioCache;
use freally_extractor_host::Registry as CustomExtractorRegistry;
use freally_extractors::{Pipeline, PipelineSettings, extractors as ext};
use freally_index::Index;
use freally_properties::PropertyCache;
use freally_rpc::{ExcludeRules, OperationJournal, RescanSchedule, WatchedFolder};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::catalogs::CatalogRegistry;
use crate::watcher::WatcherSupervisor;

#[derive(Debug, Clone, Default)]
pub struct DaemonOptions {
    pub index_root: Option<PathBuf>,
    pub audio_cache_path: Option<PathBuf>,
    pub property_cache_path: Option<PathBuf>,
    pub extractor_registry_root: Option<PathBuf>,
    /// True when this daemon serves **every user on the machine** over one
    /// shared endpoint — i.e. the Windows service, whose pipe grants
    /// Authenticated Users and whose state lives in `%PROGRAMDATA%`.
    ///
    /// The per-user desktop daemon leaves this false: it binds a
    /// SID-tagged pipe ACL'd to one user, so its state has exactly one
    /// owner.
    pub shared_multi_user: bool,
}

pub struct DaemonState {
    pub index: Arc<Index>,
    /// Live change journaling. Starts idle; `reconcile_watchers` brings it
    /// in line with the watched-folder set at boot and on every change.
    pub watchers: WatcherSupervisor,
    pub audio_cache: Arc<AudioCache>,
    /// SRC-N01 — lazily-extracted file properties, cached against
    /// `mtime_ns` exactly as the audio attributes are.
    pub property_cache: Arc<PropertyCache>,
    /// SRC-N22 — the content hashes `dupe:content` reads through, kept
    /// against each file's size and `mtime_ns` like the two caches above.
    pub content_hashes: Arc<freally_index::ContentHashCache>,
    /// SRC-N15 — the content-lens row peek, shared with the SQLite
    /// extractor inside `pipeline` so the setting takes effect when it
    /// is flipped rather than at the next launch.
    pub sqlite_row_peek: Arc<AtomicBool>,
    pub pipeline: RwLock<Pipeline>,
    pub custom_extractors: RwLock<CustomExtractorRegistry>,
    pub volumes: RwLock<VolumesConfig>,
    pub folders: RwLock<Vec<WatchedFolder>>,
    pub excludes: RwLock<ExcludeRules>,
    pub network: RwLock<NetworkState>,
    /// Build 13 (TASK-070): the server, when the person has turned it on.
    pub server: tokio::sync::Mutex<ServerSlot>,
    pub history: RwLock<HistoryConfig>,
    /// SRC-M14 — every device we have indexed, attached or not.
    pub catalogs: RwLock<CatalogRegistry>,
    /// SRC-M16 — undo/redo stack for file operations Freally performed.
    /// Lives here rather than in the app process so it survives a
    /// restart, which is the whole point of "the last N operations".
    pub operations: RwLock<OperationJournal>,
    /// See [`DaemonOptions::shared_multi_user`]. When set, the journal is
    /// refused rather than shared — undo means "undo *my* last
    /// operation", and one stack serving every user on the machine cannot
    /// mean that. It would also let any local peer queue a rename that
    /// another user's Ctrl+Z executes under their own account.
    pub shared_multi_user: bool,
    /// SRC-M21 — what the scanner could not read.
    ///
    /// A `std::sync::Mutex` rather than the `tokio::sync::RwLock` its
    /// neighbours use, because the writer is the scanner, which runs
    /// inside `spawn_blocking` and has no runtime to await on. Held for
    /// the length of a push; there is no contention to speak of.
    pub permissions: Arc<std::sync::Mutex<crate::permissions::PermissionLedger>>,
    pub config_dir: PathBuf,
    /// The last filename query's survivors, so the next keystroke can
    /// narrow them instead of walking the index again.
    ///
    /// One per daemon rather than one per connection: the app is a single
    /// search bar, and two clients typing different words only cost each
    /// other a cache miss — every condition that makes a reuse legal is
    /// checked against the query itself, never against who asked.
    ///
    /// A `std::sync::Mutex` because it is taken and released inside one
    /// synchronous executor call with no await in between.
    pub narrowing: std::sync::Mutex<freally_query::Narrowing>,
    /// Build 9 (TASK-050): the macros every search is read with, as the
    /// settings last gave them (`settings.apply`). Taken and released with
    /// no await in between.
    pub macros: std::sync::RwLock<freally_query::Macros>,
    /// Build 9 (TASK-052): each monitor's count of new files, worked out at
    /// the index generation it holds and used again until the index changes
    /// or a monitor does. Taken with no await held.
    pub monitor_counts: std::sync::Mutex<Option<MonitorCounts>>,
    /// Asked to stop over the RPC (`daemon.shutdown`). The run loops wait on
    /// it beside the OS's own stop signal (Gemini's review, B-10).
    stop: tokio::sync::Notify,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumesConfig {
    pub auto_include_fixed: bool,
    pub auto_include_removable: bool,
    /// Per-volume overrides keyed by the cross-OS canonical id
    /// (`<fs-kind>-<mount-point>` after normalization).
    pub overrides: std::collections::BTreeMap<String, VolumeOverride>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VolumeOverride {
    pub indexed: Option<bool>,
    pub journal_enabled: Option<bool>,
    pub journal_buffer_kb: Option<u32>,
    pub allocation_delta_kb: Option<u32>,
    pub include_only: Option<String>,
    pub load_recent_changes: Option<bool>,
    pub monitor_changes: Option<bool>,
}

/// Build 13 (TASK-070): the server another PC searches, as the person left it.
///
/// ⛔ Every field is new. The switch before it (`https_running`, `api_running`) saved a
/// tick and never listened, and a settings file may still say it was on; read past, it can
/// never start a server nobody chose to start.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkState {
    #[serde(default)]
    pub server_on: bool,
    /// The address to listen on; `0.0.0.0` (every network this PC is on, private peers
    /// only) when none was given.
    #[serde(default)]
    pub bind: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    /// The token's SHA-256. The token itself is shown to the person once, never kept.
    #[serde(default)]
    pub token_hash: Option<String>,
}

/// The running server, or why it is not running though it was asked to.
#[derive(Default)]
pub struct ServerSlot {
    pub running: Option<freally_http::Running>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryConfig {
    pub search_history_enabled: bool,
    pub search_history_keep_days: u32,
    pub run_history_enabled: bool,
    pub run_history_keep_days: u32,
    pub privacy_mode: bool,
    pub per_lens: PerLensHistory,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerLensHistory {
    pub filename: bool,
    pub content: bool,
    pub audio: bool,
    pub similarity: bool,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            search_history_enabled: true,
            search_history_keep_days: 90,
            run_history_enabled: true,
            run_history_keep_days: 90,
            privacy_mode: false,
            per_lens: PerLensHistory {
                filename: true,
                content: true,
                audio: true,
                similarity: true,
            },
        }
    }
}

impl Default for VolumesConfig {
    fn default() -> Self {
        Self {
            auto_include_fixed: true,
            auto_include_removable: false,
            overrides: Default::default(),
        }
    }
}

impl DaemonState {
    pub fn open(opts: DaemonOptions) -> anyhow::Result<Arc<Self>> {
        let index = if let Some(p) = opts.index_root.as_ref() {
            Index::open(p)?
        } else {
            Index::open_default()?
        };
        let audio_cache_path = opts
            .audio_cache_path
            .clone()
            .unwrap_or_else(|| index.root().join("audio-cache.json"));
        let audio_cache = Arc::new(AudioCache::open(&audio_cache_path)?);
        let property_cache_path = opts
            .property_cache_path
            .clone()
            .unwrap_or_else(|| index.root().join("property-cache.json"));
        let property_cache = Arc::new(PropertyCache::open(&property_cache_path)?);
        let content_hashes = Arc::new(freally_index::ContentHashCache::open(
            &index.root().join("content-hashes.json"),
        ));
        let extractor_registry_root = opts
            .extractor_registry_root
            .clone()
            .unwrap_or_else(|| index.root().join("extractors"));
        let custom_extractors = CustomExtractorRegistry::open(&extractor_registry_root)?;
        let sqlite_row_peek = Arc::new(AtomicBool::new(false));
        let pipeline = ext::default_pipeline_with_row_peek(sqlite_row_peek.clone());
        pipeline.replace_settings(PipelineSettings::default());
        let config_dir = index.root().join("config");
        std::fs::create_dir_all(&config_dir)?;
        // Daemon config files round-trip as JSON — TOML's serializer
        // refuses `Option::None` (`unsupported rust type`), and the
        // VolumeOverride / ExcludeRules / NetworkState DTOs all carry
        // sparse Option fields where None has meaning. JSON serializes
        // them cleanly and is the same on-disk shape every other
        // store in the project uses (audio cache, settings.json,
        // bookmarks.json).
        let volumes = load_or_default::<VolumesConfig>(&config_dir.join("volumes.json"));
        let folders = load_or_default::<Vec<WatchedFolder>>(&config_dir.join("folders.json"));
        let excludes = load_or_default::<ExcludeRules>(&config_dir.join("excludes.json"));
        let network = load_or_default::<NetworkState>(&config_dir.join("network.json"));
        let history = load_or_default::<HistoryConfig>(&config_dir.join("history.json"));
        let catalogs = load_or_default::<CatalogRegistry>(&config_dir.join("catalogs.json"));
        let operations = load_or_default::<OperationJournal>(&config_dir.join("operations.json"));
        // Build 9 (TASK-050): the macros the app last gave, so the `freally`
        // command reads them with the app closed and after a restart. A
        // list that no longer passes (a name a newer syntax took) is none.
        let macros = freally_query::Macros::new(&load_or_default::<Vec<freally_query::Macro>>(
            &config_dir.join(MACROS_FILE),
        ))
        .unwrap_or_default();
        // SRC-M21 — persisted so "files I couldn't index" survives a
        // restart. A user who fixes a permission tomorrow still needs to
        // see what was unreadable yesterday.
        let permissions = load_or_default::<crate::permissions::PermissionLedger>(
            &config_dir.join("permissions.json"),
        );
        Ok(Arc::new(Self {
            watchers: WatcherSupervisor::new(index.clone()),
            index,
            audio_cache,
            property_cache,
            content_hashes,
            sqlite_row_peek,
            pipeline: RwLock::new(pipeline),
            custom_extractors: RwLock::new(custom_extractors),
            volumes: RwLock::new(volumes),
            folders: RwLock::new(folders),
            excludes: RwLock::new(excludes),
            network: RwLock::new(network),
            server: tokio::sync::Mutex::new(ServerSlot::default()),
            history: RwLock::new(history),
            catalogs: RwLock::new(catalogs),
            operations: RwLock::new(operations),
            shared_multi_user: opts.shared_multi_user,
            permissions: Arc::new(std::sync::Mutex::new(permissions)),
            config_dir,
            narrowing: std::sync::Mutex::new(freally_query::Narrowing::new()),
            macros: std::sync::RwLock::new(macros),
            monitor_counts: std::sync::Mutex::new(None),
            stop: tokio::sync::Notify::new(),
        }))
    }

    /// Ask the daemon to stop: it leaves its loop, commits what is pending,
    /// and ends. `daemon.shutdown` set a flag nothing read, so the app's exit
    /// killed its indexer by force, and an update launched its installer
    /// while the indexer still held its own executable open (Gemini's
    /// review, B-10). Asked before anything waits, it is kept until then.
    pub fn request_stop(&self) {
        self.stop.notify_one();
    }

    /// Resolves once the daemon has been asked to stop ([`Self::request_stop`]).
    pub async fn stop_requested(&self) {
        self.stop.notified().await;
    }

    /// SRC-M14. Refresh the catalog registry from the mounted volumes
    /// and install the mount-point table the index stamps rows with.
    /// Idempotent; call at boot and whenever volumes may have changed.
    /// Returns the detected volumes so a caller that also needs them —
    /// `volumes.list` does — pays for one enumeration rather than two.
    /// On Windows `detect()` walks every drive letter with blocking Win32
    /// calls, which a disconnected network drive can stall for seconds.
    pub async fn reconcile_catalogs(&self) -> Vec<freally_rpc::VolumeInfo> {
        let detected = crate::volumes::detect();
        let now = crate::watcher::now_ms();

        let (went_offline, registry_changed) =
            self.catalogs.write().await.reconcile(&detected, now);
        for id in &went_offline {
            // Rows stay in the index — that is the whole point of a
            // catalog. Only the badge changes.
            tracing::info!(volume = %id, "volume detached; retained as an offline catalog");
        }

        // Same predicate the registry uses. A mounted-but-unreadable
        // volume (an empty card reader) has no catalog, so stamping rows
        // with its id would produce hits that can never carry a badge or
        // be reached by `volume:`.
        // Rows are stamped with the *device* key, not the mount id, so a
        // drive that returns on a different letter still answers
        // `volume:` and still badges as itself.
        self.index.set_volume_map(freally_index::VolumeMap::new(
            detected
                .iter()
                .filter(|v| v.status != freally_rpc::VolumeStatus::Offline)
                .map(|v| {
                    (
                        PathBuf::from(&v.mount_point),
                        crate::catalogs::device_key(v).to_string(),
                    )
                }),
        ));

        // Persist whenever the registry changed at all, not only when
        // something went offline. A device seen for the first time is
        // exactly the record that must survive the next unplug, and
        // relying on some later handler to persist it meant a quiet
        // session could lose it.
        if !went_offline.is_empty() || registry_changed {
            if let Err(e) = self.persist().await {
                tracing::warn!(error = %e, "persisting catalogs failed");
            }
        }
        detected
    }

    /// Bring the live watchers in line with the current watched-folder
    /// set. Idempotent; call after anything that adds or removes a folder.
    pub async fn reconcile_watchers(&self) {
        let paths: Vec<String> = self
            .folders
            .read()
            .await
            .iter()
            .map(|f| f.path.clone())
            .collect();
        self.watchers.reconcile(&paths);
    }

    pub async fn persist(&self) -> anyhow::Result<()> {
        write_json(
            &self.config_dir.join("volumes.json"),
            &*self.volumes.read().await,
        )?;
        write_json(
            &self.config_dir.join("folders.json"),
            &*self.folders.read().await,
        )?;
        write_json(
            &self.config_dir.join("excludes.json"),
            &*self.excludes.read().await,
        )?;
        write_json(
            &self.config_dir.join("network.json"),
            &*self.network.read().await,
        )?;
        write_json(
            &self.config_dir.join("history.json"),
            &*self.history.read().await,
        )?;
        write_json(
            &self.config_dir.join("catalogs.json"),
            &*self.catalogs.read().await,
        )?;
        write_json(
            &self.config_dir.join("operations.json"),
            &*self.operations.read().await,
        )?;
        // Cloned out of the lock before writing: `write_json` does file
        // I/O, and holding a std Mutex across it would block the
        // scanner thread that is trying to record the next skip.
        let permissions = {
            let guard = self.permissions.lock().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };
        write_json(&self.config_dir.join("permissions.json"), &permissions)?;
        Ok(())
    }

    /// Write the property cache to disk.
    ///
    /// Deliberately *not* part of [`persist`](Self::persist). That runs
    /// on a dozen unrelated events — a settings change, a folder added,
    /// and once per file operation, so a thousand-file batch rename
    /// calls it a thousand times. The config files it writes are
    /// kilobytes; this cache is one entry per file the lens has looked
    /// at, and rewriting it on each of those would be the most expensive
    /// thing the daemon does.
    ///
    /// Called at shutdown, and a no-op when nothing has changed since
    /// the last one. Every entry is re-derivable from the file it
    /// describes, so a failure costs a re-read rather than data.
    pub fn flush_property_cache(&self) {
        if let Err(e) = self.property_cache.flush() {
            tracing::warn!(error = %e, "property cache flush failed");
        }
        // SRC-N22: the same reasons, the same moment.
        if let Err(e) = self.content_hashes.flush() {
            tracing::warn!(error = %e, "content hash cache flush failed");
        }
    }
}

/// Build 9 (TASK-052): monitors' counts as they were last worked out.
#[derive(Debug, Clone)]
pub struct MonitorCounts {
    /// The index generation they were worked out at.
    pub generation: u64,
    /// When, and how long it took.
    pub at: std::time::Instant,
    pub took: std::time::Duration,
    /// Each monitor's name in lower case, with its count of new files.
    pub counts: Vec<(String, usize)>,
}

/// Build 9 (TASK-050): where the macros are kept, in `config_dir`.
pub(crate) const MACROS_FILE: &str = "macros.json";

fn load_or_default<T: Default + for<'de> Deserialize<'de>>(p: &std::path::Path) -> T {
    match std::fs::read_to_string(p) {
        Ok(s) => match serde_json::from_str::<T>(&s) {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, path = %p.display(), "config parse failed; using default");
                T::default()
            }
        },
        Err(_) => T::default(),
    }
}

pub(crate) fn write_json<T: Serialize>(p: &std::path::Path, v: &T) -> anyhow::Result<()> {
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let s = serde_json::to_string_pretty(v)?;
    // Tmp-rename so a crash mid-write can't truncate the file.
    //
    // The tmp name is unique per call. The RPC server runs a task per
    // request, so two handlers really can be inside `persist()` at once
    // — and with a fixed `foo.json.tmp` they would write the same file
    // and then one would rename a path the other had already consumed,
    // failing the whole persist partway through. Worse, interleaved
    // writes could leave a truncated file that `load_or_default`
    // silently resets to defaults, losing every catalog the user had.
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = p.with_extension(format!("json.{}.{n}.tmp", std::process::id()));
    std::fs::write(&tmp, s)?;
    if let Err(e) = std::fs::rename(&tmp, p) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

// `RescanSchedule` doesn't `Default`, but we still want `Vec<WatchedFolder>::default()`
// to work via `load_or_default`. The blanket `Default` for `Vec<T>` requires no
// default on the contained type, so we don't need one here. This compile-time
// assertion documents that — if a future field on `WatchedFolder` adds a
// `Default` requirement, we want to know.
#[allow(dead_code)]
fn _assert_vec_default() {
    let _: Vec<WatchedFolder> = Vec::new();
    let _: RescanSchedule = RescanSchedule::Never;
}
