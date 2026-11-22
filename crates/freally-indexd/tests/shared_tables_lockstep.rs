//! Cross-crate table lockstep.
//!
//! `freally-rpc` is the transport layer and deliberately depends on
//! neither `freally-query` nor `freally-index`, so a couple of small
//! tables are duplicated there rather than imported. `freally-indexd`
//! depends on all three, which makes it the one place that can assert
//! the copies still agree — a drifted table is otherwise invisible
//! until a user notices the wrong files in an export.

use freally_query::QuickFilter;
use freally_rpc::filelist::AUDIO_EXTENSIONS;

#[test]
fn audio_extensions_match_the_quick_filter() {
    let mut from_rpc: Vec<&str> = AUDIO_EXTENSIONS.to_vec();
    let mut from_query: Vec<&str> = QuickFilter::Audio.extensions().to_vec();
    from_rpc.sort_unstable();
    from_query.sort_unstable();
    assert_eq!(
        from_rpc, from_query,
        "freally_rpc::filelist::AUDIO_EXTENSIONS has drifted from \
         QuickFilter::Audio — an M3U export would carry a different set \
         of files than the Audio quick filter shows"
    );
}

/// SRC-N07. `freally-rpc` keeps its own copy of the statistics shape
/// for the same reason it keeps its own `AUDIO_EXTENSIONS`: it is the
/// transport and depends on neither the query crate nor the index.
///
/// A drifted field here is invisible until a user opens the popover and
/// sees a blank panel, so the two shapes are held together by
/// serializing one and deserializing the other. Field names, types and
/// optionality all have to agree for that to pass.
#[test]
fn the_result_stats_shape_survives_the_transport_copy() {
    let from_query = freally_query::ResultStats {
        files: 3,
        folders: 1,
        total_bytes: 4_096,
        by_extension: vec![freally_query::Breakdown {
            key: "png".into(),
            count: 2,
            bytes: 2_048,
        }],
        by_kind: vec![freally_query::Breakdown {
            key: "image".into(),
            count: 2,
            bytes: 2_048,
        }],
        largest: Some(freally_query::StatRow {
            name: "hero.png".into(),
            path: "/vault/hero.png".into(),
            size: 2_000,
            mtime_ns: 1_700_000_000_000_000_000,
        }),
        oldest: None,
        newest: None,
        histograms: vec![freally_properties::Histogram {
            key: "orientation".into(),
            buckets: vec![freally_properties::HistogramBucket {
                label: "landscape".into(),
                count: 2,
            }],
            counted: 2,
        }],
        truncated: false,
        duplicates: Some(freally_query::DupeSummary {
            groups: 2,
            freed: 2_050,
        }),
    };

    let from_rpc = freally_rpc::ResultStats {
        files: 3,
        folders: 1,
        total_bytes: 4_096,
        by_extension: vec![freally_rpc::StatBreakdown {
            key: "png".into(),
            count: 2,
            bytes: 2_048,
        }],
        by_kind: vec![freally_rpc::StatBreakdown {
            key: "image".into(),
            count: 2,
            bytes: 2_048,
        }],
        largest: Some(freally_rpc::StatRow {
            name: "hero.png".into(),
            path: "/vault/hero.png".into(),
            size: 2_000,
            modified_ms: 1_700_000_000_000,
        }),
        oldest: None,
        newest: None,
        histograms: vec![freally_rpc::StatHistogram {
            key: "orientation".into(),
            buckets: vec![freally_rpc::StatBucket {
                label: "landscape".into(),
                count: 2,
            }],
            counted: 2,
        }],
        truncated: false,
        duplicates: Some(freally_rpc::DupeSummary {
            groups: 2,
            freed: 2_050,
        }),
    };

    fn keys(v: &serde_json::Value) -> Vec<String> {
        match v {
            serde_json::Value::Object(map) => map.keys().cloned().collect(),
            other => panic!("expected an object, got {other}"),
        }
    }

    let q = serde_json::to_value(&from_query).unwrap();
    let r = serde_json::to_value(&from_rpc).unwrap();
    assert_eq!(
        keys(&q),
        keys(&r),
        "the two ResultStats shapes have drifted at the top level"
    );
    assert_eq!(
        keys(&q["by_extension"][0]),
        keys(&r["by_extension"][0]),
        "Breakdown has drifted"
    );
    assert_eq!(
        keys(&q["histograms"][0]),
        keys(&r["histograms"][0]),
        "Histogram has drifted"
    );
    assert_eq!(
        keys(&q["histograms"][0]["buckets"][0]),
        keys(&r["histograms"][0]["buckets"][0]),
        "HistogramBucket has drifted"
    );

    // `StatRow` is the one deliberate difference: the query crate keeps
    // nanoseconds because that is what the index stores, and the wire
    // carries milliseconds because that is what a JS `Date` holds
    // without losing precision. Everything either side of that has to
    // still agree.
    let mut q_row = keys(&q["largest"]);
    let mut r_row = keys(&r["largest"]);
    assert!(q_row.iter().any(|k| k == "mtime_ns"), "{q_row:?}");
    assert!(r_row.iter().any(|k| k == "modified_ms"), "{r_row:?}");
    q_row.retain(|k| k != "mtime_ns");
    r_row.retain(|k| k != "modified_ms");
    assert_eq!(q_row, r_row, "StatRow has drifted beyond the timestamp");
}

/// SRC-N06. The UI names property columns by registry key, and the
/// daemon looks them up by the same key. A property whose key is not
/// resolvable is a column that renders blank forever.
#[test]
fn every_property_key_resolves_through_the_public_lookup() {
    for spec in freally_properties::PROPERTIES {
        assert_eq!(
            freally_properties::by_key(spec.key).map(|s| s.id),
            Some(spec.id),
            "`{}` does not resolve through the lookup the daemon uses",
            spec.key
        );
    }
}

#[test]
fn the_directory_attribute_bit_agrees_across_crates() {
    // `freally_index::ATTR_DIRECTORY` is the canonical home; the query
    // crate spells it as an `AttribFlag`, and `freally-rpc` keeps its
    // own `u32` copy for the `.efu` attribute column.
    assert_eq!(
        freally_query::AttribFlag::Directory.bit(),
        freally_index::ATTR_DIRECTORY
    );
}
