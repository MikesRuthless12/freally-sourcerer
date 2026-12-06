//! Build 13 (TASK-071): another PC's Sourcerer, searched from this window (Tools › Connect to
//! Another Sourcerer…). The person types its address and pastes the token it showed; the
//! first time, the certificate that answers is shown to compare with the one on that PC
//! (Options › Search From Another PC), and only once they say it matches is it remembered.
//! A remembered PC whose certificate changes is refused until the person forgets it.
//!
//! Remembered PCs live in `remotes.json` beside `settings.json`, token and all: the person's
//! own, in their own app folder, never in an exported settings file, and never handed back
//! to the page. The connection itself lasts as long as the app does.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use freally_http::{ClientError, Remote, SearchRequest, SearchResponse};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

/// Told to every window when the PC searched changes, so each searches what the app does.
pub const CHANGED: &str = "remote-changed";

/// Whether the app is connected to another PC (every window searches it then).
static CONNECTED: AtomicBool = AtomicBool::new(false);

/// ⛔ While connected to another PC, nothing here opens, previews or changes a file. A path
/// another PC found is that PC's, and the same path here is another file: deleting, renaming
/// or opening "it" would act on this PC's file of the same name. Every command that opens,
/// reads or changes a result's file asks this first (`no_file_command_forgets_it` holds it).
pub fn local_files_only() -> Result<(), String> {
    if CONNECTED.load(Ordering::Acquire) {
        Err("connected to another PC: its files are opened on that PC, not this one".into())
    } else {
        Ok(())
    }
}

/// One PC this one has connected to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Known {
    pub address: String,
    /// What it calls itself.
    pub name: String,
    pub fingerprint: String,
    pub token: String,
}

/// A remembered PC as the page sees it: never its token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnownView {
    pub address: String,
    pub name: String,
    pub fingerprint: String,
}

impl From<&Known> for KnownView {
    fn from(k: &Known) -> Self {
        Self {
            address: k.address.clone(),
            name: k.name.clone(),
            fingerprint: k.fingerprint.clone(),
        }
    }
}

/// Why connecting or searching failed, for the page to say in the person's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteError {
    /// `address`, `unreachable`, `changed`, `token`, `tries`, `refused`, `timeout`,
    /// `not-connected`, `unknown`.
    pub kind: &'static str,
    pub detail: String,
}

impl From<ClientError> for RemoteError {
    fn from(e: ClientError) -> Self {
        let kind = match &e {
            ClientError::Address(_) => "address",
            ClientError::Connect(_) => "unreachable",
            ClientError::CertificateChanged { .. } => "changed",
            ClientError::Unauthorized => "token",
            ClientError::TooManyTries => "tries",
            ClientError::Refused { .. } | ClientError::Protocol(_) => "refused",
            ClientError::Timeout => "timeout",
        };
        let detail = match e {
            ClientError::Refused { message, .. } => message,
            other => other.to_string(),
        };
        Self { kind, detail }
    }
}

fn error(kind: &'static str, detail: impl Into<String>) -> RemoteError {
    RemoteError {
        kind,
        detail: detail.into(),
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct KnownFile {
    #[serde(default)]
    known: Vec<Known>,
}

pub struct RemoteStore {
    path: PathBuf,
    known: Mutex<Vec<Known>>,
    /// The PC this window searches, while connected.
    active: Mutex<Option<Known>>,
}

impl RemoteStore {
    pub fn new(app: &AppHandle) -> Self {
        Self::at(crate::commands::settings::app_data_root(app).join("remotes.json"))
    }

    fn at(path: PathBuf) -> Self {
        let known = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<KnownFile>(&s).ok())
            .unwrap_or_default()
            .known;
        Self {
            path,
            known: Mutex::new(known),
            active: Mutex::new(None),
        }
    }

    fn known(&self) -> std::sync::MutexGuard<'_, Vec<Known>> {
        self.known.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn active(&self) -> std::sync::MutexGuard<'_, Option<Known>> {
        self.active.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The PC searched now, and with it whether this PC's files may be acted on.
    fn set_active(&self, pc: Option<Known>) {
        let mut active = self.active();
        CONNECTED.store(pc.is_some(), Ordering::Release);
        *active = pc;
    }

    fn remembered(&self, address: &str) -> Option<Known> {
        self.known()
            .iter()
            .find(|k| same_address(&k.address, address))
            .cloned()
    }

    fn views(&self) -> Vec<KnownView> {
        self.known().iter().map(KnownView::from).collect()
    }

    /// `one` remembered in place of any other at its address, and kept.
    fn remember(&self, one: Known) {
        let mut known = self.known();
        known.retain(|k| !same_address(&k.address, &one.address));
        known.push(one);
        if let Err(e) = save(&self.path, &known) {
            tracing::warn!("the remembered PCs could not be kept: {e}");
        }
    }

    fn forget(&self, address: &str) {
        let mut known = self.known();
        known.retain(|k| !same_address(&k.address, address));
        if let Err(e) = save(&self.path, &known) {
            tracing::warn!("the remembered PCs could not be kept: {e}");
        }
        drop(known);
        let searched_here = self
            .active()
            .as_ref()
            .is_some_and(|a| same_address(&a.address, address));
        if searched_here {
            self.set_active(None);
        }
    }
}

fn same_address(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// Written to a file of its own first, then put in place; readable by its owner alone where
/// the system says so (Unix).
fn save(path: &Path, known: &[Known]) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(&KnownFile {
        known: known.to_vec(),
    })
    .map_err(std::io::Error::other)?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?
            .write_all(json.as_bytes())?;
    }
    #[cfg(not(unix))]
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// What answers at an address, before anything is sent to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Probe {
    pub fingerprint: String,
    /// Remembered at this address, with this certificate: connect without asking.
    pub known: bool,
    /// Remembered at this address with another certificate: refused.
    pub changed: bool,
    /// A token is remembered for it, so none need be pasted.
    pub has_token: bool,
}

#[tauri::command]
pub async fn remote_probe(
    address: String,
    store: State<'_, RemoteStore>,
) -> Result<Probe, RemoteError> {
    let fingerprint = freally_http::fingerprint_of(&address).await?;
    let remembered = store.remembered(&address);
    Ok(Probe {
        known: remembered
            .as_ref()
            .is_some_and(|k| k.fingerprint.eq_ignore_ascii_case(&fingerprint)),
        changed: remembered
            .as_ref()
            .is_some_and(|k| !k.fingerprint.eq_ignore_ascii_case(&fingerprint)),
        has_token: remembered.is_some(),
        fingerprint,
    })
}

/// Connects to the PC at `address` with the certificate the person accepted (`fingerprint`)
/// and `token` (empty: the one remembered), and remembers it.
#[tauri::command]
pub async fn remote_connect(
    address: String,
    token: String,
    fingerprint: String,
    app: AppHandle,
    store: State<'_, RemoteStore>,
) -> Result<KnownView, RemoteError> {
    let remembered = store.remembered(&address);
    if let Some(r) = &remembered
        && !r.fingerprint.eq_ignore_ascii_case(&fingerprint)
    {
        return Err(error("changed", "forget it in Options first"));
    }
    let token = match token.trim() {
        "" => remembered
            .map(|r| r.token)
            .ok_or_else(|| error("token", "no token was given"))?,
        given => given.to_string(),
    };
    let remote = Remote {
        address: address.trim().to_string(),
        token,
        fingerprint,
    };
    let hello = freally_http::hello(&remote).await?;
    let known = Known {
        address: remote.address,
        name: hello.name,
        fingerprint: remote.fingerprint,
        token: remote.token,
    };
    store.remember(known.clone());
    let view = KnownView::from(&known);
    store.set_active(Some(known));
    let _ = app.emit(CHANGED, ());
    Ok(view)
}

#[tauri::command]
pub fn remote_disconnect(app: AppHandle, store: State<'_, RemoteStore>) {
    store.set_active(None);
    let _ = app.emit(CHANGED, ());
}

#[tauri::command]
pub fn remote_active(store: State<'_, RemoteStore>) -> Option<KnownView> {
    store.active().as_ref().map(KnownView::from)
}

#[tauri::command]
pub fn remote_known(store: State<'_, RemoteStore>) -> Vec<KnownView> {
    store.views()
}

#[tauri::command]
pub fn remote_forget(
    address: String,
    app: AppHandle,
    store: State<'_, RemoteStore>,
) -> Vec<KnownView> {
    store.forget(&address);
    let _ = app.emit(CHANGED, ());
    store.views()
}

/// A search of the PC this window is connected to.
#[tauri::command]
pub async fn remote_search(
    query: String,
    limit: u32,
    store: State<'_, RemoteStore>,
) -> Result<SearchResponse, RemoteError> {
    let active = store
        .active()
        .clone()
        .ok_or_else(|| error("not-connected", ""))?;
    let remote = Remote {
        address: active.address,
        token: active.token,
        fingerprint: active.fingerprint,
    };
    Ok(freally_http::search(&remote, &SearchRequest { query, limit }).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(address: &str, fingerprint: &str) -> Known {
        Known {
            address: address.into(),
            name: "DESK".into(),
            fingerprint: fingerprint.into(),
            token: "secret-token".into(),
        }
    }

    #[test]
    fn a_pc_is_remembered_once_and_kept_across_starts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("remotes.json");
        let store = RemoteStore::at(path.clone());
        store.remember(pc("192.168.1.20", "AA"));
        store.remember(pc(" 192.168.1.20 ", "BB"));
        assert_eq!(store.views().len(), 1, "one entry an address");
        let again = RemoteStore::at(path);
        assert_eq!(again.remembered("192.168.1.20").unwrap().fingerprint, "BB");
    }

    #[test]
    fn forgetting_the_pc_searched_disconnects_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = RemoteStore::at(dir.path().join("remotes.json"));
        store.remember(pc("desk-pc", "AA"));
        store.set_active(store.remembered("desk-pc"));
        assert!(
            local_files_only().is_err(),
            "connected: this PC's files are not acted on"
        );
        store.forget("DESK-PC");
        assert!(store.views().is_empty());
        assert!(store.active().is_none());
        assert!(local_files_only().is_ok(), "disconnected: they are again");
    }

    /// ⛔ Every command that opens, reads or changes a result's file asks first whether
    /// the app is connected to another PC: its paths are that PC's, never this one's.
    #[test]
    fn no_file_command_forgets_it() {
        let commands = [
            (
                "files.rs",
                [
                    "files_open",
                    "files_reveal",
                    "quick_look_native",
                    "files_delete",
                    "files_thumbnail",
                    "files_preview",
                    "files_go_to",
                ]
                .as_slice(),
            ),
            ("media.rs", &["media_waveform", "media_bytes"]),
            (
                "shell_verbs.rs",
                &[
                    "open_with_candidates",
                    "open_with",
                    "copy_file_contents",
                    "copy_files_as_objects",
                    "open_terminal_here",
                    "run_custom_command",
                ],
            ),
            ("content_view.rs", &["content_document"]),
            ("rename.rs", &["files_rename_preview", "files_rename_apply"]),
            (
                "annotations.rs",
                &[
                    "annotations_tags",
                    "annotations_note",
                    "collections_add",
                    "collections_remove",
                ],
            ),
        ];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("commands");
        for (file, names) in commands {
            let text = std::fs::read_to_string(dir.join(file)).unwrap();
            for name in names {
                let at = text
                    .find(&format!("fn {name}("))
                    .or_else(|| text.find(&format!("fn {name}<")))
                    .unwrap_or_else(|| panic!("{file}: no {name}"));
                let body = &text[at..];
                let open = body.find('{').unwrap();
                let first = body[open + 1..].trim_start();
                assert!(
                    first.starts_with("crate::remote::local_files_only()?;"),
                    "{file}: {name} acts on a file without asking whether it is this PC's"
                );
            }
        }
    }

    /// Review of Build 13: a window opened before the app connected kept searching this PC
    /// while the app refused that PC's files. Every change of the PC searched tells every window.
    #[test]
    fn every_window_is_told_when_the_pc_searched_changes() {
        let src = include_str!("remote.rs");
        for name in ["remote_connect", "remote_disconnect", "remote_forget"] {
            let at = src
                .find(&format!("pub fn {name}("))
                .or_else(|| src.find(&format!("pub async fn {name}(")));
            let body = &src[at.unwrap_or_else(|| panic!("no {name}"))..];
            let end = body.find("\n}\n").unwrap();
            assert!(
                body[..end].contains("app.emit(CHANGED"),
                "{name} does not tell the windows"
            );
        }
    }

    #[test]
    fn the_page_is_never_given_a_token() {
        let view = serde_json::to_string(&KnownView::from(&pc("desk-pc", "AA"))).unwrap();
        assert!(
            !view.contains("secret-token") && !view.contains("token"),
            "{view}"
        );
    }

    #[test]
    fn each_failure_has_a_kind_the_page_can_say() {
        let kinds: Vec<&str> = [
            ClientError::Address("x".into()),
            ClientError::Connect("refused".into()),
            ClientError::CertificateChanged {
                expected: "A".into(),
                found: "B".into(),
            },
            ClientError::Unauthorized,
            ClientError::TooManyTries,
            ClientError::Refused {
                status: 403,
                message: "Privacy Mode is on".into(),
            },
            ClientError::Timeout,
        ]
        .into_iter()
        .map(|e| RemoteError::from(e).kind)
        .collect();
        assert_eq!(
            kinds,
            [
                "address",
                "unreachable",
                "changed",
                "token",
                "tries",
                "refused",
                "timeout"
            ]
        );
        assert_eq!(
            RemoteError::from(ClientError::Refused {
                status: 403,
                message: "Privacy Mode is on".into()
            })
            .detail,
            "Privacy Mode is on"
        );
    }
}
