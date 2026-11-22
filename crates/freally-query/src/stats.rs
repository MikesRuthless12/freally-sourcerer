//! SRC-N07 — aggregate analytics over a result set.
//!
//! What the status bar's result count opens onto: total bytes, the
//! breakdown by extension and by kind, the largest / oldest / newest
//! row, and a histogram of every property the set actually carries.
//!
//! Computed here rather than in the UI for the reason every other
//! number in this app is: the rows are already in memory on this side,
//! and shipping a hundred thousand of them across the IPC boundary so
//! the renderer can add up their sizes would cost more than the whole
//! rest of the query.
//!
//! Values, not sentences. `total_bytes` is a number; the popover
//! formats it with the user's chosen size format and their locale, the
//! same as the size column does.

use std::collections::{BTreeMap, HashMap};

use freally_index::FileRow;
use freally_properties::{Histogram, PropertyId, PropertyProvider};
use serde::{Deserialize, Serialize};

use crate::quick_filters::ALL_QUICK_FILTERS;

/// Rows walked before the summary calls itself a floor. A summary is a
/// glance, and a glance must not take longer than the search did.
pub const MAX_ROWS: usize = 200_000;

/// Extension and kind rows kept. The tail folds into `other` rather
/// than disappearing, so the counts still add up.
const MAX_BREAKDOWN: usize = 12;

/// Property histograms kept, chosen by how much of the set each covers.
const MAX_HISTOGRAMS: usize = 6;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Breakdown {
    /// Extension (lower-cased, no dot) or kind name.
    pub key: String,
    pub count: u64,
    pub bytes: u64,
}

/// One named row of the set — the largest file, the oldest, the newest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatRow {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub mtime_ns: i64,
}

impl StatRow {
    fn of(row: &FileRow) -> Self {
        Self {
            name: row.name.clone(),
            path: row.path.to_string_lossy().to_string(),
            size: row.size,
            mtime_ns: row.mtime_ns,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultStats {
    pub files: u64,
    pub folders: u64,
    /// Total bytes across the files. Folders contribute nothing — a
    /// directory entry's own size is a filesystem detail, not an
    /// answer to "how much is this".
    pub total_bytes: u64,
    pub by_extension: Vec<Breakdown>,
    pub by_kind: Vec<Breakdown>,
    // Omitted rather than sent as null when the set is empty, matching
    // the transport copy of this shape byte for byte — which is what
    // `shared_tables_lockstep` asserts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub largest: Option<StatRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest: Option<StatRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest: Option<StatRow>,
    /// SRC-N01 property distributions, most-covered first.
    #[serde(default)]
    pub histograms: Vec<Histogram>,
    /// True when the walk stopped at [`MAX_ROWS`], so every number
    /// above is a floor.
    #[serde(default)]
    pub truncated: bool,
    /// SRC-N24 (Build 7, TASK-041B): for a search that groups copies of
    /// the same size, its groups and what keeping one of each frees.
    /// Absent for every other search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicates: Option<DupeSummary>,
}

/// How many groups of copies a search found, and the bytes keeping one
/// of each would free.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DupeSummary {
    pub groups: u64,
    pub freed: u64,
}

/// SRC-N24: the summary of a search's duplicate groups. Only groups whose
/// members share a size count (`dupe:`, `size-dupe:`, `dupe:content`):
/// files that share only a name are not copies of each other, and
/// deleting one frees nothing the others hold.
pub fn summarize_duplicates(groups: &[crate::exec::DupeGroup]) -> Option<DupeSummary> {
    let (groups, freed) = groups
        .iter()
        .filter_map(|g| {
            g.key
                .size
                .map(|size| size * (g.len.saturating_sub(1) as u64))
        })
        .fold((0u64, 0u64), |(n, bytes), freed| (n + 1, bytes + freed));
    (groups > 0).then_some(DupeSummary { groups, freed })
}

/// Summarise a result set.
///
/// `properties` is optional: without it the summary is everything but
/// the histograms, which is the right answer when the property lens is
/// switched off rather than an error.
///
/// **The property lookups are cache-only.** Not an optimisation — a
/// correctness property of what this is for. `PropertyProvider::get`
/// extracts on a miss, so summarising two hundred thousand rows through
/// it would read two hundred thousand file headers inside one RPC
/// handler because somebody clicked a number. It charts what is warm,
/// and [`Histogram::counted`] reports the denominator, so a chart over
/// half the set says so rather than pretending.
pub fn summarize(rows: &[FileRow], properties: Option<&dyn PropertyProvider>) -> ResultStats {
    let counted = rows.len().min(MAX_ROWS);
    let mut stats = ResultStats {
        // The caller caps its own query at `MAX_ROWS`, so this is the
        // ceiling being *reached*, not exceeded.
        truncated: rows.len() >= MAX_ROWS,
        ..ResultStats::default()
    };
    // Per extension: count, bytes, and the quick-filter kind it belongs
    // to — resolved once per distinct extension rather than once per
    // row, since it is a scan of six extension tables.
    let mut by_ext: BTreeMap<String, (u64, u64, Option<&'static str>)> = BTreeMap::new();
    // Bucketed as we walk, so a two-hundred-thousand-row summary holds
    // a counter per bar rather than every value it saw.
    let mut per_property: BTreeMap<PropertyId, HashMap<String, u64>> = BTreeMap::new();

    for row in rows.iter().take(counted) {
        if row.attrs & freally_index::ATTR_DIRECTORY != 0 {
            stats.folders += 1;
            continue;
        }
        stats.files += 1;
        stats.total_bytes = stats.total_bytes.saturating_add(row.size);

        let ext = row.ext.as_deref().unwrap_or("");
        let entry = match by_ext.get_mut(ext) {
            Some(e) => e,
            None => by_ext
                .entry(ext.to_ascii_lowercase())
                .or_insert_with(|| (0, 0, kind_of(ext))),
        };
        entry.0 += 1;
        entry.1 = entry.1.saturating_add(row.size);

        if better(&stats.largest, |s| row.size > s.size) {
            stats.largest = Some(StatRow::of(row));
        }
        if better(&stats.oldest, |s| row.mtime_ns < s.mtime_ns) {
            stats.oldest = Some(StatRow::of(row));
        }
        if better(&stats.newest, |s| row.mtime_ns > s.mtime_ns) {
            stats.newest = Some(StatRow::of(row));
        }

        if let Some(provider) = properties {
            if let Some(props) = provider.get_cached(&row.path, row.mtime_ns) {
                for (id, value) in props.iter() {
                    if let Some(label) = freally_properties::bucket_label(*id, value) {
                        *per_property
                            .entry(*id)
                            .or_default()
                            .entry(label)
                            .or_default() += 1;
                    }
                }
            }
        }
    }

    let mut by_kind: BTreeMap<&'static str, (u64, u64)> = BTreeMap::new();
    for (count, bytes, kind) in by_ext.values() {
        if let Some(kind) = kind {
            let k = by_kind.entry(kind).or_default();
            k.0 += count;
            k.1 = k.1.saturating_add(*bytes);
        }
    }

    stats.by_extension = fold(
        by_ext
            .into_iter()
            .map(|(k, (count, bytes, _))| Breakdown {
                key: if k.is_empty() {
                    "(none)".to_string()
                } else {
                    k
                },
                count,
                bytes,
            })
            .collect(),
    );
    stats.by_kind = fold(
        by_kind
            .into_iter()
            .map(|(k, (count, bytes))| Breakdown {
                key: k.to_string(),
                count,
                bytes,
            })
            .collect(),
    );

    let mut histograms: Vec<Histogram> = per_property
        .into_iter()
        .filter_map(|(id, counts)| Histogram::from_counts(id, counts))
        // One bar is not a distribution. `orientation: landscape 40` is
        // a fact the extension breakdown already implies, and it would
        // crowd out a chart that says something.
        .filter(|h| h.buckets.len() > 1)
        .collect();
    histograms.sort_by(|a, b| b.counted.cmp(&a.counted).then_with(|| a.key.cmp(&b.key)));
    histograms.truncate(MAX_HISTOGRAMS);
    stats.histograms = histograms;

    stats
}

/// `true` when there is no incumbent, or when `is_better` says the
/// candidate beats it.
fn better(current: &Option<StatRow>, is_better: impl Fn(&StatRow) -> bool) -> bool {
    match current {
        None => true,
        Some(s) => is_better(s),
    }
}

/// Sort by count descending, keep the head, fold the tail into `other`.
fn fold(mut rows: Vec<Breakdown>) -> Vec<Breakdown> {
    rows.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.key.cmp(&b.key)));
    if rows.len() <= MAX_BREAKDOWN {
        return rows;
    }
    let tail: Vec<Breakdown> = rows.split_off(MAX_BREAKDOWN);
    let other = Breakdown {
        key: "other".to_string(),
        count: tail.iter().map(|r| r.count).sum(),
        bytes: tail.iter().fold(0u64, |a, r| a.saturating_add(r.bytes)),
    };
    rows.push(other);
    rows
}

/// Which quick-filter kind an extension belongs to, if any.
///
/// The name comes from [`QuickFilter::key`], not from a `match`
/// restating it: a seventh quick filter would not fail to compile
/// against a copy, it would just go missing from `by_kind`.
fn kind_of(ext: &str) -> Option<&'static str> {
    if ext.is_empty() {
        return None;
    }
    ALL_QUICK_FILTERS
        .iter()
        .find(|qf| qf.extensions().iter().any(|e| e.eq_ignore_ascii_case(ext)))
        .map(|qf| qf.key())
}

#[cfg(test)]
mod tests {
    // SRC-N24 (Build 7, TASK-041B): what keeping one of each group frees.
    #[test]
    fn duplicates_say_their_groups_and_what_keeping_one_frees() {
        use crate::exec::{DupeGroup, DupeGroupKey};
        let group = |size: Option<u64>, len: usize| DupeGroup {
            key: DupeGroupKey {
                name: None,
                size,
                content: size.is_some(),
            },
            start: 0,
            len,
        };
        // Three copies of 1,000 bytes free 2,000; two of 50 free 50.
        assert_eq!(
            super::summarize_duplicates(&[group(Some(1_000), 3), group(Some(50), 2)]),
            Some(super::DupeSummary {
                groups: 2,
                freed: 2_050
            })
        );
        // Groups by name alone are not copies of each other: nothing to free.
        assert_eq!(super::summarize_duplicates(&[group(None, 4)]), None);
        assert_eq!(super::summarize_duplicates(&[]), None);
    }

    use super::*;
    use freally_properties::{NullProvider, PropertyMap, PropertyValue};
    use std::path::PathBuf;

    fn row(name: &str, ext: Option<&str>, size: u64, mtime_ns: i64, attrs: u64) -> FileRow {
        FileRow {
            file_id: 0,
            name: name.to_string(),
            name_lower: name.to_lowercase(),
            path: PathBuf::from(format!("/tmp/{name}")),
            ext: ext.map(|e| e.to_string()),
            size,
            mtime_ns,
            ctime_ns: mtime_ns,
            attrs,
            volume: String::new(),
        }
    }

    #[test]
    fn counts_files_folders_and_bytes() {
        let rows = vec![
            row("a.png", Some("png"), 100, 10, 0),
            row("b.png", Some("png"), 200, 20, 0),
            row("docs", None, 4096, 5, freally_index::ATTR_DIRECTORY),
        ];
        let stats = summarize(&rows, None);
        assert_eq!(stats.files, 2);
        assert_eq!(stats.folders, 1);
        // The folder's own size is not part of "how much is this".
        assert_eq!(stats.total_bytes, 300);
    }

    #[test]
    fn names_the_largest_oldest_and_newest() {
        let rows = vec![
            row("small.txt", Some("txt"), 10, 500, 0),
            row("big.bin", Some("bin"), 9_000, 100, 0),
            row("recent.log", Some("log"), 20, 900, 0),
        ];
        let stats = summarize(&rows, None);
        assert_eq!(stats.largest.unwrap().name, "big.bin");
        assert_eq!(stats.oldest.unwrap().name, "big.bin");
        assert_eq!(stats.newest.unwrap().name, "recent.log");
    }

    #[test]
    fn breaks_down_by_extension_and_kind() {
        let rows = vec![
            row("a.png", Some("png"), 100, 1, 0),
            row("b.png", Some("png"), 100, 1, 0),
            row("c.mp3", Some("mp3"), 400, 1, 0),
        ];
        let stats = summarize(&rows, None);
        assert_eq!(stats.by_extension[0].key, "png");
        assert_eq!(stats.by_extension[0].count, 2);
        assert_eq!(stats.by_extension[0].bytes, 200);
        let kinds: Vec<&str> = stats.by_kind.iter().map(|b| b.key.as_str()).collect();
        assert!(kinds.contains(&"image"), "{kinds:?}");
        assert!(kinds.contains(&"audio"), "{kinds:?}");
    }

    #[test]
    fn an_extensionless_row_is_named_rather_than_blank() {
        let stats = summarize(&[row("LICENSE", None, 1, 1, 0)], None);
        assert_eq!(stats.by_extension[0].key, "(none)");
    }

    #[test]
    fn the_extension_tail_folds_into_other() {
        let rows: Vec<FileRow> = (0..20)
            .map(|i| row(&format!("f{i}.e{i}"), Some(&format!("e{i}")), 1, 1, 0))
            .collect();
        let stats = summarize(&rows, None);
        assert_eq!(stats.by_extension.len(), MAX_BREAKDOWN + 1);
        assert_eq!(stats.by_extension.last().unwrap().key, "other");
        let total: u64 = stats.by_extension.iter().map(|b| b.count).sum();
        assert_eq!(total, 20);
    }

    #[test]
    fn no_provider_means_no_histograms_rather_than_an_error() {
        let stats = summarize(&[row("a.png", Some("png"), 1, 1, 0)], None);
        assert!(stats.histograms.is_empty());
        let null = NullProvider;
        let stats = summarize(&[row("a.png", Some("png"), 1, 1, 0)], Some(&null));
        assert!(stats.histograms.is_empty());
    }

    /// Properties for a row, without a disk. `get_cached` is what
    /// `summarize` calls — deliberately, so a popover cannot turn into
    /// two hundred thousand header reads — so that is the one that has
    /// to answer.
    struct Stub;
    impl PropertyProvider for Stub {
        fn get(
            &self,
            path: &std::path::Path,
            mtime_ns: i64,
        ) -> Result<Option<std::sync::Arc<PropertyMap>>, freally_properties::PropertyError>
        {
            Ok(self.get_cached(path, mtime_ns))
        }

        fn get_cached(
            &self,
            path: &std::path::Path,
            _mtime_ns: i64,
        ) -> Option<std::sync::Arc<PropertyMap>> {
            let mut m = PropertyMap::new();
            let wide = path.to_string_lossy().contains("wide");
            m.insert(
                PropertyId::Orientation,
                if wide { "landscape" } else { "portrait" },
            );
            m.insert(PropertyId::Width, if wide { 1920i64 } else { 1080i64 });
            Some(std::sync::Arc::new(m))
        }
    }

    #[test]
    fn a_provider_that_only_extracts_contributes_no_histograms() {
        // The guard on SRC-N07's own promise. A provider with nothing
        // cached must produce no charts rather than being asked to read
        // every row's header.
        struct ExtractOnly;
        impl PropertyProvider for ExtractOnly {
            fn get(
                &self,
                _path: &std::path::Path,
                _mtime_ns: i64,
            ) -> Result<Option<std::sync::Arc<PropertyMap>>, freally_properties::PropertyError>
            {
                let mut m = PropertyMap::new();
                m.insert(PropertyId::Orientation, "landscape");
                Ok(Some(std::sync::Arc::new(m)))
            }
        }
        let rows = vec![
            row("a.png", Some("png"), 1, 1, 0),
            row("b.png", Some("png"), 1, 2, 0),
        ];
        assert!(summarize(&rows, Some(&ExtractOnly)).histograms.is_empty());
    }

    #[test]
    fn histograms_come_from_the_properties_the_rows_carry() {
        let rows = vec![
            row("wide-1.png", Some("png"), 1, 1, 0),
            row("wide-2.png", Some("png"), 1, 1, 0),
            row("tall-1.png", Some("png"), 1, 1, 0),
        ];
        let stats = summarize(&rows, Some(&Stub));
        let orientation = stats
            .histograms
            .iter()
            .find(|h| h.key == "orientation")
            .expect("orientation histogram");
        assert_eq!(orientation.counted, 3);
        assert_eq!(orientation.buckets[0].label, "landscape");
        assert_eq!(orientation.buckets[0].count, 2);
    }

    #[test]
    fn a_property_with_one_distinct_value_is_not_charted() {
        // Both rows are "wide", so `Stub` gives them the same
        // orientation — one bar, which is a fact the extension
        // breakdown already implies rather than a distribution.
        let rows = vec![
            row("wide-a.png", Some("png"), 1, 1, 0),
            row("wide-b.png", Some("png"), 1, 1, 0),
        ];
        let stats = summarize(&rows, Some(&Stub));
        assert!(
            !stats.histograms.iter().any(|h| h.key == "orientation"),
            "{:?}",
            stats.histograms
        );
    }

    #[test]
    fn an_empty_set_summarises_to_zero_rather_than_panicking() {
        let stats = summarize(&[], None);
        assert_eq!(stats.files, 0);
        assert_eq!(stats.total_bytes, 0);
        assert!(stats.largest.is_none());
        assert!(!stats.truncated);
    }

    #[test]
    fn values_round_trip_through_json() {
        let rows = vec![row("a.png", Some("png"), 1, 1, 0)];
        let stats = summarize(&rows, None);
        let j = serde_json::to_string(&stats).unwrap();
        let back: ResultStats = serde_json::from_str(&j).unwrap();
        assert_eq!(back, stats);
        // The DTO carries numbers, not rendered text — the popover
        // formats bytes in the user's locale.
        assert!(j.contains("\"total_bytes\":1"), "{j}");
        let _ = PropertyValue::Int(1);
    }
}
