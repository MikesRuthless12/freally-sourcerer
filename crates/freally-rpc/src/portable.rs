//! Portable mode (SRC-M17) — every byte the app writes lives in a
//! `Data/` folder beside the executable, and nothing is registered with
//! the OS.
//!
//! Turned on either by passing `--portable` (any of the three binaries)
//! or by dropping an empty `portable.flag` file beside the executable.
//! The flag file is what makes a downloaded zip / AppImage portable
//! without the user having to remember a switch, and it is what a
//! USB-stick install relies on: double-clicking the binary is enough.
//!
//! This lives in `freally-rpc` because it is the only crate all three
//! binaries — the Tauri shell, `freally-indexd`, and the `freally` CLI —
//! already depend on, and it already owns the sibling problem of
//! resolving the socket path.
//!
//! ## What does *not* move into `Data/`
//!
//! The RPC socket. A portable install is typically on a USB stick, and
//! a stick is typically FAT32 or exFAT — filesystems that cannot hold a
//! Unix domain socket at all, and that have no permission bits for the
//! 0600-plus-peer-uid check the transport relies on. So the socket
//! stays on the host, in the temp directory, under a name derived from
//! the portable root: that keeps a portable instance from colliding
//! with an installed one, or with a second stick, while keeping the
//! auth story unchanged.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::path::SocketPath;

/// Marker file that turns portable mode on with no command line.
pub const FLAG_FILE: &str = "portable.flag";

/// The one folder a portable install writes to.
pub const DATA_DIR: &str = "Data";

static FORCED: AtomicBool = AtomicBool::new(false);
static INSTALL_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
static FLAG_PRESENT: OnceLock<bool> = OnceLock::new();

/// Turn portable mode on explicitly — the `--portable` switch. Safe to
/// call more than once, and safe to call before anything has read
/// [`is_active`].
///
/// Call this during argument parsing, before any path is resolved.
/// Nothing in this module caches the *answer* to `is_active`, only the
/// two inputs to it, so a late call still takes effect — but a path
/// already handed out will not move.
pub fn activate() {
    FORCED.store(true, Ordering::Release);
}

/// Is portable mode on for this process?
pub fn is_active() -> bool {
    if FORCED.load(Ordering::Acquire) {
        return true;
    }
    *FLAG_PRESENT.get_or_init(|| {
        install_dir()
            .map(|d| d.join(FLAG_FILE).is_file())
            .unwrap_or(false)
    })
}

/// The directory a portable install treats as "beside the executable".
///
/// Normally the executable's own directory. On macOS an app bundle puts
/// the binary three levels down in `Freally.app/Contents/MacOS/`, and
/// writing user data *inside* the bundle would break code signing and
/// fail outright on a read-only mount — so the bundle's own parent is
/// used instead, which is also where a user dragging `Freally.app` onto
/// a stick would expect `Data/` to appear.
pub fn install_dir() -> Option<PathBuf> {
    INSTALL_DIR
        .get_or_init(|| std::env::current_exe().ok().and_then(|exe| base_for(&exe)))
        .clone()
}

/// Pure form of [`install_dir`], split out so it is testable without a
/// real executable on disk.
fn base_for(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if let Some(outside) = bundle_parent(dir) {
        return Some(outside);
    }
    Some(dir.to_path_buf())
}

/// For `…/Freally.app/Contents/MacOS`, the directory holding
/// `Freally.app`. `None` for any other shape.
fn bundle_parent(dir: &Path) -> Option<PathBuf> {
    if dir.file_name()? != "MacOS" {
        return None;
    }
    let contents = dir.parent()?;
    if contents.file_name()? != "Contents" {
        return None;
    }
    let bundle = contents.parent()?;
    if !bundle.file_name()?.to_str()?.ends_with(".app") {
        return None;
    }
    bundle.parent().map(Path::to_path_buf)
}

/// `Data/` for this install — `None` when portable mode is off, or when
/// the executable's own path could not be read.
pub fn data_dir() -> Option<PathBuf> {
    if !is_active() {
        return None;
    }
    Some(install_dir()?.join(DATA_DIR))
}

/// `Data/index` — what `--index-root` is set to in portable mode.
pub fn index_root() -> Option<PathBuf> {
    Some(data_dir()?.join("index"))
}

/// `Data/logs` — where a portable install writes log files, since a
/// double-clicked binary has no console to write to.
pub fn log_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("logs"))
}

/// Open `<log_dir>/<name>` for appending, creating the directory if a
/// portable install has not written a log before.
///
/// `None` when this is not a portable install, when the directory
/// cannot be created, or when the file cannot be opened — a log that
/// will not open is not a reason to refuse to start.
///
/// Lives here rather than in each binary because both of them had a
/// byte-identical copy that differed only in the filename, and both
/// already depend on this module for `log_dir`.
pub fn open_log(name: &str) -> Option<std::fs::File> {
    let dir = log_dir()?;
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(name))
        .ok()
}

/// Socket / pipe for this portable install, kept off the stick and
/// namespaced by the portable root so two instances never collide.
///
/// See the module note: the socket deliberately does not live in
/// `Data/`.
///
/// It also deliberately does not live *directly* in the temp directory.
/// `std::env::temp_dir()` is `/tmp` on Linux — mode 1777, writable by
/// every local account — and the tag is a plain hash of a guessable
/// path, so any local user could pre-bind the exact name and have the
/// shell connect to them instead of to the real daemon. The transport
/// authenticates the *peer* of a listener it owns; a client connecting
/// out checks nothing, so squatting the path is impersonation, and a
/// forged `query:batch` mints `Provenance::QueryHit` for paths of the
/// attacker's choosing.
///
/// So: an owner-only directory, and the socket inside it.
/// `$XDG_RUNTIME_DIR` is already per-user and 0700 where it exists;
/// otherwise a uid-tagged subdirectory that this process creates itself.
#[cfg(not(windows))]
pub fn socket_path() -> Option<SocketPath> {
    let tag = tag_for(&data_dir()?);
    let dir = private_runtime_dir(&tag)?;
    Some(SocketPath::Path(dir.join("indexd.sock")))
}

/// The endpoint this process uses: a portable install's own, else
/// `default`'s.
///
/// ⛔ A portable install whose own directory cannot be made safely is an
/// error, never the installed daemon's endpoint (Gemini's review, S-12:
/// every caller fell back to it in silence).
pub fn socket_path_or(default: impl FnOnce() -> SocketPath) -> Result<SocketPath, String> {
    if data_dir().is_none() {
        return Ok(default());
    }
    socket_path().ok_or_else(|| {
        "portable mode: no private directory for the indexer's socket could be made,          and the installed daemon's is not this install's"
            .to_string()
    })
}

#[cfg(windows)]
pub fn socket_path() -> Option<SocketPath> {
    // Named pipes are not filesystem objects and the pipe's DACL is set
    // by the server, so the squatting problem above does not apply.
    let tag = tag_for(&data_dir()?);
    let base = crate::path::default_pipe_name();
    Some(SocketPath::Pipe(format!("{base}-{tag}")))
}

/// A directory only this user can write to, created if absent.
#[cfg(not(windows))]
fn private_runtime_dir(tag: &str) -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        // No XDG_RUNTIME_DIR (macOS, or a bare login shell): fall back
        // to the temp dir but never to a *shared* name inside it — the
        // uid tag means another account's directory is a different
        // directory, and `private_dir_in` refuses one we do not own.
        _ => std::env::temp_dir(),
    };
    private_dir_in(&base, &format!("freally-{}-{tag}", current_uid()))
}

/// `base/name`, a directory only this account can enter, made if absent.
///
/// ⛔ Under a shared `/tmp` another account can make the name first, as a
/// directory or as a link to one (Gemini's review, S-12: `set_permissions`
/// and `metadata` both followed a link). The directory is made 0700 as it
/// is created, and one already there is taken only if it is a real
/// directory, never a link, that this account owns; it is closed to others
/// if it was left open.
#[cfg(unix)]
fn private_dir_in(base: &Path, name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};

    let dir = base.join(name);
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return None,
    }
    let md = std::fs::symlink_metadata(&dir).ok()?;
    if !md.file_type().is_dir() || md.uid() != current_uid() {
        return None;
    }
    // Ours and a real directory: no other account can swap it now.
    if md.mode() & 0o077 != 0 {
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).ok()?;
    }
    Some(dir)
}

#[cfg(all(not(unix), not(windows)))]
fn private_dir_in(base: &Path, name: &str) -> Option<PathBuf> {
    let dir = base.join(name);
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[cfg(all(unix, not(windows)))]
fn current_uid() -> u32 {
    // SAFETY: `getuid` is always safe — it takes no arguments, reads
    // process credentials, and cannot fail.
    unsafe { libc::getuid() }
}

#[cfg(all(not(unix), not(windows)))]
fn current_uid() -> u32 {
    0
}

/// Short, stable tag for a portable root.
///
/// FNV-1a rather than `DefaultHasher`: the CLI derives this
/// independently of the UI, and `DefaultHasher`'s output is explicitly
/// not guaranteed stable across Rust releases. FNV is eight lines and
/// stable forever.
fn tag_for(root: &Path) -> String {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = OFFSET;
    for b in root.to_string_lossy().as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(PRIME);
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_executable_uses_its_own_directory() {
        let base = base_for(Path::new("/opt/freally/freally-ui")).unwrap();
        assert_eq!(base, Path::new("/opt/freally"));
    }

    #[test]
    fn mac_bundle_writes_beside_the_bundle_not_inside_it() {
        let exe = Path::new("/Volumes/STICK/Freally.app/Contents/MacOS/freally-ui");
        let base = base_for(exe).unwrap();
        // Not `.../Freally.app/Contents/MacOS` — user data inside a
        // bundle breaks signing and fails on a read-only mount.
        assert_eq!(base, Path::new("/Volumes/STICK"));
    }

    #[test]
    fn a_directory_merely_named_macos_is_not_a_bundle() {
        let base = base_for(Path::new("/srv/MacOS/freally-ui")).unwrap();
        assert_eq!(base, Path::new("/srv/MacOS"));
    }

    /// S-12 (Gemini, 2026-12-01): under a shared `/tmp`, another account can
    /// make the runtime directory's name first, as a link; and a directory
    /// left open is closed again.
    #[cfg(unix)]
    #[test]
    fn a_runtime_dir_is_ours_and_never_a_link() {
        use std::os::unix::fs::PermissionsExt;

        let base = tempfile::tempdir().unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;

        let fresh = private_dir_in(base.path(), "fresh").expect("made");
        assert_eq!(mode(&fresh), 0o700);

        let elsewhere = base.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, base.path().join("trap")).unwrap();
        assert!(
            private_dir_in(base.path(), "trap").is_none(),
            "a link was taken"
        );

        std::fs::set_permissions(&elsewhere, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(private_dir_in(base.path(), "elsewhere").is_some());
        assert_eq!(mode(&elsewhere), 0o700);
    }

    #[test]
    fn tag_is_stable_and_root_specific() {
        let a = tag_for(Path::new("/Volumes/STICK/Data"));
        let b = tag_for(Path::new("/Volumes/OTHER/Data"));
        assert_eq!(a, tag_for(Path::new("/Volumes/STICK/Data")));
        assert_ne!(a, b);
        assert_eq!(a.len(), 16);
    }
}
