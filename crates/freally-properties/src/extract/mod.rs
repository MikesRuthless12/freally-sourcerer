//! Format routing — which parser gets to look at this file.
//!
//! Routing is by extension, with two deliberate exceptions:
//!
//! - **Symlinks are probed first**, whatever their extension, because
//!   SRC-N11 wants `link-target:` on `photo.jpg -> ../originals/DSC.jpg`
//!   as much as on a bare `latest ->` link. The image properties are
//!   read through the link as well; both answers are true at once.
//! - **Extensionless files get a magic probe.** ELF and Mach-O binaries
//!   have no extension on the platforms that use them, and SRC-N09's
//!   Linux case is precisely those files. The probe is 16 bytes and only
//!   runs when there is no extension to route on.
//!
//! Everything here is a *header* read. Nothing decodes an image, plays
//! a video, or renders a page — that is the line between this lens and
//! the deferred content lenses, and it is what keeps a property query
//! answerable at typing speed.

pub(crate) mod archive;
pub(crate) mod binary;
pub(crate) mod document;
pub mod email;
pub(crate) mod exif;
pub(crate) mod font;
pub(crate) mod image;
pub(crate) mod link;
pub(crate) mod music;
pub(crate) mod package;
pub(crate) mod signature;
pub mod sqlite;
pub(crate) mod util;
pub(crate) mod video;

use std::path::Path;
use std::time::Instant;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyGroup;

/// Knobs the cache hands down to the parsers.
///
/// One knob. SRC-N15's row peek is deliberately *not* here: nothing in
/// this crate ever reads a row, so a flag saying it might would be a
/// flag that lies. The peek is the content-lens extractor's, and lives
/// on it.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExtractOpts {
    /// Wall-clock point after which a parser stops looking. Checked at
    /// every boundary that could repeat — archive entries, EBML
    /// elements, SQLite tables — never in the middle of one header.
    pub deadline: Option<Instant>,
}

impl ExtractOpts {
    pub fn expired(&self) -> bool {
        self.deadline.is_some_and(|d| Instant::now() >= d)
    }
}

/// The parser family a path routes to.
///
/// Public so the two content-lens extractors in `freally-extractors`
/// can ask this table which files they claim, instead of restating the
/// extension lists — which had already drifted by one (`.mht`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
    Webp,
    Bmp,
    Tiff,
    /// AVIF / HEIC — ISOBMFF with an image handler.
    Heif,
    /// MP4 / MOV / M4V — ISOBMFF with a video handler.
    Mp4,
    /// MKV / WebM.
    Matroska,
    Avi,
    Pdf,
    Ooxml,
    Pe,
    Elf,
    MachO,
    Msi,
    Deb,
    Rpm,
    Pkg,
    Lnk,
    Desktop,
    Zip,
    SevenZ,
    Tar,
    Font,
    Eml,
    Mbox,
    Sqlite,
    /// MP3, FLAC, Ogg, Opus, M4A, WAV, AIFF: the tags (SRC-N16).
    Audio,
}

impl Format {
    /// The group whose extraction budget applies to this format. A file
    /// yields properties from several groups (a JPEG produces `Image`
    /// and `Exif` from one read); the budget follows the *parser*, and
    /// this names it.
    pub fn budget_group(self) -> PropertyGroup {
        match self {
            Format::Png
            | Format::Jpeg
            | Format::Gif
            | Format::Webp
            | Format::Bmp
            | Format::Tiff
            | Format::Heif => PropertyGroup::Image,
            Format::Mp4 | Format::Matroska | Format::Avi => PropertyGroup::Video,
            Format::Pdf | Format::Ooxml => PropertyGroup::Document,
            Format::Pe | Format::Elf | Format::MachO => PropertyGroup::Binary,
            Format::Msi | Format::Deb | Format::Rpm | Format::Pkg => PropertyGroup::Package,
            Format::Lnk | Format::Desktop => PropertyGroup::Link,
            Format::Zip | Format::SevenZ | Format::Tar => PropertyGroup::Archive,
            Format::Font => PropertyGroup::Font,
            Format::Eml | Format::Mbox => PropertyGroup::Email,
            Format::Sqlite => PropertyGroup::Sqlite,
            Format::Audio => PropertyGroup::Music,
        }
    }
}

/// Extension → format. Lower-cases the caller's extension itself.
pub fn format_for_ext(ext: &str) -> Option<Format> {
    let e = ext.to_ascii_lowercase();
    Some(match e.as_str() {
        "png" | "apng" => Format::Png,
        "jpg" | "jpeg" | "jpe" | "jfif" => Format::Jpeg,
        "gif" => Format::Gif,
        "webp" => Format::Webp,
        "bmp" | "dib" => Format::Bmp,
        "tif" | "tiff" => Format::Tiff,
        "avif" | "avifs" | "heic" | "heif" => Format::Heif,
        "mp4" | "m4v" | "mov" | "qt" => Format::Mp4,
        "mkv" | "webm" | "mka" | "mks" => Format::Matroska,
        "avi" => Format::Avi,
        "pdf" => Format::Pdf,
        "docx" | "docm" | "xlsx" | "xlsm" | "pptx" | "pptm" => Format::Ooxml,
        "exe" | "dll" | "sys" | "ocx" | "scr" | "cpl" | "drv" | "efi" | "mun" => Format::Pe,
        "so" | "ko" | "elf" => Format::Elf,
        "dylib" | "bundle" => Format::MachO,
        "msi" | "msp" | "msm" => Format::Msi,
        "deb" | "udeb" => Format::Deb,
        "rpm" => Format::Rpm,
        "pkg" | "mpkg" => Format::Pkg,
        "lnk" => Format::Lnk,
        "desktop" => Format::Desktop,
        "zip" | "jar" | "cbz" | "epub" | "whl" | "xpi" | "apk" => Format::Zip,
        "7z" => Format::SevenZ,
        "tar" => Format::Tar,
        "ttf" | "otf" | "ttc" | "otc" | "woff" | "woff2" => Format::Font,
        "eml" | "emlx" | "mht" => Format::Eml,
        "mbox" | "mbx" => Format::Mbox,
        "db" | "sqlite" | "sqlite3" | "db3" => Format::Sqlite,
        "mp3" | "flac" | "ogg" | "oga" | "opus" | "m4a" | "m4b" | "wav" | "wave" | "aif"
        | "aiff" | "aifc" => Format::Audio,
        _ => return None,
    })
}

/// Magic-byte probe, for files with no extension to route on.
fn format_for_magic(head: &[u8]) -> Option<Format> {
    if head.starts_with(&[0x7F, b'E', b'L', b'F']) {
        return Some(Format::Elf);
    }
    // Mach-O, all four spellings, plus the fat/universal wrappers.
    const MACHO: [[u8; 4]; 6] = [
        [0xFE, 0xED, 0xFA, 0xCE],
        [0xFE, 0xED, 0xFA, 0xCF],
        [0xCE, 0xFA, 0xED, 0xFE],
        [0xCF, 0xFA, 0xED, 0xFE],
        [0xCA, 0xFE, 0xBA, 0xBE],
        [0xBE, 0xBA, 0xFE, 0xCA],
    ];
    if head.len() >= 4 && MACHO.iter().any(|m| head.starts_with(m)) {
        return Some(Format::MachO);
    }
    if head.starts_with(b"MZ") {
        return Some(Format::Pe);
    }
    if head.starts_with(b"SQLite format 3\0") {
        return Some(Format::Sqlite);
    }
    None
}

/// Route `path` to a format. Returns `None` when nothing claims it.
///
/// The magic probe is the fallback, not the rule, and it is reached in
/// exactly two cases: a file with no extension at all, and one whose
/// extension is only digits. The second is what `libc.so.6`,
/// `libssl.so.3` and `libfoo.dylib.1` look like to `Path::extension` —
/// which is to say, most of `/usr/lib`, and precisely the files SRC-N09
/// names as the Linux case.
///
/// It is *not* reached for an extension that simply is not in the
/// table. Probing `.txt` would cost an `open` and a read per row on a
/// query that can never match one.
pub(crate) fn format_for(path: &Path) -> Option<Format> {
    match path.extension().and_then(|s| s.to_str()) {
        Some(ext) if !is_version_suffix(ext) => format_for_ext(ext),
        _ => {
            // 16 bytes is the longest magic we test.
            let head = util::read_head(path, 16).ok()?;
            format_for_magic(&head)
        }
    }
}

/// `so.6`, `dylib.1` — an "extension" that is a version number, which
/// means the real one is buried and only the magic bytes can say.
fn is_version_suffix(ext: &str) -> bool {
    !ext.is_empty() && ext.bytes().all(|b| b.is_ascii_digit())
}

/// Everything one file has to say.
///
/// Never fails on a malformed file: a header that contradicts itself
/// yields fewer properties, not an error. The `Err` arm is reserved for
/// the file being unreadable at all, which is the caller's problem
/// rather than the format's.
pub fn extract_with_opts(path: &Path, opts: &ExtractOpts) -> Result<PropertyMap, PropertyError> {
    extract_routed(path, format_for(path), opts)
}

/// [`extract_with_opts`] with the route already decided.
///
/// The cache resolves the format first anyway, to pick that format's
/// time budget. Passing the answer down means an extensionless
/// file — every ELF and Mach-O binary, which is SRC-N09's whole Linux
/// and macOS case — is magic-probed once per extraction instead of
/// twice.
pub(crate) fn extract_routed(
    path: &Path,
    format: Option<Format>,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let mut props = PropertyMap::new();

    // SRC-N11. Before routing, because a symlink is a link whatever it
    // points at, and because `broken-link:` has to answer for a link
    // whose target no longer exists — a case where every other parser
    // below would fail to open the file at all.
    //
    // It costs one `symlink_metadata` per file on the cold path,
    // including files nothing else here claims. That is the price of
    // `broken-link:` answering about `notes.txt -> gone.txt`, and it is
    // paid once: the result, empty or not, is cached against the file's
    // mtime.
    if let Some(link) = link::symlink_properties(path) {
        props.extend_from(link);
    }
    // A link whose target is gone has nothing else to read: the format's
    // reader failed with NotFound and took the link's own properties with
    // it, so `broken-link:` missed every dangling `photo.jpg` (Gemini's
    // review, B-30).
    if props.get(crate::PropertyId::BrokenLink) == Some(&crate::value::PropertyValue::Bool(true)) {
        return Ok(props);
    }

    let Some(format) = format else {
        return Ok(props);
    };

    let found = match format {
        Format::Png
        | Format::Jpeg
        | Format::Gif
        | Format::Webp
        | Format::Bmp
        | Format::Tiff
        | Format::Heif => image::extract(path, format, opts),
        Format::Mp4 | Format::Matroska | Format::Avi => video::extract(path, format, opts),
        Format::Pdf | Format::Ooxml => document::extract(path, format, opts),
        Format::Pe | Format::Elf | Format::MachO => binary::extract(path, format, opts),
        Format::Msi | Format::Deb | Format::Rpm | Format::Pkg => {
            package::extract(path, format, opts)
        }
        Format::Lnk | Format::Desktop => link::extract(path, format, opts),
        Format::Zip | Format::SevenZ | Format::Tar => archive::extract(path, format, opts),
        Format::Font => font::extract(path, opts),
        Format::Eml | Format::Mbox => email::extract(path, format, opts),
        Format::Sqlite => sqlite::extract(path, opts),
        Format::Audio => music::extract(path, opts),
    };

    match found {
        Ok(found) => props.extend_from(found),
        // A file that lies about its format is not an error the user can
        // do anything about, and half a header is still worth keeping.
        Err(PropertyError::Malformed { format, reason, .. }) => {
            tracing::debug!(%format, %reason, path = %path.display(), "property extraction gave up");
        }
        Err(e) => return Err(e),
    }
    Ok(props)
}

/// [`extract_with_opts`] with the default budget-free options.
pub fn extract(path: &Path) -> Result<PropertyMap, PropertyError> {
    extract_with_opts(path, &ExtractOpts::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-30 (Gemini, 2026-12-01): a dangling link named like a photo was
    /// handed to the JPEG reader, whose NotFound threw away the
    /// `BrokenLink` already found, so `broken-link:yes` missed it.
    #[test]
    fn a_broken_link_named_like_a_photo_says_it_is_broken() {
        let dir = tempfile::TempDir::new().unwrap();
        let link = dir.path().join("photo.jpg");
        let gone = dir.path().join("gone.jpg");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&gone, &link).unwrap();
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(&gone, &link).is_err() {
            eprintln!("skipped: this Windows account may not create symlinks");
            return;
        }
        let props = extract(&link).expect("a broken link is described, not an error");
        assert_eq!(
            props.get(crate::PropertyId::BrokenLink),
            Some(&crate::value::PropertyValue::Bool(true))
        );
    }

    #[test]
    fn extensions_route_to_the_expected_parser() {
        assert_eq!(format_for_ext("PNG"), Some(Format::Png));
        assert_eq!(format_for_ext("jpeg"), Some(Format::Jpeg));
        assert_eq!(format_for_ext("mkv"), Some(Format::Matroska));
        assert_eq!(format_for_ext("docx"), Some(Format::Ooxml));
        assert_eq!(format_for_ext("txt"), None);
        // SRC-N16: the tagged audio formats.
        for ext in ["mp3", "FLAC", "m4a", "opus", "wav", "aiff"] {
            assert_eq!(format_for_ext(ext), Some(Format::Audio), "{ext}");
        }
    }

    #[test]
    fn every_format_has_a_budget_group() {
        // A format added without a group would take the `_` arm of some
        // match somewhere and silently get the image budget.
        for f in [
            Format::Png,
            Format::Mp4,
            Format::Pdf,
            Format::Pe,
            Format::Msi,
            Format::Lnk,
            Format::Zip,
            Format::Font,
            Format::Eml,
            Format::Sqlite,
            Format::Audio,
        ] {
            let _ = f.budget_group();
        }
        assert_eq!(Format::Heif.budget_group(), PropertyGroup::Image);
        assert_eq!(Format::Sqlite.budget_group(), PropertyGroup::Sqlite);
        assert_eq!(Format::Audio.budget_group(), PropertyGroup::Music);
    }

    #[test]
    fn magic_probe_recognises_the_extensionless_binaries() {
        assert_eq!(
            format_for_magic(&[0x7F, b'E', b'L', b'F', 2]),
            Some(Format::Elf)
        );
        assert_eq!(
            format_for_magic(&[0xCF, 0xFA, 0xED, 0xFE, 0, 0]),
            Some(Format::MachO)
        );
        assert_eq!(format_for_magic(b"MZ\x90\x00"), Some(Format::Pe));
        assert_eq!(format_for_magic(b"hello world"), None);
        // Short reads must not panic.
        assert_eq!(format_for_magic(&[0x7F]), None);
    }

    #[test]
    fn an_unclaimed_file_yields_an_empty_map_rather_than_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("notes.txt");
        std::fs::write(&p, b"hello").unwrap();
        assert!(extract(&p).unwrap().is_empty());
    }

    #[test]
    fn a_truncated_header_yields_an_empty_map_rather_than_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("broken.png");
        std::fs::write(&p, b"\x89PNG\r\n\x1a\n").unwrap();
        assert!(extract(&p).unwrap().is_empty());
    }

    #[test]
    fn an_expired_deadline_reports_itself() {
        let opts = ExtractOpts {
            deadline: Some(Instant::now() - std::time::Duration::from_millis(1)),
        };
        assert!(opts.expired());
        assert!(!ExtractOpts::default().expired());
    }
}
