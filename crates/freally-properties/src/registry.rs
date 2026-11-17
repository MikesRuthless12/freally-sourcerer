//! The property registry — one table, every property.
//!
//! SRC-N01's substrate. A property exists here or it does not exist:
//! the DSL's key set, the column picker's menu, the settings panel's
//! per-property toggles and the cache's group budgets are all reads of
//! this table, so adding SRC-N16's `artist:` later is one row plus an
//! extractor rather than a change in five places.
//!
//! [`PropertyId`] is an enum rather than a string key on purpose.
//! Eleven extractor modules write into one map; a typo'd `"widht"`
//! would be a silently-absent column and no test would fail. The serde
//! impl renders it as the DSL key, so the cache JSON and the RPC
//! payload both stay readable.

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use serde::de::{Deserialize, Deserializer, Error as DeError};
use serde::ser::{Serialize, Serializer};

/// Which extractor family owns a property. The unit of the settings
/// panel's on/off toggles and of the cache's per-format time budgets —
/// a user who never searches fonts turns off one group, not six rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PropertyGroup {
    Image,
    Exif,
    Video,
    Document,
    Binary,
    Package,
    Link,
    Archive,
    Font,
    Email,
    Sqlite,
    Music,
}

impl PropertyGroup {
    pub const ALL: &'static [PropertyGroup] = &[
        PropertyGroup::Image,
        PropertyGroup::Exif,
        PropertyGroup::Video,
        PropertyGroup::Document,
        PropertyGroup::Binary,
        PropertyGroup::Package,
        PropertyGroup::Link,
        PropertyGroup::Archive,
        PropertyGroup::Font,
        PropertyGroup::Email,
        PropertyGroup::Sqlite,
        PropertyGroup::Music,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PropertyGroup::Image => "image",
            PropertyGroup::Exif => "exif",
            PropertyGroup::Video => "video",
            PropertyGroup::Document => "document",
            PropertyGroup::Binary => "binary",
            PropertyGroup::Package => "package",
            PropertyGroup::Link => "link",
            PropertyGroup::Archive => "archive",
            PropertyGroup::Font => "font",
            PropertyGroup::Email => "email",
            PropertyGroup::Sqlite => "sqlite",
            PropertyGroup::Music => "music",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        PropertyGroup::ALL
            .iter()
            .copied()
            .find(|g| g.as_str().eq_ignore_ascii_case(s))
    }
}

/// How the DSL parses a value for this property, and how the executor
/// compares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    /// Whole numbers, compared with `< <= = >= >`.
    Int,
    /// Reals, compared the same way.
    Float,
    /// Case-insensitive substring, `;`-separated alternatives.
    Text,
    /// `yes` / `no` / `true` / `false` / `1` / `0`, and bare (`flash:`)
    /// meaning true.
    Bool,
    /// An ISO day or a relative word, compared against the stored
    /// seconds-since-epoch. Stored as `PropertyValue::Int`.
    Date,
}

/// One row of the registry.
#[derive(Debug, Clone, Copy)]
pub struct PropertySpec {
    pub id: PropertyId,
    /// The DSL key, without the `:`. Also the column id (`prop:width`)
    /// and the JSON key in the RPC payload.
    pub key: &'static str,
    pub kind: ValueKind,
    pub group: PropertyGroup,
    /// True when the key is *not* usable as a bare modifier because an
    /// older modifier already owns that spelling. Reachable as
    /// `property:<key>` and as a column either way.
    ///
    /// Exactly one property is shadowed today — `duration`, which the
    /// audio lens has owned since Phase 9.
    pub shadowed: bool,
}

macro_rules! properties {
    ($( $variant:ident => $key:literal, $kind:ident, $group:ident $(, $shadow:ident)? ; )*) => {
        /// Every property the lens can produce.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum PropertyId {
            $($variant,)*
        }

        pub const PROPERTIES: &[PropertySpec] = &[
            $(PropertySpec {
                id: PropertyId::$variant,
                key: $key,
                kind: ValueKind::$kind,
                group: PropertyGroup::$group,
                shadowed: properties!(@shadowed $($shadow)?),
            },)*
        ];

        impl PropertyId {
            /// The DSL key for this property.
            pub fn key(self) -> &'static str {
                match self {
                    $(PropertyId::$variant => $key,)*
                }
            }

            /// How the DSL parses and compares this property's values.
            pub fn kind(self) -> ValueKind {
                match self {
                    $(PropertyId::$variant => ValueKind::$kind,)*
                }
            }

            /// Which extractor family owns it — the unit of the
            /// settings panel's toggles.
            pub fn group(self) -> PropertyGroup {
                match self {
                    $(PropertyId::$variant => PropertyGroup::$group,)*
                }
            }
        }
    };
    (@shadowed) => { false };
    (@shadowed $shadow:ident) => { true };
}

properties! {
    // ---- SRC-N02 / N04: image containers -------------------------
    Width            => "width",             Int,   Image;
    Height           => "height",            Int,   Image;
    Dimensions       => "dimensions",        Text,  Image;
    AspectRatio      => "aspect-ratio",      Float, Image;
    Orientation      => "orientation",       Text,  Image;
    Megapixels       => "megapixels",        Float, Image;
    BitDepth         => "bit-depth",         Int,   Image;
    ColorSpace       => "color-space",       Text,  Image;
    HasAlpha         => "has-alpha",         Bool,  Image;
    Animated         => "animated",          Bool,  Image;
    FrameCount       => "frame-count",       Int,   Image;
    Progressive      => "progressive",       Bool,  Image;
    IccProfile       => "icc-profile",       Bool,  Image;

    // ---- SRC-N03: EXIF capture -----------------------------------
    DateTaken        => "date-taken",        Date,  Exif;
    CameraMake       => "camera-make",       Text,  Exif;
    CameraModel      => "camera-model",      Text,  Exif;
    Iso              => "iso",               Int,   Exif;
    Aperture         => "aperture",          Float, Exif;
    FocalLength      => "focal-length",      Float, Exif;
    Flash            => "flash",             Bool,  Exif;
    HasGps           => "has-gps",           Bool,  Exif;

    // ---- SRC-N05: video ------------------------------------------
    VideoCodec       => "video-codec",       Text,  Video;
    Container        => "container",         Text,  Video;
    // `duration:` is the voidtools alias of the audio lens's `length:`
    // and has been since Phase 9. Video duration lands here so the
    // column and `property:duration` work, and `length:` falls back to
    // it for files the audio decoder does not claim.
    Duration         => "duration",          Float, Video, shadowed;
    Resolution       => "resolution",        Text,  Video;
    Framerate        => "framerate",         Float, Video;
    VideoBitrate     => "video-bitrate",     Int,   Video;
    AudioTracks      => "audio-tracks",      Int,   Video;
    SubtitleTracks   => "subtitle-tracks",   Int,   Video;

    // ---- SRC-N08: documents --------------------------------------
    Author           => "author",            Text,  Document;
    Title            => "title",             Text,  Document;
    Subject          => "subject",           Text,  Document;
    Keywords         => "keywords",          Text,  Document;
    PageCount        => "page-count",        Int,   Document;
    WordCount        => "word-count",        Int,   Document;
    CreatedWith      => "created-with",      Text,  Document;

    // ---- SRC-N09: binaries ---------------------------------------
    BinaryType       => "binary-type",       Text,  Binary;
    ProductName      => "product-name",      Text,  Binary;
    Company          => "company",           Text,  Binary;
    FileVersion      => "file-version",      Text,  Binary;
    ProductVersion   => "product-version",   Text,  Binary;
    Signature        => "signature",         Text,  Binary;
    Publisher        => "publisher",         Text,  Binary;

    // ---- SRC-N10: installers -------------------------------------
    PackageName      => "package-name",      Text,  Package;
    PackageVersion   => "package-version",   Text,  Package;
    PackageArch      => "package-arch",      Text,  Package;
    PackageVendor    => "package-vendor",    Text,  Package;
    PackageFormat    => "package-format",    Text,  Package;
    BundleId         => "bundle-id",         Text,  Package;

    // ---- SRC-N11: shortcuts & links ------------------------------
    LinkTarget       => "link-target",       Text,  Link;
    LinkArgs         => "link-args",         Text,  Link;
    LinkType         => "link-type",         Text,  Link;
    BrokenLink       => "broken-link",       Bool,  Link;

    // ---- SRC-N12: archives ---------------------------------------
    EntryCount       => "entry-count",       Int,   Archive;
    CompressionRatio => "compression-ratio", Float, Archive;
    EncryptedArchive => "encrypted-archive", Bool,  Archive;
    MultiVolume      => "multi-volume",      Bool,  Archive;
    UncompressedSize => "uncompressed-size", Int,   Archive;

    // ---- SRC-N13: fonts ------------------------------------------
    FontFamily       => "font-family",       Text,  Font;
    FontStyle        => "font-style",        Text,  Font;
    FontWeight       => "font-weight",       Int,   Font;
    GlyphCount       => "glyph-count",       Int,   Font;
    FontScripts      => "font-scripts",      Text,  Font;
    FontEmbedding    => "font-embedding",    Text,  Font;

    // ---- SRC-N14: email ------------------------------------------
    From             => "from",              Text,  Email;
    MailTo           => "mail-to",           Text,  Email;
    MailDate         => "mail-date",         Date,  Email;
    AttachmentCount  => "attachment-count",  Int,   Email;
    MessageCount     => "message-count",     Int,   Email;

    // ---- SRC-N15: SQLite -----------------------------------------
    TableCount       => "table-count",       Int,   Sqlite;
    TableNames       => "table-names",       Text,  Sqlite;
    ColumnNames      => "column-names",      Text,  Sqlite;
    RowCount         => "row-count",         Int,   Sqlite;

    // ---- SRC-N16: music tags (Build 6, TASK-034) -----------------
    // A song's title is `title`, the key documents use: one Title
    // column for both. It stays in the Document group, so switching
    // Documents off hides song titles too.
    Artist           => "artist",            Text,  Music;
    AlbumArtist      => "album-artist",      Text,  Music;
    Album            => "album",             Text,  Music;
    Genre            => "genre",             Text,  Music;
    Year             => "year",              Int,   Music;
    Track            => "track",             Int,   Music;
    Composer         => "composer",          Text,  Music;

    // ---- SRC-N16B: sample-pack chunks (Build 6, TASK-036B) ----
    // A WAV's `smpl` and `acid` chunks, read from the header.
    Loop             => "loop",              Bool,  Music;
    RootNote         => "root-note",         Text,  Music;
    Tempo            => "tempo",             Float, Music;
    Beats            => "beats",             Int,   Music;
}

impl PropertyId {
    /// The whole registry row.
    ///
    /// A linear scan, and deliberately the *only* one: [`key`], [`kind`]
    /// and [`group`] are generated as direct `match`es by the same macro
    /// that generates the enum, because those three are called per value
    /// and per row on the query path. This one is called by tooling.
    ///
    /// [`key`]: PropertyId::key
    /// [`kind`]: PropertyId::kind
    /// [`group`]: PropertyId::group
    pub fn spec(self) -> &'static PropertySpec {
        // The table is generated from the same macro as the enum, so
        // the lookup cannot miss. `expect` documents that rather than
        // hiding it behind an `Option` every caller would unwrap.
        PROPERTIES
            .iter()
            .find(|s| s.id == self)
            .expect("every PropertyId has a registry row")
    }
}

impl fmt::Display for PropertyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// Look a property up by its DSL key. Case-insensitive, because the
/// search bar does not care and neither should this.
///
/// Backed by a map rather than a scan: this is what
/// `Deserialize for PropertyId` calls, so a daemon opening a cache of
/// half a million entries runs it a few million times before it serves
/// its first query.
pub fn by_key(key: &str) -> Option<&'static PropertySpec> {
    static BY_KEY: OnceLock<HashMap<&'static str, &'static PropertySpec>> = OnceLock::new();
    let map = BY_KEY.get_or_init(|| PROPERTIES.iter().map(|s| (s.key, s)).collect());
    // Keys are lower-case by construction (`keys_are_dsl_safe` pins it),
    // so the common path — a key that is already lower-case — is one
    // hash with no allocation.
    map.get(key)
        .copied()
        .or_else(|| map.get(key.to_ascii_lowercase().as_str()).copied())
}

/// Look a property up by a key that may be typed bare as a modifier.
/// Refuses [`PropertySpec::shadowed`] keys — `duration:` belongs to the
/// audio lens, and answering it here would change what an existing
/// query means.
pub fn by_modifier_key(key: &str) -> Option<&'static PropertySpec> {
    by_key(key).filter(|s| !s.shadowed)
}

impl Serialize for PropertyId {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for PropertyId {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let key = String::deserialize(de)?;
        by_key(&key)
            .map(|s| s.id)
            .ok_or_else(|| D::Error::custom(format!("unknown property key `{key}`")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn keys_are_unique() {
        let mut seen = BTreeSet::new();
        for spec in PROPERTIES {
            assert!(
                seen.insert(spec.key),
                "duplicate property key `{}`",
                spec.key
            );
        }
    }

    #[test]
    fn keys_are_dsl_safe() {
        // The parser's key charset is letters plus the specific
        // hyphenated opt-ins. A key with an underscore or a digit would
        // parse as a literal term instead of as a modifier, silently.
        for spec in PROPERTIES {
            assert!(
                spec.key.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "`{}` is not spellable as a DSL modifier",
                spec.key
            );
            assert!(!spec.key.starts_with('-') && !spec.key.ends_with('-'));
        }
    }

    #[test]
    fn every_id_round_trips_through_its_key() {
        for spec in PROPERTIES {
            assert_eq!(by_key(spec.key).map(|s| s.id), Some(spec.id));
            assert_eq!(spec.id.key(), spec.key);
            let j = serde_json::to_string(&spec.id).unwrap();
            let back: PropertyId = serde_json::from_str(&j).unwrap();
            assert_eq!(back, spec.id);
        }
    }

    #[test]
    fn shadowed_keys_are_not_offered_as_modifiers() {
        assert!(by_key("duration").is_some());
        assert!(by_modifier_key("duration").is_none());
        assert!(by_modifier_key("width").is_some());
    }

    #[test]
    fn unknown_key_deserializes_to_an_error() {
        let res: Result<PropertyId, _> = serde_json::from_str("\"widht\"");
        assert!(res.is_err());
    }

    #[test]
    fn groups_round_trip() {
        for g in PropertyGroup::ALL {
            assert_eq!(PropertyGroup::parse(g.as_str()), Some(*g));
        }
        assert_eq!(PropertyGroup::parse("IMAGE"), Some(PropertyGroup::Image));
        assert_eq!(PropertyGroup::parse("nope"), None);
    }

    #[test]
    fn every_group_owns_at_least_one_property() {
        for g in PropertyGroup::ALL {
            assert!(
                PROPERTIES.iter().any(|s| s.group == *g),
                "group `{}` has no properties",
                g.as_str()
            );
        }
    }
}
