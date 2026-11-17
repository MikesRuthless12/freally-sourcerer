//! Build 5 smoke — SRC-N01 … SRC-N15, the property lens end to end.
//!
//! The per-format parsers are unit-tested inside `freally-properties`,
//! where a fixture can be eight bytes long. What this proves is the
//! wiring nothing else covers:
//!
//!   1. Every registry key parses as a modifier, with the value grammar
//!      the registry says it has — `width:>1920` is a number,
//!      `camera-make:canon` is text, `flash:` is a bare boolean.
//!   2. `execute_with_lenses` filters real rows by real headers: a PNG
//!      written to disk, indexed, and found by its dimensions.
//!   3. A property query with no provider surfaces the typed
//!      `PropertyProviderUnavailable`, mirroring the Phase-6 and
//!      Phase-9 contracts rather than returning empty results.
//!   4. The cache invalidates on `mtime_ns`, which is how the journal
//!      reaches a lens that never subscribed to it.
//!   5. `length:` falls back to SRC-N05's `duration` property for a
//!      video, so one modifier answers about both media kinds.
//!   6. Properties compose with the filename lens: `report width:>1000`
//!      is one query, not two.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_properties::{PropertyCache, PropertyId, PropertyProvider, PropertyValue};
use freally_query::{
    ExecOpts, Lenses, ModifierKind, PropertyTest, QueryError, QueryNode, execute_with_lenses, parse,
};
use tempfile::{TempDir, tempdir};

// ---------- fixtures ----------------------------------------------------

/// A PNG header: eight bytes of signature and one IHDR. No pixels —
/// the whole point of SRC-N02 is that none are needed.
fn png(w: u32, h: u32, color_type: u8) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    v.extend_from_slice(&13u32.to_be_bytes());
    v.extend_from_slice(b"IHDR");
    v.extend_from_slice(&w.to_be_bytes());
    v.extend_from_slice(&h.to_be_bytes());
    v.extend_from_slice(&[8, color_type, 0, 0, 0]);
    v.extend_from_slice(&[0; 4]);
    // An IDAT stops the ancillary-chunk walk, as in a real file.
    v.extend_from_slice(&4u32.to_be_bytes());
    v.extend_from_slice(b"IDAT");
    v.extend_from_slice(&[0; 8]);
    v
}

/// A JPEG header: EXIF naming the camera `model` and, `with_gps`, a GPS
/// directory holding a fix; then the frame header, 4032 × 3024.
fn jpeg(model: &[u8; 2], with_gps: bool) -> Vec<u8> {
    fn entry(v: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: [u8; 4]) {
        v.extend_from_slice(&tag.to_le_bytes());
        v.extend_from_slice(&typ.to_le_bytes());
        v.extend_from_slice(&count.to_le_bytes());
        v.extend_from_slice(&value);
    }
    let n: u16 = if with_gps { 2 } else { 1 };
    let gps_at = 8 + 2 + 12 * u32::from(n) + 4;
    let mut tiff = b"II".to_vec();
    tiff.extend_from_slice(&42u16.to_le_bytes());
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&n.to_le_bytes());
    entry(&mut tiff, 0x0110, 2, 3, [model[0], model[1], 0, 0]); // Model
    if with_gps {
        entry(&mut tiff, 0x8825, 4, 1, gps_at.to_le_bytes()); // the GPS directory
    }
    tiff.extend_from_slice(&0u32.to_le_bytes());
    if with_gps {
        tiff.extend_from_slice(&2u16.to_le_bytes());
        entry(&mut tiff, 0x0000, 1, 4, [2, 3, 0, 0]); // GPSVersionID
        entry(&mut tiff, 0x0001, 2, 2, *b"N\0\0\0"); // GPSLatitudeRef
        tiff.extend_from_slice(&0u32.to_le_bytes());
    }
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE1];
    v.extend_from_slice(&((2 + 6 + tiff.len()) as u16).to_be_bytes());
    v.extend_from_slice(b"Exif\0\0");
    v.extend(tiff);
    // SOF0: length, precision, height, width, three components.
    v.extend_from_slice(&[0xFF, 0xC0, 0, 17, 8]);
    v.extend_from_slice(&3024u16.to_be_bytes());
    v.extend_from_slice(&4032u16.to_be_bytes());
    v.push(3);
    v.extend_from_slice(&[0; 9]);
    v
}

/// An ISOBMFF file with just enough `moov`/`mvhd` for a duration.
fn mp4(seconds: u32) -> Vec<u8> {
    fn bx(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(kind);
        v.extend_from_slice(payload);
        v
    }
    let mut mvhd = vec![0u8; 4];
    mvhd.extend_from_slice(&0u32.to_be_bytes());
    mvhd.extend_from_slice(&0u32.to_be_bytes());
    mvhd.extend_from_slice(&1_000u32.to_be_bytes()); // timescale
    mvhd.extend_from_slice(&(seconds * 1_000).to_be_bytes());
    mvhd.extend(std::iter::repeat_n(0u8, 80));

    let mut file = 24u32.to_be_bytes().to_vec();
    file.extend_from_slice(b"ftypisom");
    file.extend(std::iter::repeat_n(0u8, 12));
    file.extend(bx(b"moov", &bx(b"mvhd", &mvhd)));
    file
}

/// The same movie as a phone writes it: 600 KB of media first, `moov`
/// after it, past the 512 KB the extractor reads from the front.
fn mp4_moov_last(seconds: u32) -> Vec<u8> {
    let front = mp4(seconds);
    let (ftyp, moov) = front.split_at(24);
    let media = 600 * 1024;
    let mut file = ftyp.to_vec();
    file.extend_from_slice(&((media + 8) as u32).to_be_bytes());
    file.extend_from_slice(b"mdat");
    file.extend(std::iter::repeat_n(0u8, media));
    file.extend_from_slice(moov);
    file
}

fn write(dir: &TempDir, name: &str, bytes: &[u8]) -> PathBuf {
    let p = dir.path().join(name);
    std::fs::write(&p, bytes).unwrap();
    p
}

const MTIME: i64 = 1_700_000_000_000_000_000;

fn create_event(path: &Path, mtime_ns: i64) -> JournalEvent {
    JournalEvent::Create {
        path: path.to_path_buf(),
        size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        mtime_ns: mtime_ns as i128,
        ctime_ns: mtime_ns as i128,
        attrs: 0,
    }
}

/// Index every path under one `Index`, committed and ready to query.
fn index_of(paths: &[&Path]) -> (TempDir, Arc<Index>) {
    let idx_dir = tempdir().unwrap();
    let idx = Index::open(idx_dir.path()).unwrap();
    let events: Vec<JournalEvent> = paths.iter().map(|p| create_event(p, MTIME)).collect();
    idx.apply(&events).unwrap();
    idx.commit().unwrap();
    (idx_dir, idx)
}

fn run(idx: &Index, cache: &Arc<PropertyCache>, source: &str) -> Vec<String> {
    let q = parse(source).unwrap();
    let provider: &dyn PropertyProvider = cache.as_ref();
    let rs = execute_with_lenses(
        idx,
        Lenses {
            properties: Some(provider),
            ..Lenses::default()
        },
        &q,
        ExecOpts::default(),
    )
    .unwrap();
    let mut names: Vec<String> = rs.collect().into_iter().map(|r| r.name).collect();
    names.sort();
    names
}

// ---------- (1) the DSL -------------------------------------------------

#[test]
fn every_registry_key_parses_with_the_grammar_its_kind_implies() {
    use freally_properties::{PROPERTIES, ValueKind};

    for spec in PROPERTIES {
        if spec.shadowed {
            continue;
        }
        let source = match spec.kind {
            ValueKind::Int | ValueKind::Float => format!("{}:>1", spec.key),
            ValueKind::Text => format!("{}:something", spec.key),
            ValueKind::Bool => format!("{}:yes", spec.key),
            ValueKind::Date => format!("{}:2024-03-04", spec.key),
        };
        let q = parse(&source).unwrap_or_else(|e| panic!("`{source}` did not parse: {e}"));
        let QueryNode::Modifier(m) = q.root() else {
            panic!("`{source}` parsed as {:?}, not a modifier", q.root());
        };
        let ModifierKind::Property(p) = &m.kind else {
            panic!("`{source}` is not a property predicate");
        };
        assert_eq!(p.id, spec.id, "`{source}` resolved to the wrong property");
    }
}

#[test]
fn value_grammars_reject_what_does_not_fit_them() {
    // A number where text was typed, and text where a number was.
    assert!(parse("width:landscape").is_err());
    assert!(parse("flash:maybe").is_err());
    assert!(parse("date-taken:not-a-day").is_err());
    // ...and accept the shapes that do fit.
    assert!(parse("width:>=1920").is_ok());
    assert!(parse("aspect-ratio:<1.5").is_ok());
    assert!(parse("camera-make:canon;nikon").is_ok());
    assert!(parse("has-gps:").is_ok());
    assert!(parse("date-taken:>2024-01-01").is_ok());
}

#[test]
fn the_property_namespace_reaches_a_shadowed_key() {
    // `duration:` has meant the audio lens since Phase 9, so the bare
    // spelling must keep meaning that; the namespace is the way to the
    // SRC-N05 property of the same name.
    let q = parse("property:duration>60").unwrap();
    let QueryNode::Modifier(m) = q.root() else {
        panic!("not a modifier");
    };
    let ModifierKind::Property(p) = &m.kind else {
        panic!("not a property predicate");
    };
    assert_eq!(p.id, PropertyId::Duration);

    let audio = parse("duration:>60").unwrap();
    let QueryNode::Modifier(m) = audio.root() else {
        panic!("not a modifier");
    };
    assert!(matches!(&m.kind, ModifierKind::Audio(_)));
}

#[test]
fn a_bare_property_asks_only_whether_it_is_there() {
    let q = parse("property:camera-model").unwrap();
    let QueryNode::Modifier(m) = q.root() else {
        panic!("not a modifier");
    };
    let ModifierKind::Property(p) = &m.kind else {
        panic!("not a property predicate");
    };
    assert!(matches!(p.test, PropertyTest::Present));
}

#[test]
fn an_unknown_property_name_says_so() {
    let err = parse("property:widht>10").unwrap_err();
    assert!(
        format!("{err}").contains("widht"),
        "the error should name what was typed: {err}"
    );
}

#[test]
fn the_namespace_form_reaches_text_and_boolean_properties() {
    // The comparator between key and value is the namespace grammar's
    // separator, and it used to be swallowed into the value: `Text`
    // and `Bool` never called `split_op`, so the needle came out as
    // `=canon` and matched nothing at all. Since `=` is the only
    // separator the grammar accepts, *no* text or boolean property was
    // reachable this way, and it failed as zero rows rather than as an
    // error.
    let q = parse("property:camera-make=canon").unwrap();
    let QueryNode::Modifier(m) = q.root() else {
        panic!("not a modifier");
    };
    let ModifierKind::Property(p) = &m.kind else {
        panic!("not a property predicate");
    };
    let PropertyTest::Text(needles) = &p.test else {
        panic!("not a text test: {:?}", p.test);
    };
    assert_eq!(needles, &["canon".to_string()]);

    let q = parse("property:has-alpha=yes").unwrap();
    let QueryNode::Modifier(m) = q.root() else {
        panic!("not a modifier");
    };
    let ModifierKind::Property(p) = &m.kind else {
        panic!("not a property predicate");
    };
    assert!(matches!(p.test, PropertyTest::Bool(true)));
}

#[test]
fn a_text_property_folds_the_way_the_haystack_does() {
    // The needle is lowercased at parse time and the row's value at
    // match time. Those were two different foldings — ASCII here,
    // full-Unicode there — so `MÜLLER` kept its `Ü`, met a `ü`, and
    // never matched. One-directional case sensitivity, silently.
    let q = parse("camera-model:MÜLLER").unwrap();
    let QueryNode::Modifier(m) = q.root() else {
        panic!("not a modifier");
    };
    let ModifierKind::Property(p) = &m.kind else {
        panic!("not a property predicate");
    };
    let PropertyTest::Text(needles) = &p.test else {
        panic!("not a text test");
    };
    assert_eq!(needles, &["müller".to_string()]);
    assert_eq!(needles[0], "MÜLLER".to_lowercase());
}

#[test]
fn an_ordering_comparator_on_a_text_property_is_refused() {
    // `camera-make>canon` means nothing. Better to say so than to hunt
    // for a needle that begins with a `>`.
    let err = parse("property:camera-make>canon").unwrap_err();
    assert!(
        format!("{err}").contains('='),
        "the error should point at the spelling that works: {err}"
    );
}

// ---------- (2) end to end ---------------------------------------------

#[test]
fn dimensions_filter_real_rows() {
    let dir = tempdir().unwrap();
    let wide = write(&dir, "wide-shot.png", &png(1920, 1080, 6));
    let tall = write(&dir, "tall-shot.png", &png(1080, 1920, 6));
    let small = write(&dir, "thumb.png", &png(64, 64, 2));
    let (_idx_dir, idx) = index_of(&[&wide, &tall, &small]);
    let cache = Arc::new(PropertyCache::new());

    assert_eq!(
        run(&idx, &cache, "width:>1000"),
        vec!["tall-shot.png", "wide-shot.png"]
    );
    assert_eq!(
        run(&idx, &cache, "orientation:portrait"),
        vec!["tall-shot.png"]
    );
    assert_eq!(run(&idx, &cache, "megapixels:<0.1"), vec!["thumb.png"]);
    // A file with no alpha channel does not match `has-alpha:`.
    assert_eq!(
        run(&idx, &cache, "has-alpha:yes"),
        vec!["tall-shot.png", "wide-shot.png"]
    );
    assert_eq!(run(&idx, &cache, "has-alpha:no"), vec!["thumb.png"]);
}

#[test]
fn properties_compose_with_the_filename_lens() {
    let dir = tempdir().unwrap();
    let a = write(&dir, "report-hero.png", &png(2400, 1600, 2));
    let b = write(&dir, "report-thumb.png", &png(120, 80, 2));
    let c = write(&dir, "invoice-hero.png", &png(2400, 1600, 2));
    let (_idx_dir, idx) = index_of(&[&a, &b, &c]);
    let cache = Arc::new(PropertyCache::new());

    assert_eq!(
        run(&idx, &cache, "report width:>1000"),
        vec!["report-hero.png"]
    );
}

#[test]
fn a_row_with_no_such_property_never_matches_a_comparator() {
    // The subtle one: `width:<10000` is true of every image and must
    // still be false for a text file, even though "nothing" is less
    // than ten thousand.
    let dir = tempdir().unwrap();
    let notes = write(&dir, "notes.txt", b"not an image");
    let shot = write(&dir, "shot.png", &png(800, 600, 2));
    let (_idx_dir, idx) = index_of(&[&notes, &shot]);
    let cache = Arc::new(PropertyCache::new());

    assert_eq!(run(&idx, &cache, "width:<10000"), vec!["shot.png"]);
}

/// SRC-N03 end to end: camera data and the GPS flag find real photos.
/// A photo whose EXIF has no GPS directory answers `has-gps:no`. Found
/// 2026-11-16 (Build 4, TASK-008): it answered nothing, so `has-gps:no`
/// found no photo without a location, the one search the flag is for.
#[test]
fn camera_data_and_the_gps_flag_filter_real_rows() {
    let dir = tempdir().unwrap();
    let located = write(&dir, "trip-r5.jpg", &jpeg(b"R5", true));
    let plain = write(&dir, "trip-z6.jpg", &jpeg(b"Z6", false));
    let (_idx_dir, idx) = index_of(&[&located, &plain]);
    let cache = Arc::new(PropertyCache::new());

    assert_eq!(run(&idx, &cache, "camera-model:r5"), vec!["trip-r5.jpg"]);
    assert_eq!(run(&idx, &cache, "has-gps:yes"), vec!["trip-r5.jpg"]);
    assert_eq!(run(&idx, &cache, "has-gps:no"), vec!["trip-z6.jpg"]);
    assert_eq!(
        run(&idx, &cache, "width:4032 orientation:landscape"),
        vec!["trip-r5.jpg", "trip-z6.jpg"]
    );
}

/// "Total" (the changelog's word): a header that lies or stops short is
/// a row with no properties, never an error and never a wrong answer.
#[test]
fn a_lying_or_cut_header_is_no_match_never_an_error() {
    let dir = tempdir().unwrap();
    let real = write(&dir, "real.png", &png(800, 600, 2));
    let text = write(&dir, "notes.png", b"a text file named like a picture");
    let cut_png = write(&dir, "cut.png", &png(800, 600, 2)[..20]);
    let cut_jpg = write(&dir, "cut.jpg", &jpeg(b"R5", true)[..30]);
    let gif = write(&dir, "cut.gif", b"GIF89a");
    let empty = write(&dir, "empty.webp", b"");
    let (_idx_dir, idx) = index_of(&[&real, &text, &cut_png, &cut_jpg, &gif, &empty]);
    let cache = Arc::new(PropertyCache::new());

    // `run` unwraps: an error from any of them fails here.
    assert_eq!(run(&idx, &cache, "width:<100000"), vec!["real.png"]);
    assert_eq!(run(&idx, &cache, "has-alpha:no"), vec!["real.png"]);
    assert!(run(&idx, &cache, "camera-model:r5").is_empty());
    assert!(run(&idx, &cache, "has-gps:").is_empty());
}

// ---------- (3) the missing-provider contract ---------------------------

#[test]
fn a_property_query_without_a_provider_surfaces_a_typed_error() {
    let idx_dir = tempdir().unwrap();
    let idx = Index::open(idx_dir.path()).unwrap();
    let q = parse("width:>1920").unwrap();
    let err = execute_with_lenses(&idx, Lenses::default(), &q, ExecOpts::default()).unwrap_err();
    assert!(matches!(err, QueryError::PropertyProviderUnavailable));
}

// ---------- (4) invalidation -------------------------------------------

#[test]
fn a_changed_mtime_re_extracts() {
    let dir = tempdir().unwrap();
    let shot = write(&dir, "shot.png", &png(800, 600, 2));
    let cache = PropertyCache::new();

    let first = cache.get(&shot, MTIME).unwrap().unwrap();
    assert_eq!(first.get(PropertyId::Width), Some(&PropertyValue::Int(800)));

    // The file is replaced in place, as an editor would.
    std::fs::write(&shot, png(1600, 900, 2)).unwrap();
    // The old mtime still serves the old answer — that is the cache
    // working, not a bug.
    assert_eq!(
        cache
            .get(&shot, MTIME)
            .unwrap()
            .unwrap()
            .get(PropertyId::Width),
        Some(&PropertyValue::Int(800))
    );
    // A new mtime is what the journal would report, and it re-reads.
    let second = cache.get(&shot, MTIME + 1).unwrap().unwrap();
    assert_eq!(
        second.get(PropertyId::Width),
        Some(&PropertyValue::Int(1600))
    );
}

// ---------- (5) `length:` over video ------------------------------------

#[test]
fn length_falls_back_to_the_video_duration_property() {
    let dir = tempdir().unwrap();
    let long = write(&dir, "feature.mp4", &mp4(600));
    let short = write(&dir, "clip.mp4", &mp4(12));
    let (_idx_dir, idx) = index_of(&[&long, &short]);
    let cache = Arc::new(PropertyCache::new());

    // `length:>3:00` is the audio lens's spelling; with no audio
    // provider wired it answers from SRC-N05's duration.
    assert_eq!(run(&idx, &cache, "length:>3:00"), vec!["feature.mp4"]);
    assert_eq!(run(&idx, &cache, "property:duration<60"), vec!["clip.mp4"]);
}

/// SRC-N05 end to end, for the videos people actually have: a phone's,
/// its `moov` after the media. Found 2026-11-16 (Build 4, TASK-009): such
/// a video had no duration, so `length:` never found it.
#[test]
fn a_phone_video_with_its_moov_last_answers_length() {
    let dir = tempdir().unwrap();
    let long = write(&dir, "phone-long.mp4", &mp4_moov_last(600));
    let short = write(&dir, "phone-short.mp4", &mp4_moov_last(12));
    let (_idx_dir, idx) = index_of(&[&long, &short]);
    let cache = Arc::new(PropertyCache::new());

    assert_eq!(run(&idx, &cache, "length:>3:00"), vec!["phone-long.mp4"]);
    assert_eq!(
        run(&idx, &cache, "property:duration<60"),
        vec!["phone-short.mp4"]
    );
}

// ---------- (6) the toggles --------------------------------------------

#[test]
fn a_disabled_group_stops_answering() {
    let dir = tempdir().unwrap();
    let shot = write(&dir, "shot.png", &png(1920, 1080, 2));
    let (_idx_dir, idx) = index_of(&[&shot]);
    let cache = Arc::new(PropertyCache::new());
    assert_eq!(run(&idx, &cache, "width:>1000"), vec!["shot.png"]);

    cache.set_group_enabled(freally_properties::PropertyGroup::Image, false);
    assert!(run(&idx, &cache, "width:>1000").is_empty());

    cache.set_group_enabled(freally_properties::PropertyGroup::Image, true);
    assert_eq!(run(&idx, &cache, "width:>1000"), vec!["shot.png"]);
}

#[test]
fn a_disabled_lens_stops_answering_everything() {
    let dir = tempdir().unwrap();
    let shot = write(&dir, "shot.png", &png(1920, 1080, 2));
    let (_idx_dir, idx) = index_of(&[&shot]);
    let cache = Arc::new(PropertyCache::new());
    cache.set_enabled(false);
    assert!(run(&idx, &cache, "width:>1000").is_empty());
}
