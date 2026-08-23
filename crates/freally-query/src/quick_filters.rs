//! Quick-filter aliases: `audio:` / `video:` / `image:` / `document:` /
//! `executable:` / `archive:`. Each expands to a predefined extension set;
//! Phase 12's settings UI lets users author custom filters that plug into
//! the same registry.
//!
//! # Parity with Everything, and where it ends
//!
//! Everything ships six extension filters — Audio, Compressed, Document,
//! Executable, Picture, Video — plus Folder (an attribute test, not an
//! extension set) and Everything itself (no filter at all). Its lists are
//! the **floor** here: every extension Everything's built-in filters carry
//! appears below, so a user switching from Everything sees at least the
//! files they saw before.
//!
//! On top of that floor these lists carry formats Everything's defaults
//! predate or omit — Opus, AVIF, JXL, HEIC, camera RAW, zstd, the
//! OpenDocument family, ebooks, and the Apple iWork formats among them.
//! A filter that silently omits a format the user has is worse than no
//! filter, because nothing about an empty result says "the list is
//! incomplete" rather than "you have none of those".
//!
//! Two deliberate divergences, both of which change what a user sees:
//!
//! * **Everything's `r00`…`r29` multi-part RAR volumes are kept.** They
//!   look like noise, but a split archive really does land on disk as
//!   thirty files with those extensions, and leaving them out means a
//!   Compressed filter that hides most of a split archive.
//! * **Source code stays out of Document.** Everything folds `c`, `cpp`,
//!   `h`, `java` and `lua` into it, which is a historical artifact from
//!   before code search existed. Freally indexes 32 languages through its
//!   own code extractor, and answering "show me documents" with a
//!   directory of `.rs` files is a worse answer than Everything's list
//!   suggests. Plain-text *data* formats — `ini`, `csv`, `xml`, `json`,
//!   `yaml`, `log` — do stay, because those are what people mean.
//!
//! Every list is lowercase, sorted, and free of duplicates; the tests at
//! the bottom of this file enforce all three. Sorted because these are
//! read and edited by humans far more often than by machines, and an
//! unsorted forty-entry list is where a duplicate hides.

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickFilter {
    Audio,
    Video,
    Image,
    Document,
    Executable,
    Archive,
}

/// Every filter, for callers that enumerate them (the palette, the
/// settings UI, and the tests below).
pub const ALL_QUICK_FILTERS: &[QuickFilter] = &[
    QuickFilter::Audio,
    QuickFilter::Video,
    QuickFilter::Image,
    QuickFilter::Document,
    QuickFilter::Executable,
    QuickFilter::Archive,
];

impl QuickFilter {
    /// The filter's name as the palette and `parse` spell it.
    pub fn key(self) -> &'static str {
        match self {
            QuickFilter::Audio => "audio",
            QuickFilter::Video => "video",
            QuickFilter::Image => "image",
            QuickFilter::Document => "document",
            QuickFilter::Executable => "executable",
            QuickFilter::Archive => "archive",
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            // Everything's Audio set, plus the lossless and modern lossy
            // formats it predates. Tracker modules (`it`, `mod`, `s3m`,
            // `xm`, `umx`) are Everything's too and are kept: they are
            // music files, and the people most likely to have thousands
            // of them are exactly the people who filter by Audio.
            //
            // Playlists are deliberately **not** here, though Everything
            // puts `m3u` in Audio. `freally-rpc` exports this same list as
            // an M3U playlist, and a playlist of playlists is not a thing
            // anyone wants. See `AUDIO_EXTENSIONS`, which must match.
            QuickFilter::Audio => &[
                "669", "aa", "aac", "aax", "ac3", "aif", "aifc", "aiff", "alac", "amr", "ape",
                "at3", "au", "caf", "cda", "dff", "dsf", "dts", "eac3", "fla", "flac", "gsm", "it",
                "kar", "la", "m1a", "m2a", "m4a", "m4b", "m4r", "mid", "midi", "mka", "mod", "mp1",
                "mp2", "mp3", "mpa", "mpc", "mtm", "ofr", "ofs", "oga", "ogg", "oma", "opus",
                "pcm", "ra", "rmi", "s3m", "shn", "snd", "spc", "spx", "stm", "tak", "tta", "umx",
                "voc", "vqf", "w64", "wav", "wma", "wv", "xm",
            ],
            // Everything's Video set in full, plus the containers and
            // camcorder formats it omits (webm and mxf are in Everything;
            // avchd, hevc, insv, mjpeg, wtv, yuv are not).
            QuickFilter::Video => &[
                "3g2", "3gp", "3gp2", "3gpp", "amv", "asf", "asx", "avchd", "avi", "bdmv", "bik",
                "d2v", "divx", "drc", "dsa", "dsm", "dss", "dsv", "dv", "evo", "f4v", "flc", "fli",
                "flic", "flv", "h264", "hdmov", "hevc", "ifo", "insv", "ivf", "m1v", "m2p", "m2t",
                "m2ts", "m2v", "m4p", "m4v", "mjpeg", "mkv", "mov", "mp2v", "mp4", "mp4v", "mpe",
                "mpeg", "mpg", "mpls", "mpv2", "mpv4", "mts", "mxf", "ogm", "ogv", "pss", "pva",
                "qt", "ram", "ratdvd", "rec", "rm", "rmm", "rmvb", "roq", "smil", "smk", "svi",
                "swf", "tod", "tp", "tpr", "trp", "ts", "vob", "vp6", "vro", "webm", "wm", "wmp",
                "wmv", "wtv", "yuv",
            ],
            // Everything calls this Picture and lists fourteen. This adds
            // the modern raster formats (avif, heic, jxl, qoi, webp), the
            // vector ones, and the camera RAW families — a photographer's
            // disk is mostly RAW, and Everything's Picture filter hides
            // all of it.
            QuickFilter::Image => &[
                "3fr", "ai", "ani", "apng", "arw", "avif", "bmp", "cdr", "cgm", "cr2", "cr3",
                "crw", "cur", "dcr", "dds", "dib", "dng", "emf", "eps", "erf", "exr", "fff", "gif",
                "hdr", "heic", "heif", "ico", "iiq", "j2k", "jp2", "jpe", "jpeg", "jpf", "jpg",
                "jpm", "jxl", "jxr", "k25", "kdc", "mef", "mos", "mrw", "nef", "nrw", "orf", "pbm",
                "pcx", "pef", "pgm", "pic", "pict", "png", "pnm", "ppm", "psb", "psd", "qoi",
                "raf", "ras", "raw", "rw2", "rwl", "sgi", "sr2", "srf", "srw", "svg", "svgz",
                "tga", "tif", "tiff", "wbmp", "webp", "wmf", "x3f", "xbm", "xpm",
            ],
            // Everything's Document set minus the source-code entries
            // (see the module header), plus the OpenDocument family,
            // ebooks, comic archives, mail, and the Apple iWork formats.
            QuickFilter::Document => &[
                "adoc",
                "asciidoc",
                "azw",
                "azw3",
                "bib",
                "cbr",
                "cbz",
                "cfg",
                "chm",
                "conf",
                "csv",
                "djvu",
                "doc",
                "docm",
                "docx",
                "dot",
                "dotm",
                "dotx",
                "eml",
                "epub",
                "fb2",
                "htm",
                "html",
                "ini",
                "json",
                "json5",
                "jsonc",
                "key",
                "lit",
                "log",
                "markdown",
                "md",
                "mht",
                "mhtml",
                "mobi",
                "msg",
                "nfo",
                "numbers",
                "odp",
                "ods",
                "odt",
                "oft",
                "one",
                "org",
                "otp",
                "ots",
                "ott",
                "oxps",
                "pages",
                "pdf",
                "plist",
                "pot",
                "potm",
                "potx",
                "ppam",
                "pps",
                "ppsm",
                "ppsx",
                "ppt",
                "pptm",
                "pptx",
                "properties",
                "ps",
                "rst",
                "rtf",
                "sldm",
                "sldx",
                "sql",
                "tex",
                "text",
                "thmx",
                "toml",
                "tsv",
                "txt",
                "vsd",
                "vsdx",
                "vst",
                "vstx",
                "wpd",
                "wps",
                "wri",
                "xhtml",
                "xlam",
                "xls",
                "xlsb",
                "xlsm",
                "xlsx",
                "xlt",
                "xltm",
                "xltx",
                "xml",
                "xps",
                "yaml",
                "yml",
            ],
            // Everything lists six, all Windows. This adds the macOS and
            // Linux ones, because Freally runs there and a filter that
            // finds nothing on the platform you are using is a bug.
            QuickFilter::Executable => &[
                "app", "appimage", "bat", "bin", "cmd", "com", "deb", "dmg", "elf", "exe",
                "flatpak", "jar", "msi", "msix", "msp", "out", "pkg", "ps1", "rpm", "run", "scr",
                "sh", "snap", "wasm",
            ],
            // Everything's Compressed set, `r00`…`r29` included, plus the
            // modern codecs and the disc images it omits.
            QuickFilter::Archive => &[
                "7z", "ace", "apk", "arj", "br", "bz2", "cab", "cpio", "deb", "dmg", "gz", "gzip",
                "img", "iso", "jar", "lha", "lz", "lz4", "lzh", "lzma", "lzo", "pkg", "r00", "r01",
                "r02", "r03", "r04", "r05", "r06", "r07", "r08", "r09", "r10", "r11", "r12", "r13",
                "r14", "r15", "r16", "r17", "r18", "r19", "r20", "r21", "r22", "r23", "r24", "r25",
                "r26", "r27", "r28", "r29", "rar", "rpm", "s7z", "sit", "sitx", "tar", "taz",
                "tbz", "tbz2", "tgz", "tlz", "txz", "war", "wim", "xar", "xz", "z", "zip", "zipx",
                "zst", "zstd",
            ],
        }
    }
}

impl FromStr for QuickFilter {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "audio" | "music" | "sound" => Ok(QuickFilter::Audio),
            "video" | "movie" | "movies" => Ok(QuickFilter::Video),
            "image" | "img" | "pic" | "pics" | "picture" | "pictures" | "photo" | "photos" => {
                Ok(QuickFilter::Image)
            }
            "document" | "doc" | "docs" => Ok(QuickFilter::Document),
            "executable" | "exec" | "exe" | "app" | "apps" | "program" => {
                Ok(QuickFilter::Executable)
            }
            "archive" | "archives" | "compressed" | "zip" => Ok(QuickFilter::Archive),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sorted, lowercase and deduplicated — all three checked, because a
    /// forty-entry hand-maintained list is exactly where a duplicate or a
    /// stray `JPG` hides. `ext:` folds case at match time, so an
    /// uppercase entry would not be *wrong*, only invisible to a reader
    /// scanning for it.
    #[test]
    fn every_list_is_sorted_lowercase_and_unique() {
        for &qf in ALL_QUICK_FILTERS {
            let exts = qf.extensions();
            let key = qf.key();
            for e in exts {
                assert!(
                    e.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
                    "{key}: {e:?} is not lowercase ascii"
                );
                assert!(!e.is_empty(), "{key}: empty extension");
                assert!(!e.starts_with('.'), "{key}: {e:?} carries a leading dot");
            }
            let mut sorted = exts.to_vec();
            sorted.sort_unstable();
            assert_eq!(sorted, exts, "{key}: list is not sorted");
            let mut deduped = sorted.clone();
            deduped.dedup();
            assert_eq!(deduped, sorted, "{key}: list has a duplicate");
        }
    }

    /// The floor the module header promises: every extension Everything's
    /// own built-in filters carry is present, so nobody switching from it
    /// loses a file they used to find.
    ///
    /// Spelled out rather than summarised. The point of a parity claim is
    /// that it can be checked, and a reader who doubts one of these can
    /// look it up in Everything's `Filters.ini`.
    #[test]
    fn everythings_own_filter_lists_are_covered() {
        let cases: &[(QuickFilter, &[&str])] = &[
            (
                QuickFilter::Audio,
                &[
                    "aac", "ac3", "aif", "aifc", "aiff", "au", "cda", "dts", "fla", "flac", "it",
                    "m1a", "m2a", "m4a", "mid", "midi", "mka", "mod", "mp2", "mp3", "mpa", "ogg",
                    "ra", "rmi", "snd", "spc", "umx", "voc", "wav", "wma", "xm",
                ],
            ),
            (
                QuickFilter::Archive,
                &[
                    "7z", "ace", "arj", "bz2", "cab", "gz", "gzip", "jar", "r00", "r29", "rar",
                    "tar", "tgz", "z", "zip",
                ],
            ),
            (
                QuickFilter::Executable,
                &["bat", "cmd", "exe", "msi", "msp", "scr"],
            ),
            (
                QuickFilter::Image,
                &[
                    "ani", "bmp", "gif", "ico", "jpe", "jpeg", "jpg", "pcx", "png", "psd", "tga",
                    "tif", "tiff", "wmf",
                ],
            ),
            (
                QuickFilter::Video,
                &[
                    "3g2", "3gp", "3gp2", "3gpp", "amv", "asf", "avi", "bdmv", "bik", "d2v",
                    "divx", "drc", "dsa", "dsm", "dss", "dsv", "evo", "f4v", "flc", "fli", "flic",
                    "flv", "hdmov", "ifo", "ivf", "m1v", "m2p", "m2t", "m2ts", "m2v", "m4p", "m4v",
                    "mkv", "mov", "mp2v", "mp4", "mp4v", "mpe", "mpeg", "mpg", "mpls", "mpv2",
                    "mpv4", "mts", "ogm", "ogv", "pss", "pva", "qt", "ram", "ratdvd", "rm", "rmm",
                    "rmvb", "roq", "smil", "smk", "swf", "tp", "tpr", "ts", "vob", "vp6", "webm",
                    "wm", "wmp", "wmv",
                ],
            ),
            (
                QuickFilter::Document,
                &[
                    "chm", "csv", "doc", "docm", "docx", "dot", "dotm", "dotx", "htm", "html",
                    "ini", "mht", "mhtml", "odt", "pdf", "potm", "potx", "ppam", "pps", "ppsm",
                    "ppsx", "ppt", "pptm", "pptx", "rtf", "sldm", "sldx", "thmx", "txt", "vsd",
                    "wpd", "wps", "wri", "xlam", "xls", "xlsb", "xlsm", "xlsx", "xltm", "xltx",
                    "xml",
                ],
            ),
        ];
        for (qf, required) in cases {
            let have = qf.extensions();
            for want in *required {
                assert!(
                    have.contains(want),
                    "{}: missing {want:?}, which Everything's own filter carries",
                    qf.key()
                );
            }
        }
    }

    /// `m4b` is an audiobook and `mod` is a tracker module; both are also
    /// plausible video extensions and Everything files them under Video.
    /// Whichever way they go, they must go *one* way — a file cannot be
    /// in two filters, because `ext:` matches on the single extension the
    /// row carries and the user would see it under one heading and not
    /// the other with no way to tell which.
    #[test]
    fn no_extension_appears_in_two_filters() {
        let mut seen: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
        // Executables and archives genuinely overlap: a `.jar` is both a
        // zip and a runnable, an `.apk`/`.deb`/`.rpm`/`.dmg`/`.pkg` is a
        // package you can both open and install. Listing them twice is
        // the honest answer, so they are exempt rather than arbitrated.
        const BOTH_RUNNABLE_AND_ARCHIVE: &[&str] =
            &["apk", "deb", "dmg", "img", "jar", "pkg", "rpm"];
        for &qf in ALL_QUICK_FILTERS {
            for e in qf.extensions() {
                if BOTH_RUNNABLE_AND_ARCHIVE.contains(e) {
                    continue;
                }
                if let Some(prev) = seen.insert(e, qf.key()) {
                    panic!("{e:?} is in both {prev} and {}", qf.key());
                }
            }
        }
    }

    #[test]
    fn the_aliases_a_user_would_guess_all_resolve() {
        for (s, want) in [
            ("music", QuickFilter::Audio),
            ("SOUND", QuickFilter::Audio),
            ("movies", QuickFilter::Video),
            ("photos", QuickFilter::Image),
            ("pics", QuickFilter::Image),
            ("docs", QuickFilter::Document),
            ("program", QuickFilter::Executable),
            ("compressed", QuickFilter::Archive),
            ("zip", QuickFilter::Archive),
        ] {
            assert_eq!(QuickFilter::from_str(s), Ok(want), "{s} did not resolve");
        }
        assert!(QuickFilter::from_str("nonsense").is_err());
    }
}
