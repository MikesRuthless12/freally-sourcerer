//! [`PropertyMap`] — what one file's extraction produced.
//!
//! A `BTreeMap` rather than a struct with sixty `Option` fields: most
//! files carry three or four properties, and a struct would spend the
//! other fifty-six on `None`. Ordered rather than hashed so the cache
//! JSON has a stable byte layout, which is what lets a fixture assert
//! against it.

use std::collections::BTreeMap;
use std::collections::btree_map::Iter;

use serde::{Deserialize, Serialize};

use crate::registry::{PropertyGroup, PropertyId};
use crate::value::PropertyValue;

/// The most characters a text property keeps ([`PropertyMap::insert_text`]).
pub const MAX_TEXT_CHARS: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PropertyMap(BTreeMap<PropertyId, PropertyValue>);

impl PropertyMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a property. Later writes win, which is what the layered
    /// extractors want: the container header sets `width`, and an EXIF
    /// block that disagrees is the more specific answer.
    ///
    /// A float JSON cannot hold (NaN, infinity) is not recorded: the cache
    /// wrote it as `null` and then could not read itself back (Gemini's
    /// review, B-29).
    pub fn insert(&mut self, id: PropertyId, value: impl Into<PropertyValue>) {
        let value = value.into();
        if let PropertyValue::Float(f) = value
            && !f.is_finite()
        {
            return;
        }
        self.0.insert(id, value);
    }

    /// Record a property only when the text is non-empty, after
    /// trimming. Every text extractor needs this: an OOXML `<dc:creator/>`
    /// and a PDF `/Author ()` both mean "absent", and storing the empty
    /// string would make `author:` match them.
    ///
    /// At most [`MAX_TEXT_CHARS`] characters are kept: the text comes out
    /// of the file, and a tag is bounded only by its decoder (Build 6's
    /// review: a crafted MP3's megabyte-long artist went whole into the
    /// cache and every row that shows it).
    pub fn insert_text(&mut self, id: PropertyId, value: impl AsRef<str>) {
        let trimmed = value.as_ref().trim();
        if !trimmed.is_empty() {
            let kept = match trimmed.char_indices().nth(MAX_TEXT_CHARS) {
                Some((cut, _)) => &trimmed[..cut],
                None => trimmed,
            };
            self.0.insert(id, PropertyValue::Text(kept.to_string()));
        }
    }

    pub fn get(&self, id: PropertyId) -> Option<&PropertyValue> {
        self.0.get(&id)
    }

    pub fn contains(&self, id: PropertyId) -> bool {
        self.0.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> Iter<'_, PropertyId, PropertyValue> {
        self.0.iter()
    }

    /// Drop every property whose group the caller has turned off.
    /// Applied after extraction rather than before it because the
    /// extractors are routed by *file* type while the toggles are by
    /// *property* group — a JPEG produces both `Image` and `Exif`
    /// properties from one read of one file.
    pub fn retain_groups(&mut self, enabled: &dyn Fn(PropertyGroup) -> bool) {
        self.0.retain(|id, _| enabled(id.group()));
    }

    /// Fold another map into this one, the other map winning ties.
    pub fn extend_from(&mut self, other: PropertyMap) {
        self.0.extend(other.0);
    }
}

impl IntoIterator for PropertyMap {
    type Item = (PropertyId, PropertyValue);
    type IntoIter = std::collections::btree_map::IntoIter<PropertyId, PropertyValue>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a PropertyMap {
    type Item = (&'a PropertyId, &'a PropertyValue);
    type IntoIter = Iter<'a, PropertyId, PropertyValue>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl FromIterator<(PropertyId, PropertyValue)> for PropertyMap {
    fn from_iter<T: IntoIterator<Item = (PropertyId, PropertyValue)>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-29 (Gemini, 2026-12-01): a huge EXIF aperture value made
    /// `2^(Av/2)` infinite, and Matroska floats can be NaN. JSON has no
    /// such numbers: the cache wrote `null` and then could not read itself.
    #[test]
    fn a_number_json_cannot_hold_is_not_recorded() {
        let mut m = PropertyMap::new();
        m.insert(PropertyId::Aperture, f64::INFINITY);
        m.insert(PropertyId::FocalLength, f64::NAN);
        assert!(!m.contains(PropertyId::Aperture));
        assert!(!m.contains(PropertyId::FocalLength));
        m.insert(PropertyId::Aperture, 2.8);
        assert!(m.contains(PropertyId::Aperture));
    }

    #[test]
    fn insert_text_skips_blank_and_trims() {
        let mut m = PropertyMap::new();
        m.insert_text(PropertyId::Author, "  ");
        m.insert_text(PropertyId::Title, "  Quarterly Report \n");
        assert!(!m.contains(PropertyId::Author));
        assert_eq!(
            m.get(PropertyId::Title),
            Some(&PropertyValue::Text("Quarterly Report".into()))
        );
    }

    /// Build 6's review: a tag is bounded only by the decoder's metadata limit (megabytes), so a
    /// crafted MP3's artist or a PDF's title was carried whole into the property cache and every
    /// row and statistic that shows it. A text property keeps its first 1,024 characters, cut on
    /// a character boundary (a multi-byte character at the cut is never split).
    #[test]
    fn insert_text_keeps_at_most_1024_characters() {
        let mut m = PropertyMap::new();
        m.insert_text(PropertyId::Artist, "a".repeat(1024 * 1024));
        assert_eq!(
            m.get(PropertyId::Artist),
            Some(&PropertyValue::Text("a".repeat(1024)))
        );
        m.insert_text(PropertyId::Title, "é".repeat(2000));
        assert_eq!(
            m.get(PropertyId::Title),
            Some(&PropertyValue::Text("é".repeat(1024)))
        );
        m.insert_text(PropertyId::Album, "Note G");
        assert_eq!(
            m.get(PropertyId::Album),
            Some(&PropertyValue::Text("Note G".into()))
        );
    }

    #[test]
    fn later_write_wins() {
        let mut m = PropertyMap::new();
        m.insert(PropertyId::Width, 100i64);
        m.insert(PropertyId::Width, 4032i64);
        assert_eq!(m.get(PropertyId::Width), Some(&PropertyValue::Int(4032)));
    }

    #[test]
    fn retain_groups_drops_disabled_families() {
        let mut m = PropertyMap::new();
        m.insert(PropertyId::Width, 4032i64);
        m.insert(PropertyId::Iso, 400i64);
        m.retain_groups(&|g| g != PropertyGroup::Exif);
        assert!(m.contains(PropertyId::Width));
        assert!(!m.contains(PropertyId::Iso));
    }

    #[test]
    fn json_keys_are_the_dsl_keys() {
        let mut m = PropertyMap::new();
        m.insert(PropertyId::AspectRatio, 1.777f64);
        let j = serde_json::to_string(&m).unwrap();
        assert!(j.contains("\"aspect-ratio\""), "{j}");
        let back: PropertyMap = serde_json::from_str(&j).unwrap();
        assert_eq!(back, m);
    }
}
