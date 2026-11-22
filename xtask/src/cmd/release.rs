//! `cargo run -p xtask -- release` — the release build, with the product's
//! bug-report key in it.
//!
//! ⛔ **The release carries the report key** (owner, 2026-10-01;
//! `apps/freally-ui/src-tauri/src/report.rs`): `keys["sourcerer"].k1` from
//! `~/.freally-bugs/keys.json` (made by Freally Bugs' `deploy.py`) goes into
//! the build's environment as `FREALLY_REPORT_KEY`, which `report::build_key`
//! reads at compile time. It is never printed, and never written into the
//! repository or a log. Without the file the app is built without a key — it
//! offers no Report button and keeps no crash to report — and says so,
//! loudly.
//!
//! ⚠ **Only here.** The gates (`scripts/ci-local.mjs`, `ci.yml`) build
//! without it, so every test build offers nothing, as `report.rs` assumes;
//! a stray `FREALLY_REPORT_KEY` in the shell never decides what a release
//! carries.
//!
//! The build is `pnpm tauri build` in `apps/freally-ui`, in this shell's
//! environment otherwise. The updater's signing key
//! (`TAURI_SIGNING_PRIVATE_KEY` and its password) is the shell's if it
//! holds one, as `release.yml` takes it from the repository's secrets;
//! else it is read from `../freally-updater-key-BACKUP/`, beside this
//! repository (the owner, 2026-11-22), and a release without it stops
//! before it builds anything.
//!
//! Freally Flipcopy's `scripts/release-local.mjs` key handling, the same
//! rules in this repository's build tool.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::workspace_root;

/// This product's slug in Freally Bugs' keys file.
const PRODUCT: &str = "sourcerer";

/// The variable `report::build_key` reads at compile time.
const KEY_VAR: &str = "FREALLY_REPORT_KEY";

/// The release's own config, merged over `tauri.conf.json` (relative to
/// `apps/freally-ui`, where the build runs). ⛔ It declares the indexer and
/// the `freally` command as sidecars, so every installer carries them (found
/// 2026-11-16: none up to 0.23.2 carried the indexer), and builds them
/// first (`scripts/sidecars.mjs`). The app's own config declares none: the
/// gates build the app without them.
pub const RELEASE_CONFIG: &str = "src-tauri/tauri.release.conf.json";

pub fn run() -> Result<()> {
    let key = report_key(&keys_file());
    for line in announce(&key) {
        if key.is_ok() {
            println!("{line}");
        } else {
            eprintln!("{line}");
        }
    }
    // The updater's files are signed last: without a key the build would
    // stop there, after every other step. The shell's key wins, as
    // `release.yml` takes it from the repository's secrets.
    let signing = if std::env::var_os(SIGNING_VAR).is_some() {
        None
    } else {
        let pair = updater_key(&updater_key_dir())
            .map_err(|why| anyhow::anyhow!("no updater key: {why}"))?;
        println!("release: the updater's key (freally-updater-key-BACKUP) signs this release.");
        Some(pair)
    };
    let ui = workspace_root().join("apps").join("freally-ui");
    // ⛔ Never `{:?}` this command: a `Command`'s `Debug` prints the
    // variables it sets, and two of them are keys.
    let status = release_build(
        &ui,
        key.as_deref().ok(),
        signing.as_ref().map(|(k, p)| (k.as_str(), p.as_str())),
    )
    .status()
    .context("could not run `pnpm tauri build`")?;
    if !status.success() {
        bail!("`pnpm tauri build` failed ({status})");
    }
    Ok(())
}

/// Where Freally Bugs keeps the products' report keys.
pub fn keys_file() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".freally-bugs")
        .join("keys.json")
}

/// This product's report key from `file`, as `FREALLY_REPORT_KEY` takes it
/// (`k1:<64 hex>`), or why not. ⛔ The why names the file and never its
/// contents: a JSON parse error quotes the text it choked on.
pub fn report_key(file: &Path) -> Result<String, String> {
    let shown = file.display();
    let text = std::fs::read_to_string(file).map_err(|_| format!("{shown} could not be read"))?;
    let keys: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| format!("{shown} is not JSON"))?;
    let hex = keys
        .get("keys")
        .and_then(|keys| keys.get(PRODUCT))
        .and_then(|product| product.get("k1"))
        .and_then(|k1| k1.as_str())
        .filter(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| format!("{shown} has no keys[\"{PRODUCT}\"].k1 of 64 hex characters"))?;
    Ok(format!("k1:{hex}"))
}

/// What the release says about its key — whether it has one, never what it
/// is.
pub fn announce(key: &Result<String, String>) -> Vec<String> {
    match key {
        Ok(_) => vec![format!(
            "release: the report key (keys[\"{PRODUCT}\"].k1) goes into this release build."
        )],
        Err(why) => vec![
            String::new(),
            format!("release: ⚠⚠⚠ NO REPORT KEY — {why}."),
            "release: ⚠⚠⚠ This build is made WITHOUT one: it offers no Report button and \
             keeps no crash to report."
                .to_owned(),
            String::new(),
        ],
    }
}

/// The variables Tauri signs the updater's files with.
const SIGNING_VAR: &str = "TAURI_SIGNING_PRIVATE_KEY";
const SIGNING_PASSWORD_VAR: &str = "TAURI_SIGNING_PRIVATE_KEY_PASSWORD";

/// Where the updater's key is kept: beside this repository, never in it
/// (the owner, 2026-11-22: a new key, `tests/smoke/phase_13_updater.rs`
/// names its id).
pub fn updater_key_dir() -> PathBuf {
    let root = workspace_root();
    root.parent()
        .unwrap_or(&root)
        .join("freally-updater-key-BACKUP")
}

/// The updater's private key and its password, from `dir`, or why not.
/// ⛔ The why names the file and never its contents.
pub fn updater_key(dir: &Path) -> Result<(String, String), String> {
    let read = |name: &str| {
        let file = dir.join(name);
        std::fs::read_to_string(&file)
            .map(|text| text.trim().to_owned())
            .map_err(|_| format!("{} could not be read", file.display()))
    };
    Ok((
        read("freally-sourcerer.key")?,
        read("freally-sourcerer.key.password")?,
    ))
}

/// The release build: `pnpm tauri build` in `ui`, with `key` as
/// `FREALLY_REPORT_KEY` — or, without one, with no `FREALLY_REPORT_KEY` at
/// all, whatever the shell holds.
/// `signing`, the updater's key and its password, when the shell holds none.
pub fn release_build(ui: &Path, key: Option<&str>, signing: Option<(&str, &str)>) -> Command {
    // `pnpm` is a `.cmd` shim on Windows, and `Command` only adds `.exe`.
    let mut command = Command::new(if cfg!(windows) { "pnpm.cmd" } else { "pnpm" });
    command
        .args(["tauri", "build", "--config", RELEASE_CONFIG])
        .current_dir(ui);
    command.env_remove(KEY_VAR);
    if let Some(key) = key {
        command.env(KEY_VAR, key);
    }
    if let Some((private, password)) = signing {
        command
            .env(SIGNING_VAR, private)
            .env(SIGNING_PASSWORD_VAR, password);
    }
    command
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    fn hex() -> String {
        "ab".repeat(32)
    }

    /// `report_key` of a keys file holding `text` (or of no file at all).
    fn key_of(text: Option<&str>) -> Result<String, String> {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "sourcerer-keys-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("keys.json");
        if let Some(text) = text {
            std::fs::write(&file, text).unwrap();
        }
        let key = report_key(&file);
        let _ = std::fs::remove_dir_all(&dir);
        key
    }

    /// ⛔ Owner, 2026-10-01: a release carries the product's report key,
    /// read from Freally Bugs' keys file.
    #[test]
    fn the_key_is_the_files_keys_sourcerer_k1_as_freally_report_key_takes_it() {
        let keys = serde_json::json!({
            "keys": { "sourcerer": { "k1": hex() }, "unloop": { "k1": "cd".repeat(32) } }
        });
        assert_eq!(key_of(Some(&keys.to_string())), Ok(format!("k1:{}", hex())));
    }

    #[test]
    fn a_missing_or_damaged_file_gives_no_key_and_says_why_without_quoting_it() {
        let truncated = format!("{{\"keys\": {{\"sourcerer\": {{\"k1\": \"{}\"", hex());
        for text in [None, Some(truncated.as_str()), Some("{\"keys\": {}}")] {
            let why = key_of(text).unwrap_err();
            assert!(why.contains("keys.json"), "{why}");
            assert!(!why.contains(&hex()), "the why quoted the key: {why}");
        }
        let not_hex = serde_json::json!({ "keys": { "sourcerer": { "k1": "not hex" } } });
        assert!(key_of(Some(&not_hex.to_string())).is_err());
        let short = serde_json::json!({ "keys": { "sourcerer": { "k1": "ab".repeat(31) } } });
        assert!(key_of(Some(&short.to_string())).is_err());
    }

    /// ⛔ The key goes into the build, and a stray one from the shell never
    /// does: with no key the variable is removed, not inherited.
    #[test]
    fn the_key_goes_into_the_build_and_a_stray_one_never_does() {
        let ui = Path::new("apps/freally-ui");
        let key = format!("k1:{}", hex());
        let set = |command: &Command| -> Vec<(String, Option<String>)> {
            command
                .get_envs()
                .map(|(name, value)| {
                    (
                        name.to_string_lossy().into_owned(),
                        value.map(|v| v.to_string_lossy().into_owned()),
                    )
                })
                .collect()
        };

        let keyed = release_build(ui, Some(&key), None);
        assert_eq!(set(&keyed), [(KEY_VAR.to_owned(), Some(key.clone()))]);
        assert_eq!(
            keyed.get_args().collect::<Vec<_>>(),
            [
                OsStr::new("tauri"),
                OsStr::new("build"),
                OsStr::new("--config"),
                OsStr::new(RELEASE_CONFIG)
            ]
        );
        assert_eq!(keyed.get_current_dir(), Some(ui));

        let keyless = release_build(ui, None, None);
        assert_eq!(set(&keyless), [(KEY_VAR.to_owned(), None)]);
    }

    /// ⛔ **A release carries the indexer and the command** (found
    /// 2026-11-16: no installer up to 0.23.2 carried `freally-indexd`, so an
    /// installed copy started with no index). The release build merges
    /// `tauri.release.conf.json`, which declares both as sidecars; the file
    /// it names is the one beside `tauri.conf.json`.
    #[test]
    fn the_release_build_takes_the_release_config_beside_the_apps_own() {
        let shell = workspace_root()
            .join("apps")
            .join("freally-ui")
            .join("src-tauri");
        assert!(shell.join("tauri.conf.json").is_file());
        assert_eq!(RELEASE_CONFIG, "src-tauri/tauri.release.conf.json");
        assert!(
            workspace_root()
                .join("apps")
                .join("freally-ui")
                .join(RELEASE_CONFIG)
                .is_file(),
            "the release config the build names does not exist"
        );
    }

    /// ⛔ What the release prints says whether there is a key, never what it
    /// is — and says loudly when there is none.
    #[test]
    fn what_the_release_prints_never_holds_the_key() {
        let keyed = announce(&Ok(format!("k1:{}", hex())));
        assert!(keyed.iter().all(|line| !line.contains(&hex())), "{keyed:?}");
        assert!(keyed.iter().any(|line| line.contains("report key")));

        let keyless = announce(&Err("~/.freally-bugs/keys.json could not be read".into()));
        assert!(keyless.iter().any(|line| line.contains("NO REPORT KEY")));
        assert!(
            keyless
                .iter()
                .any(|line| line.contains("keys.json could not be read"))
        );
    }

    /// A scratch folder holding `files` (name, text).
    fn folder_with(files: &[(&str, &str)]) -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "sourcerer-updater-key-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    /// ⛔ The owner, 2026-11-22: a new updater key, its private half and
    /// password kept together beside the repository. The release reads both
    /// and signs the updater's files with them.
    #[test]
    fn the_updater_key_and_its_password_go_into_the_build() {
        let dir = folder_with(&[
            ("freally-sourcerer.key", "the-private-key\n"),
            ("freally-sourcerer.key.password", "the-password"),
        ]);
        let pair = updater_key(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(pair, Ok(("the-private-key".into(), "the-password".into())));

        let signed = release_build(
            Path::new("apps/freally-ui"),
            None,
            Some(("the-private-key", "the-password")),
        );
        let envs: Vec<_> = signed
            .get_envs()
            .map(|(name, value)| (name.to_owned(), value.map(OsStr::to_owned)))
            .collect();
        assert!(envs.contains(&(SIGNING_VAR.into(), Some("the-private-key".into()))));
        assert!(envs.contains(&(SIGNING_PASSWORD_VAR.into(), Some("the-password".into()))));
    }

    #[test]
    fn a_missing_half_says_which_file_and_quotes_nothing() {
        let no_key = folder_with(&[("freally-sourcerer.key.password", "the-password")]);
        let no_password = folder_with(&[("freally-sourcerer.key", "the-private-key")]);
        let (a, b) = (updater_key(&no_key), updater_key(&no_password));
        let _ = std::fs::remove_dir_all(&no_key);
        let _ = std::fs::remove_dir_all(&no_password);
        let a = a.unwrap_err();
        assert!(
            a.contains("freally-sourcerer.key") && !a.contains("the-password"),
            "{a}"
        );
        let b = b.unwrap_err();
        assert!(
            b.contains("freally-sourcerer.key.password") && !b.contains("the-private-key"),
            "{b}"
        );
    }

    #[test]
    fn the_updater_key_is_kept_beside_the_repository_never_in_it() {
        let dir = updater_key_dir();
        assert!(dir.ends_with("freally-updater-key-BACKUP"), "{dir:?}");
        assert_eq!(dir.parent(), workspace_root().parent());
    }
}
