//! Query AST.
//!
//! The grammar is voidtools-Everything-shaped:
//!
//! ```text
//! query      := or
//! or         := and ("OR" and)*
//! and        := unary (("AND" | <whitespace>) unary)*
//! unary      := ("NOT" | "!") unary | atom
//! atom       := group | modifier | term
//! group      := "(" or ")"
//! modifier   := IDENT ":" value
//! value      := word | "\"" raw "\""
//! term       := word                    -- literal substring
//!             | "regex:" word            -- raw regex
//!             | wildcard                 -- contains * or ?
//! ```
//!
//! Reuse note: every later phase's parser additions (Phase 6's
//! `similar:`, Phase 7-9's content / audio modifiers, Phase 10's
//! cross-lens compositional sugar) extends this same AST rather than
//! forking.

use std::sync::Arc;

use regex::Regex;

use crate::quick_filters::QuickFilter;

/// Parsed top-level query. Holds the original input plus a (root)
/// AST. Holding the source string is convenient for diagnostics and
/// for the plan cache's hash key.
#[derive(Clone)]
pub struct Query {
    pub(crate) source: String,
    pub(crate) root: Arc<QueryNode>,
}

impl Query {
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn root(&self) -> &QueryNode {
        &self.root
    }
    pub(crate) fn new(source: String, root: QueryNode) -> Self {
        Self {
            source,
            root: Arc::new(root),
        }
    }

    /// SRC-M11: the one literal term this query searches for, if it has
    /// exactly one.
    ///
    /// A "did you mean" is only honest when there is a single thing to
    /// correct. With two literals there is no way to know which one was
    /// mistyped, and a query built from wildcards, regex, or modifiers
    /// alone has no misspelling to fix — its emptiness is a real
    /// answer. `None` in all those cases, and the caller offers nothing.
    ///
    /// Negated terms are deliberately not collected: correcting the
    /// spelling of something the user asked to *exclude* would not add
    /// results.
    pub fn sole_literal_term(&self) -> Option<&str> {
        let mut found: Option<&str> = None;
        if collect_sole_literal(&self.root, &mut found, false) {
            found
        } else {
            None
        }
    }
}

/// Walks the AST for literal terms. Returns false as soon as a second
/// one turns up, so a compound query bails early.
fn collect_sole_literal<'a>(
    node: &'a QueryNode,
    found: &mut Option<&'a str>,
    negated: bool,
) -> bool {
    match node {
        QueryNode::Text(TextPattern::Literal(s)) => {
            if negated {
                return true;
            }
            if found.is_some() {
                return false;
            }
            *found = Some(s.as_str());
            true
        }
        // Wildcards and regex are patterns the user wrote on purpose;
        // there is nothing to spell-correct.
        QueryNode::Text(_)
        | QueryNode::Modifier(_)
        | QueryNode::QuickFilter(_)
        | QueryNode::True => true,
        QueryNode::And(children) | QueryNode::Or(children) => children
            .iter()
            .all(|c| collect_sole_literal(c, found, negated)),
        QueryNode::Not(inner) => collect_sole_literal(inner, found, !negated),
        QueryNode::Lens { inner, .. } => collect_sole_literal(inner, found, negated),
    }
}

impl std::fmt::Debug for Query {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Query")
            .field("source", &self.source)
            .field("root", &self.root)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub enum QueryNode {
    /// A name-side text predicate.
    Text(TextPattern),
    /// A modifier predicate (`size:` / `date:` / `ext:` / `attrib:` /
    /// `path:` / `parent:` / `child:`, plus the future-lens reservations).
    Modifier(ModifierPredicate),
    /// Quick filter alias, expanded to an extension set at execute time.
    QuickFilter(QuickFilter),
    /// Logical conjunction.
    And(Vec<QueryNode>),
    /// Logical disjunction.
    Or(Vec<QueryNode>),
    /// Logical negation.
    Not(Box<QueryNode>),
    /// Always-true atom — only produced by an empty group `()`.
    True,
    /// Phase 10 lens-prefix scope. Parsed from `name:(...)` /
    /// `audio:(...)` / `content:(...)` / `similar:(...)` syntax. The
    /// inner sub-query dispatches normally; Phase-10's executor treats
    /// `Name` / `Audio` / `Similar` lens kinds as transparent wrappers
    /// (the modifiers inside still drive routing) and surfaces
    /// `QueryError::UnsupportedModifier("content")` for `Content`
    /// because no executor wires the content lens yet (Phase 11+).
    /// Phase 11's UI uses [`LensKind`] for grouped result sections.
    Lens {
        kind: LensKind,
        inner: Box<QueryNode>,
    },
}

/// Lens-prefix kind. Maps to Phase 11's grouped result list; today
/// the executor uses it to gate the unimplemented content lens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LensKind {
    /// `name:(...)` — filename lens. Transparent wrapper today.
    Name,
    /// `audio:(...)` — audio lens. Transparent wrapper today; the
    /// inner audio modifiers still drive `execute_with_audio`.
    Audio,
    /// `content:(...)` — content lens. Surfaces
    /// `QueryError::UnsupportedModifier("content")` until Phase 11
    /// wires the Phase-8 content extractors into the executor.
    Content,
    /// `similar:(...)` — similarity lens. Transparent wrapper today.
    Similar,
    /// `property:(...)` — SRC-N01's property lens. Transparent wrapper,
    /// exactly like `audio:(...)`: the property modifiers inside are
    /// what route the query, and the prefix is there so a person can
    /// say which lens they meant.
    Property,
}

impl LensKind {
    /// The lens key as it appears in source (`"name"`, `"audio"`, …).
    pub fn as_str(self) -> &'static str {
        match self {
            LensKind::Name => "name",
            LensKind::Audio => "audio",
            LensKind::Content => "content",
            LensKind::Similar => "similar",
            LensKind::Property => "property",
        }
    }
}

#[derive(Debug, Clone)]
pub enum TextPattern {
    /// Literal substring (case folding handled at match-time per
    /// `MatchMode::match_case`).
    Literal(String),
    /// Wildcard — `*` matches any run of chars (incl. `/`),
    /// `?` matches a single char. Compiled to a regex at parse time
    /// for fast iteration.
    Wildcard { raw: String, compiled: Arc<Regex> },
    /// Raw regex — case-insensitivity is layered in at match-time.
    Regex { raw: String, compiled: Arc<Regex> },
}

#[derive(Debug, Clone)]
pub struct ModifierPredicate {
    pub kind: ModifierKind,
}

#[derive(Debug, Clone)]
pub enum ModifierKind {
    /// `size:>100mb`, `size:<1gb`, `size:=42`, `size:42` (bare = `==`).
    Size { op: SizeOp, bytes: u64 },
    /// `date:` predicate. Either an absolute / relative point with an
    /// implicit comparator (today / yesterday → equality on the day),
    /// or a bound (`>2024-01-01`).
    Date(DateBound),
    /// `ext:txt` or `ext:txt;rs;py` — semicolon-separated, lowercased.
    Ext(Vec<String>),
    /// `attrib:H`, `attrib:HRA` etc. — Everything's single-letter set.
    Attrib(Vec<AttribFlag>),
    /// `path:Documents` — substring on the canonicalised full path.
    Path(String),
    /// `parent:Projects` — substring on the immediate parent dir name.
    Parent(String),
    /// `child:src` — substring on the filename.
    Child(String),
    /// SRC-M23 `name^:report` — the filename *starts with* the needle.
    NamePrefix(String),
    /// SRC-M23 `name$:final` — the filename *ends with* the needle.
    ///
    /// Note this anchors on the whole name, extension included, so
    /// `name$:report` does not match `report.txt`. That is the literal
    /// reading of "ends with", and `name$:report.txt` or `ext:` express
    /// the other intent.
    NameSuffix(String),
    /// `similar:report-final` — Phase-6 LSH-backed near-duplicate
    /// search. The needle is the comparison name; the executor routes
    /// it to the `SimilarityIndex` candidate set.
    Similar(String),
    /// Phase-9 audio-lens predicate (`lufs:`, `codec:`, `length:`,
    /// `rate:`, `silence:`, `dr:`). The executor routes audio-bearing
    /// queries through an [`AudioAttributesProvider`](freally_audio::AudioAttributesProvider)
    /// and filters rows by the comparator.
    Audio(AudioPredicate),
    /// SRC-N01 property-lens predicate (`width:`, `author:`,
    /// `binary-type:` … — every key in
    /// [`freally_properties::PROPERTIES`]). Routed through a
    /// [`PropertyProvider`](freally_properties::PropertyProvider) the
    /// same way audio predicates are routed through the audio cache.
    Property(PropertyPredicate),
    /// SRC-M08 `empty:` — emptiness scoped to files, folders, or the
    /// roots of empty subtrees. Resolved against
    /// [`DirStats`](freally_index::DirStats), never the filesystem.
    Empty(EmptyKind),
    /// SRC-M08 `child-count:>0` — direct children of a directory.
    ChildCount { op: SizeOp, count: u64 },
    /// SRC-M08 `descendant-count:<10` — descendants at any depth.
    DescendantCount { op: SizeOp, count: u64 },
    /// SRC-M14 `volume:orange` — the device a row was indexed from,
    /// matched against a catalog's display name or its volume id. The
    /// executor resolves the needle to volume ids through the daemon's
    /// catalog registry before filtering, because the row carries the
    /// id and the user types the name.
    Volume(String),
    /// SRC-M07 `dupe:` / `name-dupe:` / `size-dupe:`. Set-shaped: a row
    /// only matches because *other* rows share its key, so the executor
    /// resolves it as a post-pass over the hydrated result set rather
    /// than per-row.
    Dupe(DupeKey),
    /// Build 8 `tag:work`: the file carries that tag, compared without
    /// regard to case. Answered from what the person gave their files
    /// (`Index::annotations`), never from the disk.
    Tag(String),
    /// Build 8 `note:lake`: the file's note holds the word.
    Note(String),
    /// Build 8 `collection:"Taxes 2026"`: the file is in that collection.
    Collection(String),
    /// Build 9 (TASK-051) `snapshot:"before cleanup"`: the file is one that
    /// snapshot holds, and still exists.
    Snapshot(String),
    /// Build 9 (TASK-053) `sha256:9f86d081`: the file's checksum starts with
    /// these hex digits (lowercase). Read after every other part of the
    /// search, a whole-set pass like `dupe:` (`keep_checksums`).
    Checksum {
        algorithm: freally_index::Algorithm,
        prefix: String,
    },
    /// Future-lens reservations (Phase 10+). Parsed for forward
    /// compatibility but the executor errors with
    /// `QueryError::UnsupportedModifier` until each owning phase
    /// ships.
    Reserved { name: String, value: String },
}

/// What `empty:` is asking about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyKind {
    /// `empty:` — a zero-byte file *or* a childless folder.
    Any,
    /// `empty:file` / `empty:files` — zero-byte non-directories.
    File,
    /// `empty:folder` / `empty:folders` / `empty:dir` — directories
    /// with no direct children.
    Folder,
    /// `empty:roots` — the top of each subtree that holds no files at
    /// any depth, so a nested chain of empty folders reports once
    /// instead of once per link.
    Roots,
}

impl EmptyKind {
    /// The value as it appears in source (`empty:folder` → `"folder"`).
    /// `Any` has no value — `empty:` is written bare.
    pub fn as_str(self) -> &'static str {
        match self {
            EmptyKind::Any => "",
            EmptyKind::File => "file",
            EmptyKind::Folder => "folder",
            EmptyKind::Roots => "roots",
        }
    }
}

/// Which key a `dupe:`-family predicate groups rows by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DupeKey {
    /// `dupe:` / `dupe:name-size` — same filename *and* same byte size.
    NameSize,
    /// `name-dupe:` / `dupe:name` — same filename.
    Name,
    /// `size-dupe:` / `dupe:size` — same byte size.
    Size,
    /// `dupe:content` — the same bytes (SRC-N22): read through the
    /// content hashes, only among files of the same size.
    Content,
}

impl DupeKey {
    /// Canonical source spelling, for diagnostics and group labels.
    pub fn as_str(self) -> &'static str {
        match self {
            DupeKey::NameSize => "dupe",
            DupeKey::Name => "name-dupe",
            DupeKey::Size => "size-dupe",
            DupeKey::Content => "dupe:content",
        }
    }
}

/// One audio-modifier predicate. Each variant carries the comparator
/// (where applicable) and the comparison value pre-converted into the
/// natural unit of the underlying [`AudioAttributes`](freally_audio::AudioAttributes)
/// field.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioPredicate {
    /// `lufs:<-14` — integrated programme loudness.
    /// Comparator is required (`lufs:foo` would be ambiguous), value
    /// is in LUFS as a `f32`.
    Lufs { op: SizeOp, lufs: f32 },
    /// `codec:flac` — exact-match on the codec short identifier
    /// (lower-cased). Multi-codec is `;`-separated:
    /// `codec:flac;mp3;aac`.
    Codec(Vec<String>),
    /// `length:>3:00` — duration in seconds. `mm:ss` and `hh:mm:ss`
    /// shorthand both supported; bare integers parse as seconds.
    Length { op: SizeOp, seconds: f32 },
    /// `rate:>=44100` — sample rate in Hz. Bare integers; `rate:44100`
    /// (no comparator) implies equality.
    Rate { op: SizeOp, hz: u32 },
    /// `silence:>50%` — silence ratio. The trailing `%` is optional;
    /// `silence:>0.5` and `silence:>50%` are equivalent.
    Silence { op: SizeOp, ratio: f32 },
    /// `dr:>10` — dynamic range in LU.
    DynamicRange { op: SizeOp, lu: f32 },
    /// `peak:>-1` — the measured peak in dBFS (Build 6, TASK-036A).
    Peak { op: SizeOp, dbfs: f32 },
    /// `channels:2` — the channel count (Build 6, TASK-036A).
    Channels { op: SizeOp, count: u16 },
}

/// SRC-N01. One property-lens predicate: which property, and what is
/// being asked of it.
///
/// The property decides the shape of the question — the registry knows
/// that `width` is a number and `camera-make` is text — so the parser
/// looks the key up before it parses the value, and an
/// [`InvalidModifierValue`](crate::error::ParseError::InvalidModifierValue)
/// comes back for `width:landscape` rather than a query that silently
/// matches nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct PropertyPredicate {
    pub id: freally_properties::PropertyId,
    pub test: PropertyTest,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PropertyTest {
    /// `width:>=1920`. Ints and floats both compare as `f64`; the
    /// values involved (pixel counts, byte counts, ratios) are all far
    /// inside the range where that is exact.
    Number { op: SizeOp, value: f64 },
    /// `camera-make:canon;nikon` — case-insensitive substring, any of.
    Text(Vec<String>),
    /// `flash:yes`, and bare `flash:`.
    Bool(bool),
    /// `date-taken:2024-03-04`, `date-taken:>lastweek`. The same
    /// [`DateBound`] `date:` uses, compared against the property's
    /// stored seconds-since-epoch instead of against `mtime_ns`.
    Date(DateBound),
    /// `property:width` — the file has this property at all, whatever
    /// its value. The one question that works for every kind.
    Present,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeOp {
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeUnit {
    Byte,
    Kilo,
    Mega,
    Giga,
    Tera,
}

impl SizeUnit {
    pub fn multiplier(self) -> u64 {
        match self {
            SizeUnit::Byte => 1,
            SizeUnit::Kilo => 1024,
            SizeUnit::Mega => 1024 * 1024,
            SizeUnit::Giga => 1024 * 1024 * 1024,
            SizeUnit::Tera => 1024u64 * 1024 * 1024 * 1024,
        }
    }
}

/// `date:` value, normalised at parse time. Comparisons happen against
/// `mtime_ns` at execute time — or, for SRC-N01's `date-taken:` and
/// `mail-date:`, against the property's stored seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateBound {
    /// Equality on a calendar day (matches Everything's `date:today`,
    /// `date:yesterday`, `date:2024-03-04`).
    Day { epoch_day: i64, op: SizeOp },
    /// Range from a relative anchor (today / yesterday / lastweek /
    /// thisweek / lastmonth / thismonth / lastyear / thisyear).
    Relative(RelativeDate),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelativeDate {
    Today,
    Yesterday,
    ThisWeek,
    LastWeek,
    ThisMonth,
    LastMonth,
    ThisYear,
    LastYear,
}

/// File-attribute single-letters, modelled after Windows `attrib`. The
/// flag bit-positions mirror `dwFileAttributes` for the common subset
/// — Phase 5 uses them as a logical set; the journal subscribers
/// already map per-OS attribute bits onto the shared `attrs` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttribFlag {
    /// `R` — read-only.
    ReadOnly,
    /// `H` — hidden.
    Hidden,
    /// `S` — system.
    System,
    /// `A` — archive.
    Archive,
    /// `D` — directory.
    Directory,
    /// `C` — compressed.
    Compressed,
    /// `E` — encrypted.
    Encrypted,
    /// `T` — temporary.
    Temporary,
    /// `O` — offline / cloud-only.
    Offline,
    /// `L` — symbolic link / reparse point.
    Reparse,
}

impl AttribFlag {
    pub fn from_letter(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'R' => Some(AttribFlag::ReadOnly),
            'H' => Some(AttribFlag::Hidden),
            'S' => Some(AttribFlag::System),
            'A' => Some(AttribFlag::Archive),
            'D' => Some(AttribFlag::Directory),
            'C' => Some(AttribFlag::Compressed),
            'E' => Some(AttribFlag::Encrypted),
            'T' => Some(AttribFlag::Temporary),
            'O' => Some(AttribFlag::Offline),
            'L' => Some(AttribFlag::Reparse),
            _ => None,
        }
    }

    /// Bit position into the unified `attrs` field. Mirrors the
    /// Windows `FILE_ATTRIBUTE_*` constants for the common bits;
    /// macOS / Linux subscribers project their flags onto the same
    /// space so this stays portable.
    pub fn bit(self) -> u64 {
        match self {
            AttribFlag::ReadOnly => 0x0000_0001,
            AttribFlag::Hidden => 0x0000_0002,
            AttribFlag::System => 0x0000_0004,
            AttribFlag::Directory => 0x0000_0010,
            AttribFlag::Archive => 0x0000_0020,
            AttribFlag::Temporary => 0x0000_0100,
            AttribFlag::Reparse => 0x0000_0400,
            AttribFlag::Compressed => 0x0000_0800,
            AttribFlag::Offline => 0x0000_1000,
            AttribFlag::Encrypted => 0x0000_4000,
        }
    }
}
