//! Histograms over a property, for SRC-N07's statistics popover.
//!
//! Lives here rather than in the query crate because bucketing depends
//! on what a property *is*: a resolution wants its distinct values
//! counted, a megapixel count wants ranges, and the registry is what
//! knows which is which.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::registry::{PropertyId, ValueKind};
use crate::value::PropertyValue;

/// One bar. `label` is already rendered, because the bucketing rule
/// that produced it is the only thing that knows how to name it —
/// `2.0-4.0 MP` is not recoverable from a pair of floats without
/// knowing they came from a megapixel bucketing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistogramBucket {
    pub label: String,
    pub count: u64,
}

/// The distribution of one property across a result set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Histogram {
    /// The property's DSL key, so the UI can label the chart and offer
    /// "search for this bucket".
    pub key: String,
    /// Buckets, largest first, capped by [`Histogram::MAX_BUCKETS`].
    pub buckets: Vec<HistogramBucket>,
    /// Rows that had this property at all. The denominator: a
    /// resolution histogram over a folder of text files is empty, and
    /// saying "0 of 12 000 rows" is the honest way to show that.
    pub counted: u64,
}

impl Histogram {
    /// Bars past this are noise on a popover. The tail is folded into
    /// a final `other` bucket rather than dropped, so the counts still
    /// add up to `counted`.
    pub const MAX_BUCKETS: usize = 12;

    /// Build a histogram of `id` over the given values.
    ///
    /// Numeric properties are bucketed by magnitude; text and boolean
    /// ones by distinct value. `None` when nothing in the set carried
    /// the property — a chart of nothing is worse than no chart.
    pub fn build<'a>(
        id: PropertyId,
        values: impl Iterator<Item = &'a PropertyValue>,
    ) -> Option<Histogram> {
        let mut counts: HashMap<String, u64> = HashMap::new();
        for value in values {
            if let Some(label) = bucket_label(id, value) {
                *counts.entry(label).or_default() += 1;
            }
        }
        Self::from_counts(id, counts)
    }

    /// Build a histogram from labels that have already been counted.
    ///
    /// The shape a large result set wants: bucketing is a pure function
    /// of one value, so a caller walking two hundred thousand rows can
    /// keep a counter per bucket instead of every value it saw.
    pub fn from_counts(id: PropertyId, counts: HashMap<String, u64>) -> Option<Histogram> {
        let counted: u64 = counts.values().sum();
        if counted == 0 {
            return None;
        }
        let mut counts: Vec<(String, u64)> = counts.into_iter().collect();
        // Ties break by label so the chart is stable across runs — a
        // `HashMap` has no order of its own, and a popover that
        // reshuffled its bars on every open would look broken.
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let mut buckets: Vec<HistogramBucket> = counts
            .into_iter()
            .take(Self::MAX_BUCKETS)
            .map(|(label, count)| HistogramBucket { label, count })
            .collect();
        let shown: u64 = buckets.iter().map(|b| b.count).sum();
        if shown < counted {
            buckets.push(HistogramBucket {
                label: "other".to_string(),
                count: counted - shown,
            });
        }
        Some(Histogram {
            key: id.key().to_string(),
            buckets,
            counted,
        })
    }
}

/// Which bar a value belongs in.
///
/// Public so a caller summarising a large result set can bucket as it
/// walks and keep counters, instead of retaining every value to hand to
/// [`Histogram::build`] at the end.
pub fn bucket_label(id: PropertyId, value: &PropertyValue) -> Option<String> {
    match id.kind() {
        ValueKind::Text | ValueKind::Bool => Some(value.to_string()),
        ValueKind::Int | ValueKind::Float => {
            let n = value.as_f64()?;
            Some(magnitude_bucket(n))
        }
        // A date bucketed by value would give one bar per second. The
        // year is the granularity a popover can show.
        ValueKind::Date => {
            let secs = value.as_i64()?;
            Some(year_of(secs).to_string())
        }
    }
}

/// Powers-of-ten-and-halves: `0`, `1-2`, `2-5`, `5-10`, `10-20`, …
///
/// A fixed bucket count cannot serve both `aspect-ratio` (1 to 2) and
/// `uncompressed-size` (kilobytes to gigabytes); a magnitude ladder
/// serves both without being told which it is looking at.
fn magnitude_bucket(n: f64) -> String {
    if !n.is_finite() {
        return "unknown".to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    let sign = if n < 0.0 { "-" } else { "" };
    let n = n.abs();
    let exp = n.log10().floor();
    let decade = 10f64.powf(exp);
    let leading = n / decade;
    let (lo, hi) = if leading < 2.0 {
        (decade, decade * 2.0)
    } else if leading < 5.0 {
        (decade * 2.0, decade * 5.0)
    } else {
        (decade * 5.0, decade * 10.0)
    };
    format!("{sign}{}-{sign}{}", trim(lo), trim(hi))
}

fn trim(v: f64) -> String {
    if v >= 1.0 && v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Civil year of a seconds-since-epoch instant. The inverse of the
/// `days_from_civil` the extractors use, restricted to the year.
fn year_of(secs: i64) -> i64 {
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    if mp >= 10 { y + 1 } else { y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_properties_bucket_by_distinct_value() {
        let values = [
            PropertyValue::Text("landscape".into()),
            PropertyValue::Text("landscape".into()),
            PropertyValue::Text("portrait".into()),
        ];
        let h = Histogram::build(PropertyId::Orientation, values.iter()).unwrap();
        assert_eq!(h.counted, 3);
        assert_eq!(h.buckets[0].label, "landscape");
        assert_eq!(h.buckets[0].count, 2);
        assert_eq!(h.buckets[1].label, "portrait");
    }

    #[test]
    fn numeric_properties_bucket_by_magnitude() {
        let values = [
            PropertyValue::Int(1920),
            PropertyValue::Int(1080),
            PropertyValue::Int(3840),
        ];
        let h = Histogram::build(PropertyId::Width, values.iter()).unwrap();
        // 1080 and 1920 both sit in 1000-2000; 3840 in 2000-5000.
        assert_eq!(h.counted, 3);
        let by_label: Vec<_> = h.buckets.iter().map(|b| (&b.label, b.count)).collect();
        assert!(
            by_label.contains(&(&"1000-2000".to_string(), 2)),
            "{by_label:?}"
        );
    }

    #[test]
    fn a_property_nothing_carries_produces_no_chart() {
        assert!(Histogram::build(PropertyId::Width, [].iter()).is_none());
    }

    #[test]
    fn the_tail_is_folded_rather_than_dropped() {
        // Fifteen distinct values, twelve bars: the last three become
        // `other`, and the counts still sum to `counted`.
        let values: Vec<PropertyValue> = (0..15)
            .map(|i| PropertyValue::Text(format!("model-{i}")))
            .collect();
        let h = Histogram::build(PropertyId::CameraModel, values.iter()).unwrap();
        assert_eq!(h.buckets.len(), Histogram::MAX_BUCKETS + 1);
        assert_eq!(h.buckets.last().unwrap().label, "other");
        let total: u64 = h.buckets.iter().map(|b| b.count).sum();
        assert_eq!(total, h.counted);
    }

    #[test]
    fn magnitude_buckets_ladder_across_scales() {
        assert_eq!(magnitude_bucket(0.0), "0");
        assert_eq!(magnitude_bucket(1.5), "1-2");
        assert_eq!(magnitude_bucket(3.0), "2-5");
        assert_eq!(magnitude_bucket(7.0), "5-10");
        assert_eq!(magnitude_bucket(1920.0), "1000-2000");
        assert_eq!(magnitude_bucket(0.5), "0.5-1");
        assert_eq!(magnitude_bucket(f64::NAN), "unknown");
    }

    #[test]
    fn dates_bucket_by_year() {
        // 2024-03-04 and 2024-12-31 share a bar; 2025 does not.
        let a = 19_786 * 86_400;
        let b = 20_088 * 86_400;
        let c = 20_089 * 86_400;
        let values = [
            PropertyValue::Int(a),
            PropertyValue::Int(b),
            PropertyValue::Int(c),
        ];
        let h = Histogram::build(PropertyId::DateTaken, values.iter()).unwrap();
        assert_eq!(h.buckets[0].label, "2024");
        assert_eq!(h.buckets[0].count, 2);
    }

    #[test]
    fn year_of_matches_known_instants() {
        assert_eq!(year_of(0), 1970);
        assert_eq!(year_of(19_786 * 86_400), 2024);
        assert_eq!(year_of(-1), 1969);
    }
}
