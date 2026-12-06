//! TOML manifest schema for custom extractors.

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("toml: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("manifest declares no formats")]
    NoFormats,

    #[error("manifest sidecar `{0}` does not exist")]
    SidecarMissing(String),

    #[error("invalid magic byte spec `{0}`")]
    InvalidMagic(String),

    #[error("manifest id `{0}` contains characters outside [A-Za-z0-9._-]")]
    InvalidId(String),

    #[error("manifest sidecar path `{0}` is absolute or contains `..`")]
    SidecarTraversal(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub display_name: String,
    pub version: String,
    pub formats: Vec<String>,
    #[serde(default)]
    pub magic: Vec<String>,
    pub sidecar: String,
    #[serde(default = "default_time_budget_ms")]
    pub time_budget_ms: u32,
    #[serde(default = "default_memory_budget_mb")]
    pub memory_budget_mb: u32,
}

fn default_time_budget_ms() -> u32 {
    1000
}

/// The most a manifest may ask for (Gemini's review, S-19): its own budgets
/// had no ceiling, four billion milliseconds of fuel and any memory.
pub const MAX_TIME_BUDGET_MS: u32 = 10_000;
pub const MAX_MEMORY_BUDGET_MB: u32 = 1_024;
fn default_memory_budget_mb() -> u32 {
    64
}

impl Manifest {
    /// Read a `*.toml` manifest from disk + verify the sidecar exists.
    pub fn load(toml_path: &Path) -> Result<Manifest, ManifestError> {
        let raw = std::fs::read_to_string(toml_path)?;
        let mut m: Manifest = toml::from_str(&raw)?;
        // Normalize formats to lowercase.
        for f in m.formats.iter_mut() {
            *f = f.to_ascii_lowercase();
        }
        if m.formats.is_empty() {
            return Err(ManifestError::NoFormats);
        }
        // Validate `id` characters — the id is keyed in registry maps
        // *and* surfaced in user-facing UI text. Reject anything outside
        // `[A-Za-z0-9._-]` so a hostile manifest with a Unicode RTL
        // override or a control character cannot spoof a legitimate
        // entry's display name.
        if m.id.is_empty()
            || !m
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
        {
            return Err(ManifestError::InvalidId(m.id.clone()));
        }
        m.time_budget_ms = m.time_budget_ms.min(MAX_TIME_BUDGET_MS);
        m.memory_budget_mb = m.memory_budget_mb.min(MAX_MEMORY_BUDGET_MB);
        // Validate sidecar — one file name in the extractor's own folder: no
        // separator, no drive (`C:evil.wasm` is drive-relative), no `..`, no
        // leading dot — so the join below cannot leave the folder (Gemini's
        // review, S-20: a drive prefix and a subfolder both passed).
        if m.sidecar.starts_with('.')
            || !m
                .sidecar
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return Err(ManifestError::SidecarTraversal(m.sidecar.clone()));
        }
        let sidecar_path = toml_path
            .parent()
            .map(|p| p.join(&m.sidecar))
            .unwrap_or_else(|| std::path::PathBuf::from(&m.sidecar));
        if !sidecar_path.exists() {
            return Err(ManifestError::SidecarMissing(m.sidecar.clone()));
        }
        // and a real file there, not a link to one elsewhere
        if std::fs::symlink_metadata(&sidecar_path).is_ok_and(|meta| meta.file_type().is_symlink())
        {
            return Err(ManifestError::SidecarTraversal(m.sidecar.clone()));
        }
        // Validate magic specs are parseable so the registry can reject
        // bad manifests at load time.
        for spec in &m.magic {
            parse_magic(spec)?;
        }
        Ok(m)
    }
}

/// Parse a magic-byte spec like `"0x23 0x20"` or `"PK\x03\x04"` into
/// a byte sequence. Hex bytes only for now (simplest secure default).
pub fn parse_magic(spec: &str) -> Result<Vec<u8>, ManifestError> {
    let mut out = Vec::new();
    for tok in spec.split_whitespace() {
        let s = tok
            .strip_prefix("0x")
            .or_else(|| tok.strip_prefix("0X"))
            .ok_or_else(|| ManifestError::InvalidMagic(spec.into()))?;
        if s.len() != 2 {
            return Err(ManifestError::InvalidMagic(spec.into()));
        }
        let b = u8::from_str_radix(s, 16).map_err(|_| ManifestError::InvalidMagic(spec.into()))?;
        out.push(b);
    }
    if out.is_empty() {
        return Err(ManifestError::InvalidMagic(spec.into()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn round_trip_minimal_manifest() {
        let tmp = TempDir::new().unwrap();
        let toml_path = tmp.path().join("ext.toml");
        let wasm_path = tmp.path().join("ext.wasm");
        std::fs::write(&wasm_path, b"\x00asm\x01\x00\x00\x00").unwrap();
        std::fs::write(
            &toml_path,
            r#"id = "ext.test"
display_name = "Test"
version = "0.1.0"
formats = ["test"]
sidecar = "ext.wasm"
"#,
        )
        .unwrap();
        let m = Manifest::load(&toml_path).unwrap();
        assert_eq!(m.id, "ext.test");
        assert_eq!(m.formats, vec!["test"]);
        assert_eq!(m.time_budget_ms, 1000);
    }

    fn load_with(sidecar: &str, extra: &str) -> Result<Manifest, ManifestError> {
        let tmp = TempDir::new().unwrap();
        std::fs::create_dir_all(tmp.path().join("sub")).unwrap();
        std::fs::write(tmp.path().join("ext.wasm"), b"\x00asm\x01\x00\x00\x00").unwrap();
        std::fs::write(tmp.path().join("sub").join("evil.wasm"), b"x").unwrap();
        let toml_path = tmp.path().join("ext.toml");
        std::fs::write(
            &toml_path,
            format!(
                "id = \"ext.test\"\ndisplay_name = \"T\"\nversion = \"0.1.0\"\nformats = [\"t\"]\nsidecar = \"{sidecar}\"\n{extra}"
            ),
        )
        .unwrap();
        Manifest::load(&toml_path)
    }

    /// S-20 (Gemini, 2026-12-01): the sidecar is one file name in the
    /// extractor's own folder: a drive-relative `C:evil.wasm` or a subfolder
    /// passed the check that promised a single path component.
    #[test]
    fn the_sidecar_is_one_file_name_in_its_folder() {
        assert!(load_with("ext.wasm", "").is_ok());
        for bad in ["C:evil.wasm", "sub/evil.wasm"] {
            assert!(
                matches!(load_with(bad, ""), Err(ManifestError::SidecarTraversal(_))),
                "{bad}"
            );
        }
    }

    /// S-19 (Gemini, 2026-12-01): a manifest's own budgets have a ceiling: it
    /// could ask for four billion milliseconds and any amount of memory.
    #[test]
    fn a_manifest_cannot_raise_its_budgets_without_limit() {
        let m = load_with(
            "ext.wasm",
            "time_budget_ms = 4000000000\nmemory_budget_mb = 100000\n",
        )
        .unwrap();
        assert_eq!(m.time_budget_ms, MAX_TIME_BUDGET_MS);
        assert_eq!(m.memory_budget_mb, MAX_MEMORY_BUDGET_MB);
    }

    #[test]
    fn parses_magic_hex() {
        let bs = parse_magic("0x23 0x20").unwrap();
        assert_eq!(bs, vec![0x23, 0x20]);
    }

    #[test]
    fn rejects_bad_magic() {
        assert!(parse_magic("23 20").is_err());
        assert!(parse_magic("0xZZ").is_err());
        assert!(parse_magic("").is_err());
    }
}
