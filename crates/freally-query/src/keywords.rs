//! The DSL's advertised vocabulary — the keyword lists anything that
//! *suggests* query text reads from.
//!
//! SRC-M10's shell completions are the first consumer. The lists live
//! here rather than inside the completion generator so there is exactly
//! one place to update when a modifier lands, and so a test in this
//! crate can hold them against the parser itself
//! ([`every_advertised_modifier_is_known_to_the_parser`]).
//!
//! Two deliberate exclusions:
//!
//! - **Aliases.** `attrib` is listed; `attr` and `attributes` are not.
//!   Offering three spellings of one modifier makes a completion menu
//!   worse, not better.
//! - **Reserved-but-unimplemented keys.** `content:`, `count:`,
//!   `lang:`, `type:`, `channels:`, `wfn:`, `case:` and
//!   `nodiacritics:` parse (Standing Rule #8) but fail at execute with
//!   `UnsupportedModifier`. Completing them would walk the user into
//!   an error, so they stay out until their owning phase ships.

/// Canonical, executable modifier keys. Written without the trailing
/// `:` so a caller can decide how to present them.
pub const MODIFIER_KEYS: &[&str] = &[
    "attrib",
    "channels",
    "child",
    "child-count",
    "codec",
    // Build 8: what a person gave their files.
    "collection",
    // Build 9 (TASK-053): a file's checksum.
    "crc32",
    "date",
    "descendant-count",
    "dr",
    "dupe",
    "empty",
    "ext",
    "length",
    "lufs",
    "md5",
    "name",
    // Byte-sorted, which the list's own test enforces: `$` (0x24) then
    // `-` (0x2D) then `^` (0x5E).
    "name$",
    "name-dupe",
    "name^",
    "note",
    "parent",
    "path",
    "peak",
    // SRC-N01. The generic namespace is listed; the seventy individual
    // property keys come from the registry through
    // [`all_modifier_keys`] rather than being copied here, because a
    // second copy of that list is a second thing to keep sorted.
    "property",
    "rate",
    "sha1",
    "sha256",
    "silence",
    "similar",
    "size",
    "size-dupe",
    // Build 9 (TASK-051).
    "snapshot",
    "tag",
    "volume",
];

/// Every property key that can be typed as a bare modifier (SRC-N01).
///
/// Read from [`freally_properties::PROPERTIES`] rather than restated,
/// so a property added to the registry is offered by the completions
/// on the next build. Shadowed keys are excluded — `duration:` belongs
/// to the audio lens, and completing it here would suggest a spelling
/// that means something else.
pub fn property_modifier_keys() -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = freally_properties::PROPERTIES
        .iter()
        .filter(|s| !s.shadowed)
        .map(|s| s.key)
        .collect();
    keys.sort_unstable();
    keys
}

/// Everything a completion should offer: [`MODIFIER_KEYS`] plus the
/// property registry, sorted and free of duplicates.
pub fn all_modifier_keys() -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = MODIFIER_KEYS.to_vec();
    keys.extend(property_modifier_keys());
    keys.sort_unstable();
    keys.dedup();
    keys
}

/// Quick-filter aliases, usable bare (`audio:`) or as a lens prefix.
pub const QUICK_FILTER_KEYS: &[&str] = &[
    "archive",
    "audio",
    "document",
    "executable",
    "image",
    "video",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ParseError;
    use crate::parser::parse;

    /// The whole point of this module: if a modifier is renamed or
    /// dropped in the parser, the advertised list must not keep
    /// offering it. `UnknownModifier` is the exact failure that means
    /// "this list has drifted".
    #[test]
    fn every_advertised_modifier_is_known_to_the_parser() {
        for key in MODIFIER_KEYS {
            // A bare `key:` may legitimately be an invalid *value* —
            // `lufs:` needs a comparator. Only `UnknownModifier` means
            // the key itself is gone.
            let source = format!("{key}:");
            if let Err(ParseError::UnknownModifier { name, .. }) = parse(&source) {
                panic!("advertised modifier `{name}:` is not known to the parser");
            }
        }
    }

    /// The test above cannot catch a key whose sigils fall outside the
    /// parser's key charset: `name^:` degrades to a *literal term*
    /// rather than to `UnknownModifier`, so advertising it with no
    /// parser support would pass silently. This asserts the positive —
    /// the key actually produces a modifier node.
    #[test]
    fn every_advertised_modifier_actually_parses_as_a_modifier() {
        use crate::ast::QueryNode;
        for key in MODIFIER_KEYS {
            // A value that is valid for every key: non-empty, and not a
            // comparator-requiring shape for the numeric ones.
            // A checksum key (Build 9) is one only with a value that can be
            // that checksum: eight hex digits.
            let value = if freally_index::Algorithm::from_key(key).is_some() {
                "ba7816bf"
            } else {
                "1"
            };
            let source = format!("{key}:{value}");
            // An invalid *value* is fine; a literal is not.
            if let Ok(q) = parse(&source) {
                assert!(
                    matches!(q.root(), QueryNode::Modifier(_) | QueryNode::And(_)),
                    "`{source}` parsed as {:?}, not a modifier — the key charset \
                     does not accept `{key}`",
                    q.root()
                );
            }
        }
    }

    #[test]
    fn every_advertised_quick_filter_is_known_to_the_parser() {
        for key in QUICK_FILTER_KEYS {
            let source = format!("{key}:");
            if let Err(ParseError::UnknownModifier { name, .. }) = parse(&source) {
                panic!("advertised quick filter `{name}:` is not known to the parser");
            }
        }
    }

    /// SRC-M11 relies on `sole_literal_term` to decide whether there is
    /// anything to correct; these pin the cases where it must decline.
    #[test]
    fn sole_literal_term_finds_the_one_correctable_word() {
        let q = parse("freallly").unwrap();
        assert_eq!(q.sole_literal_term(), Some("freallly"));

        // One literal plus modifiers is still one correctable word.
        let q = parse("freallly ext:txt size:>1mb").unwrap();
        assert_eq!(q.sole_literal_term(), Some("freallly"));
    }

    #[test]
    fn sole_literal_term_declines_when_there_is_nothing_to_correct() {
        // Two literals — no way to know which was mistyped.
        assert_eq!(parse("alpha beta").unwrap().sole_literal_term(), None);
        // A wildcard is a pattern the user meant to write.
        assert_eq!(parse("*.txt").unwrap().sole_literal_term(), None);
        // Modifiers only — an empty result is a real answer.
        assert_eq!(parse("ext:txt").unwrap().sole_literal_term(), None);
        // Correcting an exclusion cannot add results.
        assert_eq!(parse("!freallly").unwrap().sole_literal_term(), None);
    }

    /// SRC-N01. Same contract as the core list: every advertised key
    /// has to reach the parser as a modifier, or the completion menu is
    /// walking people into `UnknownModifier`.
    #[test]
    fn every_property_key_parses_as_a_modifier() {
        use crate::ast::QueryNode;
        for key in property_modifier_keys() {
            let source = format!("{key}:1");
            match parse(&source) {
                Err(ParseError::UnknownModifier { name, .. }) => {
                    panic!("advertised property `{name}:` is not known to the parser")
                }
                Ok(q) => assert!(
                    matches!(q.root(), QueryNode::Modifier(_) | QueryNode::And(_)),
                    "`{source}` parsed as {:?}, not a modifier",
                    q.root()
                ),
                // An invalid *value* for this key is fine — `flash:1`
                // is a bool and `width:1` is a number, and only one of
                // those accepts every spelling.
                Err(_) => {}
            }
        }
    }

    #[test]
    fn the_shadowed_key_is_not_advertised() {
        assert!(!property_modifier_keys().contains(&"duration"));
        assert!(property_modifier_keys().contains(&"width"));
        // ...but the merged list still offers the namespace that
        // reaches it.
        assert!(all_modifier_keys().contains(&"property"));
    }

    #[test]
    fn the_merged_list_is_sorted_and_free_of_duplicates() {
        let all = all_modifier_keys();
        let mut sorted = all.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted, all);
        assert!(all.len() > MODIFIER_KEYS.len());
    }

    #[test]
    fn lists_are_sorted_and_free_of_duplicates() {
        for list in [MODIFIER_KEYS, QUICK_FILTER_KEYS] {
            let mut sorted = list.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(
                sorted.as_slice(),
                list,
                "keyword list must be sorted + unique"
            );
        }
    }
}
