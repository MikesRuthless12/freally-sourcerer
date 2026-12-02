//! `settings.apply` payload — a typed container for every index-affecting
//! settings change the UI dispatches to the daemon.
//!
//! The Tauri side calls `settings.apply` with the subset of fields it
//! wants the daemon to acknowledge, and the daemon mutates the relevant
//! state slots, then persists.

use serde::{Deserialize, Serialize};

use std::sync::atomic::Ordering;

use crate::state::DaemonState;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SettingsApply {
    #[serde(default)]
    pub auto_include_fixed: Option<bool>,
    #[serde(default)]
    pub auto_include_removable: Option<bool>,
    /// Default ExtractorMode at the pipeline level.
    #[serde(default)]
    pub default_extractor_mode: Option<freally_rpc::ExtractorMode>,
    /// Memory budget in MiB for in-process extraction.
    #[serde(default)]
    pub extractor_memory_mb: Option<u32>,
    /// Time budget per extraction in ms.
    #[serde(default)]
    pub extractor_time_ms: Option<u32>,
    /// SRC-N01 — the property lens as a whole.
    #[serde(default)]
    pub property_lens_enabled: Option<bool>,
    /// Property groups the user switched off, by registry key
    /// (`image`, `exif`, `font`, …). Absent means "no change"; an empty
    /// list means "all of them back on".
    #[serde(default)]
    pub property_groups_disabled: Option<Vec<String>>,
    /// Per-extraction budget in ms, applied to every group.
    #[serde(default)]
    pub property_budget_ms: Option<u32>,
    /// SRC-N15 — index the first rows of `.db` text columns.
    #[serde(default)]
    pub property_sqlite_row_peek: Option<bool>,
    /// Build 9 (TASK-050): every macro, the whole list each time. A list
    /// with a refused macro changes nothing and says why.
    #[serde(default)]
    pub macros: Option<Vec<freally_query::Macro>>,
}

impl SettingsApply {
    pub async fn run(self, state: &DaemonState) -> anyhow::Result<()> {
        // First, so a refused list fails the call before anything else changes.
        if let Some(list) = &self.macros {
            let macros = freally_query::Macros::new(list)?;
            crate::state::write_json(&state.config_dir.join(crate::state::MACROS_FILE), list)?;
            *state.macros.write().unwrap_or_else(|e| e.into_inner()) = macros;
        }
        if let Some(b) = self.auto_include_fixed {
            state.volumes.write().await.auto_include_fixed = b;
        }
        if let Some(b) = self.auto_include_removable {
            state.volumes.write().await.auto_include_removable = b;
        }
        if let Some(m) = self.default_extractor_mode {
            let pipeline = state.pipeline.write().await;
            let mut snap = pipeline.settings_snapshot();
            snap.default_mode = match m {
                freally_rpc::ExtractorMode::Eager => freally_extractors::ExtractorMode::Eager,
                freally_rpc::ExtractorMode::Lazy => freally_extractors::ExtractorMode::Lazy,
                freally_rpc::ExtractorMode::Disabled => freally_extractors::ExtractorMode::Disabled,
            };
            pipeline.replace_settings(snap);
        }
        if let Some(mb) = self.extractor_memory_mb {
            let pipeline = state.pipeline.write().await;
            let mut snap = pipeline.settings_snapshot();
            snap.memory_ceiling_bytes = (mb as usize).saturating_mul(1024 * 1024);
            pipeline.replace_settings(snap);
        }
        if let Some(ms) = self.extractor_time_ms {
            let pipeline = state.pipeline.write().await;
            let mut snap = pipeline.settings_snapshot();
            snap.time_budget = std::time::Duration::from_millis(ms as u64);
            pipeline.replace_settings(snap);
        }
        if let Some(on) = self.property_lens_enabled {
            state.property_cache.set_enabled(on);
        }
        if let Some(disabled) = self.property_groups_disabled.as_ref() {
            // Set the whole world from the payload rather than
            // diffing: the UI sends its complete state, and a
            // partially-applied set is how a toggle ends up stuck on.
            for group in freally_properties::PropertyGroup::ALL {
                let off = disabled
                    .iter()
                    .any(|d| d.eq_ignore_ascii_case(group.as_str()));
                state.property_cache.set_group_enabled(*group, !off);
            }
        }
        if let Some(ms) = self.property_budget_ms {
            // Floored before it is used. The settings spinner has
            // `min=50`, but nothing on the wire enforces that, and a
            // zero would arm an already-expired deadline on every
            // extraction: every file back with no properties, no
            // error, and no way to tell that from a lens that simply
            // found nothing.
            const MIN_BUDGET_MS: u32 = 10;
            // One number for the whole lens, spread with the ratio the
            // defaults encode — writing it into all eleven groups
            // verbatim would silently delete SQLite's larger budget.
            state
                .property_cache
                .set_budget_for_all(std::time::Duration::from_millis(
                    ms.max(MIN_BUDGET_MS) as u64
                ));
        }
        if let Some(on) = self.property_sqlite_row_peek {
            // SRC-N15. The switch lives on the *content* extractor —
            // this crate's property cache never reads a row — and the
            // pipeline holds it behind a shared flag so flipping it does
            // not mean rebuilding the extractor set.
            state.sqlite_row_peek.store(on, Ordering::Relaxed);
        }
        state.persist().await?;
        Ok(())
    }
}

/// A short fingerprint the UI shows for the HTTPS API's token.
///
/// ⚠ There is no token yet: the HTTPS server is unbuilt and only records
/// its switch (Live-To-Do row 49, the roadmap's open decision 28), so this
/// is made from the clock and stands for nothing. When the server is
/// built, the token is minted from the OS's randomness, kept owner-only,
/// and this fingerprint derived from it with BLAKE3 (Gemini's review,
/// S-32).
pub fn random_token_fingerprint() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let h = blake_hash(&n.to_le_bytes());
    h.chars().take(12).collect()
}

fn blake_hash(b: &[u8]) -> String {
    // Avoid pulling in blake3 just for this — use a tiny FNV-1a so the
    // crate stays leaner. The fingerprint is non-secret display text.
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut h = FNV_OFFSET;
    for &c in b {
        h ^= c as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    format!("{h:016x}")
}
