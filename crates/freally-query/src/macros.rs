//! Macros (Build 9, TASK-050): named query fragments a person defines and
//! uses inside a query, as Everything's filter macros are spelled.
//!
//! `work` standing for `ext:pdf;docx path:Documents` makes `work:` mean that
//! query; a macro whose query holds `$1$` takes one value (`by:lovelace`
//! with `by` → `artist:$1$ OR album-artist:$1$`). A value given to a macro
//! without `$1$` is one more term, ANDed, as a quick filter's is
//! (`audio:foo`).
//!
//! Expansion is a pass over the text before the parser reads it, so the
//! grammar (Standing Rule #8) is untouched: each use becomes its query in
//! parentheses. Nothing inside a quoted phrase is ever expanded.
//!
//! **Limits:** a name is letters, digits and `-`, and never anything the
//! parser already reads before a `:` (a modifier, a quick filter, a
//! property): the parser itself is asked, so the two never drift. A macro
//! may use another, [`MAX_DEPTH`] deep, and a loop is refused by name.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ast::{QueryNode, TextPattern};
use crate::error::ParseError;
use crate::parser::parse;

/// How deep one macro may use another.
pub const MAX_DEPTH: usize = 8;
/// The longest a search may grow to, its macros expanded: the shell's own
/// bound on a search (`MAX_QUERY_SOURCE_LEN`).
pub const MAX_EXPANSION: usize = 64_000;

/// One macro as the settings keep it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Macro {
    pub name: String,
    pub query: String,
}

/// Why a macro was refused, or a query using one could not be expanded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MacroError {
    #[error("`{name}` is not a macro name: use letters, digits and `-`")]
    InvalidName { name: String },
    #[error("`{name}:` is already part of the search syntax")]
    Builtin { name: String },
    #[error("`{name}` is defined twice")]
    Duplicate { name: String },
    #[error("`{name}` has an empty query")]
    Empty { name: String },
    #[error("macros use each other more than {MAX_DEPTH} deep, at `{name}:`")]
    TooDeep { name: String },
    #[error("the macros grow this search past {MAX_EXPANSION} characters")]
    TooLong { length: usize },
    #[error("macros use each other in a loop: {}", chain.join(" → "))]
    Loop { chain: Vec<String> },
    #[error("`{name}:` needs a value, as in `{name}:something`")]
    MissingValue { name: String },
}

/// The macros a search is read with: names compared without regard to case.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Macros {
    by_name: BTreeMap<String, String>,
    /// The list as it was given, names as the person wrote them, to keep.
    list: Vec<Macro>,
}

impl Macros {
    /// Every macro checked: its name free and well formed, defined once,
    /// its query not empty. The first refusal is the answer.
    pub fn new(list: &[Macro]) -> Result<Self, MacroError> {
        let mut by_name = BTreeMap::new();
        for m in list {
            let key = check_name(&m.name)?;
            if m.query.trim().is_empty() {
                return Err(MacroError::Empty {
                    name: m.name.clone(),
                });
            }
            if by_name.insert(key, m.query.trim().to_string()).is_some() {
                return Err(MacroError::Duplicate {
                    name: m.name.clone(),
                });
            }
        }
        Ok(Self {
            by_name,
            list: list.to_vec(),
        })
    }

    /// The macros as they were given, to keep and to show.
    pub fn as_list(&self) -> &[Macro] {
        &self.list
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    /// The names, lowercase, for the completions and the macro list.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(String::as_str)
    }

    /// `source` with every use of a macro replaced by its query in
    /// parentheses. A source using none comes back unchanged.
    pub fn expand(&self, source: &str) -> Result<String, MacroError> {
        if self.by_name.is_empty() {
            return Ok(source.to_string());
        }
        self.expand_in(source, &mut Vec::new())
    }

    fn expand_in(&self, source: &str, chain: &mut Vec<String>) -> Result<String, MacroError> {
        let bytes = source.as_bytes();
        let mut out = String::with_capacity(source.len());
        let mut i = 0;
        let mut in_quote = false;
        while i < bytes.len() {
            let c = bytes[i];
            if c == b'"' {
                in_quote = !in_quote;
                out.push('"');
                i += 1;
                continue;
            }
            let starts_token = i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b'(' | b'|' | b'!');
            if !in_quote && starts_token {
                if let Some((key, after_colon)) = self.macro_at(source, i) {
                    let (value, next) = value_at(source, after_colon);
                    let body = &self.by_name[&key];
                    if chain.contains(&key) {
                        let mut looped = chain.clone();
                        looped.push(key);
                        return Err(MacroError::Loop { chain: looped });
                    }
                    if chain.len() >= MAX_DEPTH {
                        return Err(MacroError::TooDeep { name: key });
                    }
                    let filled = if body.contains("$1$") {
                        if value.is_empty() {
                            return Err(MacroError::MissingValue { name: key });
                        }
                        fill(body, value)?
                    } else if value.is_empty() {
                        body.clone()
                    } else {
                        format!("{body} {value}")
                    };
                    chain.push(key);
                    let inner = self.expand_in(&filled, chain)?;
                    chain.pop();
                    out.push('(');
                    out.push_str(&inner);
                    out.push(')');
                    // Bounded in size as well as depth (Build 9's review): a
                    // few macros each using the next several times would
                    // otherwise grow one word without end.
                    if out.len() > MAX_EXPANSION {
                        return Err(MacroError::TooLong { length: out.len() });
                    }
                    i = next;
                    continue;
                }
            }
            // Copy one whole character (the source is UTF-8).
            let len = utf8_len(c);
            out.push_str(&source[i..i + len]);
            i += len;
        }
        Ok(out)
    }

    /// The macro named at `at` (`name:`), lowercase, and where its value starts.
    fn macro_at(&self, source: &str, at: usize) -> Option<(String, usize)> {
        let rest = &source[at..];
        let end = rest.find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-'))?;
        if end == 0 || !rest[end..].starts_with(':') {
            return None;
        }
        let key = rest[..end].to_ascii_lowercase();
        self.by_name
            .contains_key(&key)
            .then_some((key, at + end + 1))
    }
}

/// A macro's value: a quoted phrase, quotes kept, or the run of characters
/// up to the next space or `)` or `|`. And where the text goes on.
fn value_at(source: &str, at: usize) -> (&str, usize) {
    let rest = &source[at..];
    if let Some(inside) = rest.strip_prefix('"') {
        return match inside.find('"') {
            Some(close) => (&rest[..close + 2], at + close + 2),
            None => (rest, source.len()),
        };
    }
    let end = rest
        .find(|ch: char| ch.is_whitespace() || ch == ')' || ch == '|')
        .unwrap_or(rest.len());
    (&rest[..end], at + end)
}

fn utf8_len(first: u8) -> usize {
    match first {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    }
}

/// A well-formed name the parser does not already read before a `:`,
/// lowercase. Asking the parser keeps this true as modifiers are added.
fn check_name(name: &str) -> Result<String, MacroError> {
    // Two characters at least: one letter before a `:` is a drive (`c:\`).
    let ok = name.len() >= 2
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        && !name.starts_with('-');
    if !ok {
        return Err(MacroError::InvalidName {
            name: name.to_string(),
        });
    }
    let key = name.to_ascii_lowercase();
    // `key:x`, not `key:`: a bare `key:` is read as words whatever the key.
    // Free when the parser calls it an unknown modifier, or reads it as
    // plain words (a key outside its charset, `m0:` or `re-name:`); taken
    // when it is anything else (a modifier, a quick filter, a lens,
    // `regex:`, or a value the modifier refuses).
    match parse(&format!("{key}:x")) {
        Err(ParseError::UnknownModifier { .. }) => Ok(key),
        Ok(q) if matches!(q.root(), QueryNode::Text(TextPattern::Literal(_))) => Ok(key),
        _ => Err(MacroError::Builtin {
            name: name.to_string(),
        }),
    }
}

/// `body` with every `$1$` filled by `value`, refused past [`MAX_EXPANSION`]
/// before it is built: a body using `$1$` a thousand times with a 60 KB value
/// built a 60 MB string first (Gemini's review, S-25).
fn fill(body: &str, value: &str) -> Result<String, MacroError> {
    let uses = body.matches("$1$").count();
    let length = (body.len() - uses * 3).saturating_add(uses.saturating_mul(value.len()));
    if length > MAX_EXPANSION {
        return Err(MacroError::TooLong { length });
    }
    Ok(body.replace("$1$", value))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn macros(list: &[(&str, &str)]) -> Macros {
        let list: Vec<Macro> = list
            .iter()
            .map(|(name, query)| Macro {
                name: name.to_string(),
                query: query.to_string(),
            })
            .collect();
        Macros::new(&list).unwrap()
    }

    /// S-25 (Gemini, 2026-12-01): `$1$` was replaced before any size check, so
    /// a body using it a thousand times with a 60 KB value built a 60 MB string
    /// first. The fill is refused before it is built.
    #[test]
    fn a_fill_past_the_limit_is_refused_before_it_is_built() {
        let body = "$1$ ".repeat(1_000);
        let value = "x".repeat(60_000);
        assert!(matches!(
            fill(&body, &value),
            Err(MacroError::TooLong { .. })
        ));
        assert_eq!(fill("ext:$1$", "pdf").unwrap(), "ext:pdf");
    }

    #[test]
    fn a_macro_stands_for_its_query() {
        let m = macros(&[("work", "ext:pdf;docx path:Documents")]);
        assert_eq!(m.expand("work:").unwrap(), "(ext:pdf;docx path:Documents)");
        assert_eq!(
            m.expand("taxes work:").unwrap(),
            "taxes (ext:pdf;docx path:Documents)"
        );
    }

    #[test]
    fn names_are_read_without_regard_to_case() {
        let m = macros(&[("Work", "ext:pdf")]);
        assert_eq!(m.expand("WORK:").unwrap(), "(ext:pdf)");
    }

    #[test]
    fn a_value_fills_dollar_one() {
        let m = macros(&[("by", "artist:$1$ OR album-artist:$1$")]);
        assert_eq!(
            m.expand("by:lovelace").unwrap(),
            "(artist:lovelace OR album-artist:lovelace)"
        );
        assert_eq!(
            m.expand(r#"by:"ada lovelace" ext:mp3"#).unwrap(),
            r#"(artist:"ada lovelace" OR album-artist:"ada lovelace") ext:mp3"#
        );
    }

    #[test]
    fn a_value_without_dollar_one_is_one_more_term_as_a_quick_filters_is() {
        let m = macros(&[("work", "ext:pdf")]);
        assert_eq!(m.expand("work:taxes").unwrap(), "(ext:pdf taxes)");
    }

    #[test]
    fn a_macro_that_needs_a_value_says_so() {
        let m = macros(&[("by", "artist:$1$")]);
        assert_eq!(
            m.expand("by:"),
            Err(MacroError::MissingValue { name: "by".into() })
        );
    }

    #[test]
    fn nothing_in_a_quoted_phrase_or_mid_word_is_expanded() {
        let m = macros(&[("work", "ext:pdf")]);
        assert_eq!(
            m.expand(r#""work: and more""#).unwrap(),
            r#""work: and more""#
        );
        assert_eq!(m.expand("path:work:").unwrap(), "path:work:");
        assert_eq!(m.expand("mywork:").unwrap(), "mywork:");
    }

    #[test]
    fn a_macro_works_inside_groups_and_after_not_and_or() {
        let m = macros(&[("work", "ext:pdf")]);
        assert_eq!(
            m.expand("(work: | x) !work:").unwrap(),
            "((ext:pdf) | x) !(ext:pdf)"
        );
    }

    #[test]
    fn macros_may_use_each_other() {
        let m = macros(&[("work", "ext:pdf"), ("taxes", "work: path:Taxes")]);
        assert_eq!(m.expand("taxes:").unwrap(), "((ext:pdf) path:Taxes)");
    }

    #[test]
    fn a_loop_is_refused_by_name() {
        let m = macros(&[("first", "second:"), ("second", "first:")]);
        assert_eq!(
            m.expand("first:"),
            Err(MacroError::Loop {
                chain: vec!["first".into(), "second".into(), "first".into()]
            })
        );
    }

    /// Found by Build 9's review: depth was bounded, size was not. Four
    /// macros each using the next four times grow one word into 4^4 copies;
    /// eight deep, into 65,536. An expansion past MAX_EXPANSION is refused.
    #[test]
    fn an_expansion_past_the_bound_is_refused() {
        let list: Vec<(String, String)> = (0..8)
            .map(|i| {
                let body = if i == 7 {
                    "ext:pdf".to_string()
                } else {
                    vec![format!("w{}:", i + 1); 4].join(" ")
                };
                (format!("w{i}"), body)
            })
            .collect();
        let pairs: Vec<(&str, &str)> = list.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let m = macros(&pairs);
        assert!(matches!(m.expand("w0:"), Err(MacroError::TooLong { .. })));
        // A short chain is still fine.
        assert!(m.expand("w6:").is_ok());
    }

    #[test]
    fn more_than_eight_deep_is_refused() {
        let list: Vec<(String, String)> = (0..=MAX_DEPTH)
            .map(|i| {
                (
                    format!("m{i}"),
                    if i == MAX_DEPTH {
                        "x".to_string()
                    } else {
                        format!("m{}:", i + 1)
                    },
                )
            })
            .collect();
        let pairs: Vec<(&str, &str)> = list.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let m = macros(&pairs);
        assert!(matches!(m.expand("m0:"), Err(MacroError::TooDeep { .. })));
        // eight deep is still fine
        assert!(m.expand("m1:").is_ok());
    }

    #[test]
    fn a_name_the_syntax_already_has_is_refused() {
        for taken in [
            "ext", "EXT", "audio", "docs", "size", "tag", "width", "regex",
        ] {
            let refused = Macros::new(&[Macro {
                name: taken.into(),
                query: "x".into(),
            }]);
            assert_eq!(
                refused,
                Err(MacroError::Builtin { name: taken.into() }),
                "{taken}"
            );
        }
    }

    #[test]
    fn a_name_is_letters_digits_and_dashes_and_defined_once() {
        for bad in ["", "c", "two words", "a:b", "-lead", "dé"] {
            let refused = Macros::new(&[Macro {
                name: bad.into(),
                query: "x".into(),
            }]);
            assert_eq!(
                refused,
                Err(MacroError::InvalidName { name: bad.into() }),
                "{bad:?}"
            );
        }
        let twice = Macros::new(&[
            Macro {
                name: "work".into(),
                query: "x".into(),
            },
            Macro {
                name: "WORK".into(),
                query: "y".into(),
            },
        ]);
        assert_eq!(
            twice,
            Err(MacroError::Duplicate {
                name: "WORK".into()
            })
        );
        let empty = Macros::new(&[Macro {
            name: "work".into(),
            query: "  ".into(),
        }]);
        assert_eq!(
            empty,
            Err(MacroError::Empty {
                name: "work".into()
            })
        );
    }

    #[test]
    fn a_search_using_no_macro_comes_back_unchanged() {
        let m = macros(&[("work", "ext:pdf")]);
        for source in ["", "taxes ext:pdf", "größe ü:", "日本語 work"] {
            assert_eq!(m.expand(source).unwrap(), source);
        }
        assert_eq!(Macros::default().expand("work:").unwrap(), "work:");
    }

    #[test]
    fn what_a_macro_expands_to_parses() {
        let m = macros(&[("work", "ext:pdf;docx"), ("by", "artist:$1$")]);
        for source in ["work:", "taxes work: | by:ada", "!(work:)"] {
            let expanded = m.expand(source).unwrap();
            parse(&expanded).unwrap_or_else(|e| panic!("{source} → {expanded}: {e}"));
        }
    }
}
