//! What one extracted property *is*.
//!
//! Four shapes, because four is what the DSL can compare: a number you
//! can order (`width:>1920`), a real (`aspect-ratio:>1.7`), text you can
//! match a substring of (`camera-model:R5`), and a flag
//! (`has-alpha:yes`). Dates are `Int` seconds-since-epoch with a
//! [`ValueKind::Date`] tag on the *registry* entry, so the parser knows
//! to accept `2024-03-04` where the value is stored as a number.
//!
//! There is no `List`. Every property that wanted one — supported
//! scripts, table names, keywords — reads better as one joined string,
//! because the only question asked of it is "does it contain X".

use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", content = "v")]
pub enum PropertyValue {
    #[serde(rename = "i")]
    Int(i64),
    #[serde(rename = "f")]
    Float(f64),
    #[serde(rename = "s")]
    Text(String),
    #[serde(rename = "b")]
    Bool(bool),
}

impl PropertyValue {
    /// The number this value compares as, when a numeric comparator is
    /// applied to it. `Bool` deliberately does not answer: `flash:>0`
    /// is a query with no meaning, and inventing `true == 1` here would
    /// make it silently succeed.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PropertyValue::Int(i) => Some(*i as f64),
            PropertyValue::Float(f) => Some(*f),
            PropertyValue::Text(_) | PropertyValue::Bool(_) => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            PropertyValue::Int(i) => Some(*i),
            // Truncation is the right rounding for the two callers:
            // a column formatter and an equality comparator.
            PropertyValue::Float(f) => Some(*f as i64),
            PropertyValue::Text(_) | PropertyValue::Bool(_) => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            PropertyValue::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            PropertyValue::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

impl fmt::Display for PropertyValue {
    /// The fallback rendering, used by the CLI's `--fields` output and
    /// by tests. The UI formats through its own locale-aware path — a
    /// megapixel count is `12.2` here and `12,2` in `de`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PropertyValue::Int(i) => write!(f, "{i}"),
            PropertyValue::Float(v) => {
                // Two decimals, then trimmed: `1.78`, `2`, `59.94`.
                let s = format!("{v:.2}");
                let s = s.trim_end_matches('0').trim_end_matches('.');
                write!(f, "{s}")
            }
            PropertyValue::Text(s) => write!(f, "{s}"),
            PropertyValue::Bool(b) => write!(f, "{b}"),
        }
    }
}

impl From<i64> for PropertyValue {
    fn from(v: i64) -> Self {
        PropertyValue::Int(v)
    }
}
impl From<u32> for PropertyValue {
    fn from(v: u32) -> Self {
        PropertyValue::Int(v as i64)
    }
}
impl From<u64> for PropertyValue {
    fn from(v: u64) -> Self {
        // Sizes and offsets fit; a value past `i64::MAX` is a corrupt
        // header, and saturating is better than wrapping to negative.
        PropertyValue::Int(v.min(i64::MAX as u64) as i64)
    }
}
impl From<f64> for PropertyValue {
    fn from(v: f64) -> Self {
        PropertyValue::Float(v)
    }
}
impl From<bool> for PropertyValue {
    fn from(v: bool) -> Self {
        PropertyValue::Bool(v)
    }
}
impl From<String> for PropertyValue {
    fn from(v: String) -> Self {
        PropertyValue::Text(v)
    }
}
impl From<&str> for PropertyValue {
    fn from(v: &str) -> Self {
        PropertyValue::Text(v.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_refuses_numeric_comparison() {
        // `flash:>0` must not quietly become `true > 0`.
        assert_eq!(PropertyValue::Bool(true).as_f64(), None);
        assert_eq!(PropertyValue::Bool(true).as_i64(), None);
    }

    #[test]
    fn float_display_trims_trailing_zeros() {
        assert_eq!(PropertyValue::Float(1.7777).to_string(), "1.78");
        assert_eq!(PropertyValue::Float(2.0).to_string(), "2");
        assert_eq!(PropertyValue::Float(59.94).to_string(), "59.94");
    }

    #[test]
    fn json_round_trip_is_tagged() {
        for v in [
            PropertyValue::Int(-3),
            PropertyValue::Float(1.5),
            PropertyValue::Text("Canon".into()),
            PropertyValue::Bool(false),
        ] {
            let j = serde_json::to_string(&v).unwrap();
            let back: PropertyValue = serde_json::from_str(&j).unwrap();
            assert_eq!(v, back, "round trip through {j}");
        }
    }

    #[test]
    fn huge_u64_saturates_rather_than_wrapping() {
        assert_eq!(PropertyValue::from(u64::MAX), PropertyValue::Int(i64::MAX));
    }
}
