//! Query tokenizer + recursive-descent parser.
//!
//! Voidtools' Everything uses an unusual, undocumented-but-stable grammar
//! that we mirror 1:1 in `parse()`. Highlights:
//!
//! * Whitespace between atoms is implicit `AND`.
//! * `OR` and `AND` are case-insensitive keywords.
//! * `!` is a prefix-`NOT`; the `NOT` keyword exists too.
//! * `regex:<pattern>` introduces a raw regex; everything else is a
//!   literal substring (or a wildcard if it contains `*` / `?`).
//! * Quoted strings preserve internal whitespace and disable
//!   wildcard / regex parsing for that atom.
//! * `IDENT:VALUE` is a modifier; whitespace is forbidden either side
//!   of the colon (Everything's choice — we follow it for parity).
//! * Quick filters (`audio:` etc.) are modelled as no-value modifiers.

use std::str::FromStr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;

use crate::ast::{
    AttribFlag, AudioPredicate, DateBound, DupeKey, EmptyKind, LensKind, ModifierKind,
    ModifierPredicate, PropertyPredicate, PropertyTest, Query, QueryNode, RelativeDate, SizeOp,
    SizeUnit, TextPattern,
};
use crate::error::ParseError;
use crate::quick_filters::QuickFilter;

const SECS_PER_DAY: i64 = 86_400;

/// Caller-supplied parse-time toggles. Defaults match Phase 5's
/// behavior so existing callers stay source-compatible.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParseOpts {
    /// `--strict-everything` mode. When true, the parser rejects every
    /// modifier and lens prefix that voidtools' Everything does not
    /// document — `similar:`, every audio modifier (`lufs:`, `codec:`,
    /// `length:`, `rate:`, `samplerate:`, `silence:`, `dr:`,
    /// `duration:`), and the `audio:(...)` / `content:(...)` /
    /// `similar:(...)` lens prefixes. The voidtools-shaped surface
    /// (`size:`, `date:`, `ext:`, `attrib:`, `path:` / `parent:` /
    /// `child:` / `name:` / `folder:`, quick filters, regex,
    /// wildcards, boolean glue, parens, the muscle-memory toggles in
    /// `Reserved`) keeps parsing.
    ///
    /// Freally-only modifiers in this mode surface as
    /// [`ParseError::StrictEverythingViolation`]. Phase 11's UI
    /// surfaces this so a user can paste a Freally query into a
    /// voidtools-pure session and see *which* modifiers wouldn't ship.
    pub strict_everything: bool,
    /// Search › Enable Regex: the whole search is one regular expression
    /// over the name, as voidtools' Everything reads it with its own toggle
    /// on, spaces and all. A leading `regex:` (the regex builder writes
    /// one) says the same thing. Off, `regex:<pattern>` still introduces a
    /// regex term inside an ordinary query.
    pub regex: bool,
}

impl ParseOpts {
    /// `--strict-everything` shorthand.
    pub fn strict() -> Self {
        Self {
            strict_everything: true,
            ..Self::default()
        }
    }
}

/// Parse an Everything-syntax query string. The result holds the
/// original `s` so the plan cache can key on it. Equivalent to
/// `parse_with(s, ParseOpts::default())`.
pub fn parse(s: &str) -> Result<Query, ParseError> {
    parse_with(s, ParseOpts::default())
}

/// Parse with caller-supplied [`ParseOpts`]. The Phase-10 entry point.
pub fn parse_with(s: &str, opts: ParseOpts) -> Result<Query, ParseError> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    if opts.regex {
        let pattern = match trimmed.get(..6) {
            Some(head) if head.eq_ignore_ascii_case("regex:") => &trimmed[6..],
            _ => trimmed,
        };
        let compiled = Regex::new(pattern).map_err(|e| ParseError::InvalidRegex {
            regex: pattern.to_string(),
            source: e,
        })?;
        return Ok(Query::new(
            s.to_string(),
            QueryNode::Text(TextPattern::Regex {
                raw: pattern.to_string(),
                compiled: Arc::new(compiled),
            }),
        ));
    }
    let tokens = tokenize(trimmed)?;
    let mut p = Parser::new(&tokens, opts);
    let root = p.parse_or()?;
    if p.pos < p.tokens.len() {
        let bad = &p.tokens[p.pos];
        return Err(ParseError::UnexpectedToken {
            pos: bad.byte_pos,
            token: bad.lexeme.clone(),
        });
    }
    Ok(Query::new(s.to_string(), root))
}

/// A search and the kinds it is narrowed to (the Filters toolbar, the
/// sidebar, the Search menu's kinds): each read on its own, then both must
/// hold. The search is read under `opts`; the kinds never as a regex, so
/// Search › Enable Regex reads the person's own term and nothing the app
/// added to it. Either may be empty; both empty is [`ParseError::Empty`].
pub fn parse_with_filter(source: &str, filter: &str, opts: ParseOpts) -> Result<Query, ParseError> {
    let kinds_opts = ParseOpts {
        regex: false,
        ..opts
    };
    match (source.trim().is_empty(), filter.trim().is_empty()) {
        (_, true) => parse_with(source, opts),
        (true, false) => parse_with(filter, kinds_opts),
        (false, false) => {
            let kinds = parse_with(filter, kinds_opts)?;
            let search = parse_with(source, opts)?;
            Ok(Query::new(
                format!("{} {}", filter.trim(), source.trim()),
                QueryNode::And(vec![kinds.root().clone(), search.root().clone()]),
            ))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokKind {
    /// Bare word, modifier-key, or modifier-key:value chunk. The
    /// parser later inspects whether `:` appears.
    Word,
    /// Quoted string. Outer quotes stripped by the tokenizer.
    Quoted,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `!` prefix-not.
    Bang,
    /// Reserved keyword `AND` (case-insensitive).
    And,
    /// Reserved keyword `OR` (case-insensitive).
    Or,
    /// Reserved keyword `NOT` (case-insensitive).
    Not,
}

#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub(crate) kind: TokKind,
    pub(crate) lexeme: String,
    pub(crate) byte_pos: usize,
    /// Byte length of the original source span this token covers,
    /// including any sigils (outer quotes for `Quoted`, the leading
    /// `(` for a lens-prefix grouping). The closed half-open range is
    /// `byte_pos..byte_pos + byte_len`.
    pub(crate) byte_len: usize,
}

pub(crate) fn tokenize(s: &str) -> Result<Vec<Token>, ParseError> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'(' {
            out.push(Token {
                kind: TokKind::LParen,
                lexeme: "(".into(),
                byte_pos: i,
                byte_len: 1,
            });
            i += 1;
            continue;
        }
        if b == b')' {
            out.push(Token {
                kind: TokKind::RParen,
                lexeme: ")".into(),
                byte_pos: i,
                byte_len: 1,
            });
            i += 1;
            continue;
        }
        if b == b'!' {
            // Voidtools-Everything semantics: `!` is a prefix-NOT when
            // it sits at the start of input, after whitespace, or right
            // after a `(` / `)` / `!` / `AND` / `OR` / `NOT` token.
            // Glued mid-word (`foo!bar`) it's literal. The `)` case is
            // load-bearing: `(a)!b` parses as `(a) AND !b`, matching
            // Everything's documented behavior.
            let prev_byte_is_boundary =
                i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b'\r' | b'\n' | b'(' | b')');
            let prev_tok_is_boundary = out
                .last()
                .map(|t| {
                    matches!(
                        t.kind,
                        TokKind::LParen
                            | TokKind::RParen
                            | TokKind::And
                            | TokKind::Or
                            | TokKind::Not
                            | TokKind::Bang
                    )
                })
                .unwrap_or(true);
            if prev_byte_is_boundary || prev_tok_is_boundary {
                out.push(Token {
                    kind: TokKind::Bang,
                    lexeme: "!".into(),
                    byte_pos: i,
                    byte_len: 1,
                });
                i += 1;
                continue;
            }
        }
        if b == b'"' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            if j >= bytes.len() {
                return Err(ParseError::UnexpectedEof { pos: i });
            }
            // SAFETY: between two `"` markers within a Rust `&str` the
            // bytes are still valid UTF-8 because we never sliced
            // mid-codepoint (we only stop on the ASCII `"` byte).
            let lex = std::str::from_utf8(&bytes[start..j])
                .map_err(|_| ParseError::UnexpectedToken {
                    pos: i,
                    token: "<invalid utf-8>".into(),
                })?
                .to_string();
            // Span includes both quotes so the IPC layer can highlight
            // the delimiters; lexeme is the inner string (no quotes).
            out.push(Token {
                kind: TokKind::Quoted,
                lexeme: lex,
                byte_pos: i,
                byte_len: j + 1 - i,
            });
            i = j + 1;
            continue;
        }
        // Word — eat until whitespace or paren.
        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'('
            && bytes[i] != b')'
        {
            // A modifier's value in quotes, `path:"C:\Program Files"`, runs
            // to its closing quote, spaces and parens included (voidtools'
            // Everything reads it so); the quotes stay in the lexeme and
            // `classify_word` takes them off.
            if bytes[i] == b'"' && i > start && bytes[i - 1] == b':' {
                let close = bytes[i + 1..]
                    .iter()
                    .position(|&c| c == b'"')
                    .ok_or(ParseError::UnexpectedEof { pos: i })?;
                i += close + 2;
                continue;
            }
            i += 1;
        }
        let lex = std::str::from_utf8(&bytes[start..i])
            .map_err(|_| ParseError::UnexpectedToken {
                pos: start,
                token: "<invalid utf-8>".into(),
            })?
            .to_string();
        let kind = match lex.to_ascii_uppercase().as_str() {
            "AND" => TokKind::And,
            // A bar on its own is OR, as voidtools' Everything reads it (Build 12, record 103);
            // glued inside a word it stays part of the word.
            "OR" | "|" => TokKind::Or,
            "NOT" => TokKind::Not,
            _ => TokKind::Word,
        };
        let len = i - start;
        out.push(Token {
            kind,
            lexeme: lex,
            byte_pos: start,
            byte_len: len,
        });
    }
    Ok(out)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    opts: ParseOpts,
    /// How many `(` and `!` the parser is inside: each is a level of
    /// recursion, bounded by [`MAX_NESTING`].
    depth: usize,
}

/// The deepest a query may nest `(` and `!`: a few thousand overflowed the
/// stack and aborted the process (Gemini's review, S-25). No real search
/// comes near it.
const MAX_NESTING: usize = 64;

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token], opts: ParseOpts) -> Self {
        Self {
            tokens,
            pos: 0,
            opts,
            depth: 0,
        }
    }

    /// One level deeper, refused past [`MAX_NESTING`]; the caller steps back
    /// out with `self.depth -= 1`.
    fn enter(&mut self, pos: usize) -> Result<(), ParseError> {
        if self.depth >= MAX_NESTING {
            return Err(ParseError::TooDeep { pos });
        }
        self.depth += 1;
        Ok(())
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> &Token {
        let t = &self.tokens[self.pos];
        self.pos += 1;
        t
    }

    fn parse_or(&mut self) -> Result<QueryNode, ParseError> {
        let mut alts = vec![self.parse_and()?];
        while matches!(self.peek().map(|t| &t.kind), Some(TokKind::Or)) {
            self.bump();
            alts.push(self.parse_and()?);
        }
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            QueryNode::Or(alts)
        })
    }

    fn parse_and(&mut self) -> Result<QueryNode, ParseError> {
        let mut conj = vec![self.parse_unary()?];
        loop {
            match self.peek().map(|t| &t.kind) {
                Some(TokKind::And) => {
                    self.bump();
                    conj.push(self.parse_unary()?);
                }
                Some(TokKind::Or) | Some(TokKind::RParen) | None => break,
                _ => {
                    // Implicit AND between adjacent atoms.
                    conj.push(self.parse_unary()?);
                }
            }
        }
        Ok(if conj.len() == 1 {
            conj.pop().unwrap()
        } else {
            QueryNode::And(conj)
        })
    }

    fn parse_unary(&mut self) -> Result<QueryNode, ParseError> {
        match self.peek().map(|t| &t.kind) {
            Some(TokKind::Bang) | Some(TokKind::Not) => {
                let pos = self.peek().map_or(0, |t| t.byte_pos);
                self.bump();
                self.enter(pos)?;
                let inner = self.parse_unary();
                self.depth -= 1;
                Ok(QueryNode::Not(Box::new(inner?)))
            }
            _ => self.parse_atom(),
        }
    }

    fn parse_atom(&mut self) -> Result<QueryNode, ParseError> {
        let tok = self.peek().ok_or(ParseError::UnexpectedEof {
            pos: self
                .tokens
                .last()
                .map(|t| t.byte_pos + t.lexeme.len())
                .unwrap_or(0),
        })?;
        match tok.kind {
            TokKind::LParen => {
                let pos = tok.byte_pos;
                self.bump();
                if matches!(self.peek().map(|t| &t.kind), Some(TokKind::RParen)) {
                    self.bump();
                    return Ok(QueryNode::True);
                }
                self.enter(pos)?;
                let inner = self.parse_or();
                self.depth -= 1;
                let inner = inner?;
                match self.peek().map(|t| &t.kind) {
                    Some(TokKind::RParen) => {
                        self.bump();
                        Ok(inner)
                    }
                    _ => Err(ParseError::UnbalancedParens { pos }),
                }
            }
            TokKind::RParen => Err(ParseError::UnbalancedParens { pos: tok.byte_pos }),
            TokKind::And | TokKind::Or | TokKind::Not | TokKind::Bang => {
                Err(ParseError::UnexpectedToken {
                    pos: tok.byte_pos,
                    token: tok.lexeme.clone(),
                })
            }
            TokKind::Quoted => {
                let lex = tok.lexeme.clone();
                self.bump();
                Ok(QueryNode::Text(TextPattern::Literal(lex)))
            }
            TokKind::Word => {
                let lex = tok.lexeme.clone();
                let pos = tok.byte_pos;
                // Lens prefix: `<key>:` followed immediately by `(` —
                // the value half of the `Word` is empty AND the next
                // token is `LParen`. Bare `audio:` / `similar:foo` /
                // `name:foo` keep their existing meanings (quick
                // filter / `Similar` modifier / `child:` alias). Only
                // the `<key>:(...)` form invokes the lens-prefix
                // path. Note that `(` cannot be glued to the word
                // because the tokenizer breaks the run on `(`, so the
                // emitted lex is exactly `"<key>:"`.
                if let Some(lens_kind) = lens_kind_for_prefix_word(&lex)
                    && matches!(
                        self.tokens.get(self.pos + 1).map(|t| &t.kind),
                        Some(TokKind::LParen)
                    )
                {
                    // Strict-everything: voidtools' Everything has no
                    // lens-prefix concept; reject every kind except
                    // `name:(...)` (which acts like a no-op alias of
                    // `child:` for users who type the lens-prefix
                    // form). `audio:(...)`, `content:(...)`,
                    // `similar:(...)` are Freally-only.
                    if self.opts.strict_everything && !matches!(lens_kind, LensKind::Name) {
                        return Err(ParseError::StrictEverythingViolation {
                            pos,
                            token: format!("{}:(", lens_kind.as_str()),
                            reason: format!(
                                "lens prefix `{}:` not in voidtools' Everything",
                                lens_kind.as_str()
                            ),
                        });
                    }
                    self.bump(); // consume the `<key>:` Word
                    let lparen_pos = self.peek().map(|t| t.byte_pos).unwrap_or(pos);
                    self.bump(); // consume `(`
                    if matches!(self.peek().map(|t| &t.kind), Some(TokKind::RParen)) {
                        // Empty lens-scope `key:()` collapses to True.
                        // No predicates; the lens is purely
                        // informational. Phase 11 may surface it as
                        // a no-op section header.
                        self.bump();
                        return Ok(QueryNode::Lens {
                            kind: lens_kind,
                            inner: Box::new(QueryNode::True),
                        });
                    }
                    let inner = self.parse_or()?;
                    match self.peek().map(|t| &t.kind) {
                        Some(TokKind::RParen) => {
                            self.bump();
                            return Ok(QueryNode::Lens {
                                kind: lens_kind,
                                inner: Box::new(inner),
                            });
                        }
                        _ => return Err(ParseError::UnbalancedParens { pos: lparen_pos }),
                    }
                }
                self.bump();
                classify_word(&lex, pos, self.opts)
            }
        }
    }
}

/// Recognise a lens-prefix Word token of the shape `<key>:` (value
/// empty). Returns `Some(LensKind)` for `name:` / `audio:` /
/// `content:` / `similar:`; `None` otherwise.
fn lens_kind_for_prefix_word(lex: &str) -> Option<LensKind> {
    let colon = lex.find(':')?;
    if colon + 1 != lex.len() {
        return None;
    }
    match lex[..colon].to_ascii_lowercase().as_str() {
        "name" => Some(LensKind::Name),
        "audio" => Some(LensKind::Audio),
        "content" => Some(LensKind::Content),
        "similar" => Some(LensKind::Similar),
        "property" => Some(LensKind::Property),
        _ => None,
    }
}

fn classify_word(lex: &str, pos: usize, opts: ParseOpts) -> Result<QueryNode, ParseError> {
    if let Some(colon_idx) = lex.find(':') {
        let key = &lex[..colon_idx];
        let val = &lex[colon_idx + 1..];
        // `key:"a value"`: the lexer kept the quotes so the value's spaces
        // survived; the value is what is between them.
        let val = val
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(val);
        let plain_key = !key.is_empty() && key.chars().all(|c| c.is_ascii_alphabetic() || c == '_');
        // Build 9 (TASK-053): a checksum key holds digits, outside the key
        // charset. It is a modifier only with a value that can be that
        // checksum, so every word that read as text before still does
        // (Standing Rule #8: `md5:notes`, `sha1:` alone).
        let checksum_key = freally_index::Algorithm::from_key(key)
            .is_some_and(|algorithm| could_be_checksum(val, algorithm));
        if plain_key || checksum_key || is_hyphenated_modifier(key) || is_anchored_modifier(key) {
            // "regex" is a textual escape into a regex term, not a modifier.
            if key.eq_ignore_ascii_case("regex") {
                let compiled = Regex::new(val).map_err(|e| ParseError::InvalidRegex {
                    regex: val.to_string(),
                    source: e,
                })?;
                return Ok(QueryNode::Text(TextPattern::Regex {
                    raw: val.to_string(),
                    compiled: Arc::new(compiled),
                }));
            }
            // Quick filters look like `audio:` (empty value) or `audio:foo`
            // (the suffix is treated as an extra literal AND).
            if let Ok(qf) = QuickFilter::from_str(key) {
                if val.is_empty() {
                    return Ok(QueryNode::QuickFilter(qf));
                }
                let extra = classify_simple_term(val)?;
                return Ok(QueryNode::And(vec![QueryNode::QuickFilter(qf), extra]));
            }
            return parse_modifier(key, val, pos, opts).map(QueryNode::Modifier);
        }
    }
    classify_simple_term(lex)
}

/// Build 9 (TASK-053): 8 hex digits or more, up to the whole checksum.
fn could_be_checksum(value: &str, algorithm: freally_index::Algorithm) -> bool {
    let v = value.trim();
    (8..=algorithm.hex_len()).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_hexdigit())
}

fn classify_simple_term(lex: &str) -> Result<QueryNode, ParseError> {
    if lex.contains('*') || lex.contains('?') {
        let re = wildcard_to_regex(lex, false)?;
        return Ok(QueryNode::Text(TextPattern::Wildcard {
            raw: lex.to_string(),
            compiled: Arc::new(re),
        }));
    }
    Ok(QueryNode::Text(TextPattern::Literal(lex.to_string())))
}

/// The parser compiles a wildcard as written: case and accents are the
/// match mode's to decide, and `normalize_node` builds it again under them.
/// It always ignored case, so Match Case did nothing for a wildcard
/// (Gemini's review, B-35).
pub(crate) fn wildcard_to_regex(pat: &str, ignore_case: bool) -> Result<Regex, ParseError> {
    let mut re = String::with_capacity(pat.len() * 2);
    for c in pat.chars() {
        match c {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            // Wildcards anchor unspecified — Everything matches `*foo*`
            // semantics by default. Users who want strict anchors use
            // `regex:`. We don't anchor here so wildcard literals inside
            // longer names match the way Everything users expect.
            // Escaped the regex engine's way: a backslash before every
            // character that was not an ASCII letter or digit made `\é`
            // and `\日`, which it refuses, so `*café*` was a parse error
            // (Gemini's review, B-33).
            c => re.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))),
        }
    }
    regex::RegexBuilder::new(&re)
        .case_insensitive(ignore_case)
        .build()
        .map_err(|e| ParseError::InvalidWildcard {
            pattern: pat.to_string(),
            message: e.to_string(),
        })
}

/// Modifier keys that contain a `-`. The general key charset is
/// `[A-Za-z_]+` on purpose: widening it to `-` wholesale would turn a
/// literal term like `re-name:v2` into an `UnknownModifier` parse error,
/// which Standing Rule #8 forbids. These specific keys opt in instead,
/// so everything else with a hyphen still classifies as text.
const HYPHENATED_MODIFIERS: &[&str] =
    &["child-count", "descendant-count", "name-dupe", "size-dupe"];

pub(crate) fn is_hyphenated_modifier(key: &str) -> bool {
    HYPHENATED_MODIFIERS
        .iter()
        .any(|k| key.eq_ignore_ascii_case(k))
        // SRC-N01 keys opt in the same way, from the registry rather
        // than from a second hand-maintained list: `aspect-ratio:`,
        // `binary-type:`, `camera-make:` and thirty more. The rule is
        // unchanged — a hyphenated word is a modifier only if something
        // claims it, so `re-name:v2` is still a literal term.
        || freally_properties::registry::by_modifier_key(key).is_some()
}

/// SRC-M23 anchored-match keys, opting in the same way the hyphenated
/// ones do rather than widening the general key charset.
///
/// `^` and `$` were chosen because neither is legal in a Windows
/// filename and `:` is illegal on every supported platform, so
/// `name^:` cannot collide with a real name the way a hyphen could.
const ANCHORED_MODIFIERS: &[&str] = &["name^", "name$"];

pub(crate) fn is_anchored_modifier(key: &str) -> bool {
    ANCHORED_MODIFIERS
        .iter()
        .any(|k| key.eq_ignore_ascii_case(k))
}

/// Modifiers voidtools' Everything does not have, which
/// `--strict-everything` therefore rejects.
///
/// One function rather than the two hand-synced `matches!` lists this
/// used to be — the parser's copy and `report.rs`'s copy had already
/// drifted (`volume` was in one and not the other), so a strict-mode
/// query using `volume:` was rejected by the parser while the report the
/// search bar renders from said it was fine.
pub(crate) fn is_freally_only_modifier(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    // SRC-N01: the whole property lens is Freally-only. voidtools'
    // Everything has `width:` and `height:`, but not this registry, and
    // a strict-mode user asking for Everything compatibility is asking
    // for Everything's answers.
    if lower == "property" || lower == "prop" {
        return true;
    }
    if freally_properties::registry::by_modifier_key(&lower).is_some() {
        return true;
    }
    matches!(
        lower.as_str(),
        "similar"
            | "lufs"
            | "codec"
            | "length"
            | "duration"
            | "rate"
            | "samplerate"
            | "silence"
            | "dr"
            | "peak"
            | "channels"
            | "volume"
            // Build 8: what a person gave their files.
            | "tag"
            | "note"
            | "collection"
            // Build 9 (TASK-051, 053).
            | "snapshot"
            | "sha256"
            | "sha1"
            | "md5"
            | "crc32"
            // SRC-M23 — anchored matching.
            | "name^"
            | "name$"
    )
}

fn parse_modifier(
    key: &str,
    value: &str,
    pos: usize,
    opts: ParseOpts,
) -> Result<ModifierPredicate, ParseError> {
    let key_lower = key.to_ascii_lowercase();
    // Strict-everything: reject Freally-only modifiers up-front so
    // we don't even allocate the audio/similarity AST nodes for the
    // ones that wouldn't ship to a voidtools-pure user.
    if opts.strict_everything {
        let freally_only = is_freally_only_modifier(&key_lower);
        if freally_only {
            return Err(ParseError::StrictEverythingViolation {
                pos,
                token: format!("{key}:"),
                reason: format!("modifier `{key_lower}:` not in voidtools' Everything"),
            });
        }
    }
    let kind = match key_lower.as_str() {
        "size" => parse_size(value, key)?,
        "date" | "dm" | "dc" | "da" => parse_date(value, key)?,
        "ext" => parse_ext(value),
        "attrib" | "attr" | "attributes" => parse_attrib(value, key)?,
        "path" => ModifierKind::Path(value.to_string()),
        // SRC-M14. Empty is rejected rather than silently matching
        // everything: `volume:` with nothing after it is a half-typed
        // query, and answering it with the whole index hides the typo.
        "volume" => {
            if value.trim().is_empty() {
                return Err(ParseError::InvalidModifierValue {
                    name: key.to_string(),
                    value: value.to_string(),
                    reason: "volume: requires a catalog name or volume id".into(),
                });
            }
            ModifierKind::Volume(value.to_string())
        }
        "parent" | "folder" => ModifierKind::Parent(value.to_string()),
        // Build 8. Empty is refused for the reason `volume:` is: a
        // half-typed search, which answered with every file would hide it.
        "tag" | "note" | "collection" | "snapshot" => {
            if value.trim().is_empty() {
                return Err(ParseError::InvalidModifierValue {
                    name: key.to_string(),
                    value: value.to_string(),
                    reason: format!("{key_lower}: requires something to look for"),
                });
            }
            let value = value.trim().to_string();
            match key_lower.as_str() {
                "tag" => ModifierKind::Tag(value),
                "note" => ModifierKind::Note(value),
                "snapshot" => ModifierKind::Snapshot(value),
                _ => ModifierKind::Collection(value),
            }
        }
        "child" | "name" => ModifierKind::Child(value.to_string()),
        // SRC-M23. Empty is rejected for the same reason `volume:` is:
        // `name^:` with nothing after it is a half-typed query, and
        // answering it with every row hides the typo.
        "name^" | "name$" => {
            if value.is_empty() {
                return Err(ParseError::InvalidModifierValue {
                    name: key.to_string(),
                    value: value.to_string(),
                    reason: format!("{key_lower}: requires text to anchor on"),
                });
            }
            if key_lower == "name^" {
                ModifierKind::NamePrefix(value.to_string())
            } else {
                ModifierKind::NameSuffix(value.to_string())
            }
        }
        "similar" => {
            if value.is_empty() {
                return Err(ParseError::InvalidModifierValue {
                    name: key.to_string(),
                    value: value.to_string(),
                    reason: "similar: requires a non-empty needle".into(),
                });
            }
            ModifierKind::Similar(value.to_string())
        }
        // Phase-9 audio modifiers — promoted out of `Reserved` and
        // routed through `ModifierKind::Audio`. Each parses-and-
        // validates here (an invalid value surfaces
        // `InvalidModifierValue` rather than the Reserved silent
        // accept) so the search bar can show a typed parse error
        // before query.parse is even sent to the daemon. `duration`
        // is the voidtools-Everything alias of `length`; `samplerate`
        // is the long form of `rate`.
        "lufs" => ModifierKind::Audio(parse_audio_lufs(value, key)?),
        "codec" => ModifierKind::Audio(parse_audio_codec(value, key)?),
        "length" | "duration" => ModifierKind::Audio(parse_audio_length(value, key)?),
        "rate" | "samplerate" => ModifierKind::Audio(parse_audio_rate(value, key)?),
        "silence" => ModifierKind::Audio(parse_audio_silence(value, key)?),
        "dr" => ModifierKind::Audio(parse_audio_dr(value, key)?),
        // Build 6, TASK-036A: what the audio lens already measures.
        "peak" => ModifierKind::Audio(parse_audio_peak(value, key)?),
        "channels" => ModifierKind::Audio(parse_audio_channels(value, key)?),
        // SRC-M08 emptiness family. `empty:` is Everything-compatible,
        // so it stays legal under `strict_everything`.
        "empty" => ModifierKind::Empty(parse_empty_kind(value, key)?),
        "child-count" | "childcount" => {
            let (op, count) = parse_count(value, key)?;
            ModifierKind::ChildCount { op, count }
        }
        "descendant-count" | "descendantcount" => {
            let (op, count) = parse_count(value, key)?;
            ModifierKind::DescendantCount { op, count }
        }
        // Build 9 (TASK-053): a checksum a person was given, from its first
        // eight hex digits or more (`classify_word` reads it as one only then).
        "sha256" | "sha1" | "md5" | "crc32" => ModifierKind::Checksum {
            algorithm: freally_index::Algorithm::from_key(&key_lower)
                .expect("the arm names only known algorithms"),
            prefix: value.trim().to_ascii_lowercase(),
        },
        // SRC-M07 duplicate family — promoted out of `Reserved`.
        "dupe" => {
            let dupe = parse_dupe_key(value, key)?;
            // SRC-N22: Everything compares names, sizes and dates, never bytes.
            if opts.strict_everything && dupe == DupeKey::Content {
                return Err(ParseError::StrictEverythingViolation {
                    pos,
                    token: format!("{key}:{value}"),
                    reason: "`dupe:content` compares bytes, which voidtools' Everything does not"
                        .into(),
                });
            }
            ModifierKind::Dupe(dupe)
        }
        // These name their key in the modifier itself, so a value would
        // be a second, contradictory answer. `name-dupe:size` is a
        // plausible slip for `dupe:size`; silently meaning "name" would
        // be worse than saying so.
        "name-dupe" | "namedupe" => {
            ModifierKind::Dupe(reject_dupe_value(value, key, DupeKey::Name)?)
        }
        "size-dupe" | "sizedupe" => {
            ModifierKind::Dupe(reject_dupe_value(value, key, DupeKey::Size)?)
        }
        // Reserved for future lenses (Phase 8 content; Phase 10+
        // strict-Everything additions) AND voidtools-Everything
        // muscle-memory tokens that don't have a semantic mapping yet
        // (`wfn:` / `wholefilename:` / `case:` / `count:` /
        // `nodiacritics:`). Standing Rule #8: every query that
        // *parses* today must keep parsing through Phase 14 — so we
        // accept them here and let `validate_supported` route the
        // unimplemented ones to a typed
        // `QueryError::UnsupportedModifier` rather than silent
        // mismatch. Phase 11 surfaces these as a UI hint.
        "content" | "type" | "lang" | "wfn" | "wholefilename" | "case" | "count"
        | "nodiacritics" => ModifierKind::Reserved {
            name: key_lower,
            value: value.to_string(),
        },
        // SRC-N01. The generic escape hatch, and the only way to reach
        // a property whose key an older modifier already owns:
        // `property:duration>60`.
        "property" | "prop" => ModifierKind::Property(parse_property_namespace(value, key)?),
        _ => {
            // SRC-N01. Every registry key is a modifier of its own —
            // `width:>1920`, `author:lovelace`, `binary-type:arm64`.
            // Last, so a property can never shadow a modifier that
            // shipped before it.
            if let Some(spec) = freally_properties::registry::by_modifier_key(&key_lower) {
                ModifierKind::Property(parse_property_value(spec, value, key)?)
            } else {
                return Err(ParseError::UnknownModifier {
                    pos,
                    name: key.to_string(),
                });
            }
        }
    };
    Ok(ModifierPredicate { kind })
}

/// SRC-N01 — `property:<key>`, `property:<key><op><value>`.
///
/// The generic form exists for two reasons: it is the only spelling
/// that reaches a shadowed key (`property:duration>60`, where bare
/// `duration:` has meant the audio lens since Phase 9), and it is what
/// a generated completion can offer for a registry that grows.
fn parse_property_namespace(value: &str, key: &str) -> Result<PropertyPredicate, ParseError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "property: requires a property name (try `property:width>1920`)".into(),
        });
    }
    // Split at the first comparator. A key is letters and hyphens, so
    // the first `<`, `>` or `=` is unambiguously the operator.
    let split = value.find(['<', '>', '=']).unwrap_or(value.len());
    let (name, rest) = value.split_at(split);
    let name = name.trim();
    let Some(spec) = freally_properties::registry::by_key(name) else {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: format!("no property named `{name}`"),
        });
    };
    if rest.is_empty() {
        // `property:width` — does this file have a width at all.
        return Ok(PropertyPredicate {
            id: spec.id,
            test: PropertyTest::Present,
        });
    }
    parse_property_value(spec, rest, name)
}

/// Parse a value against the shape the registry says the property has.
fn parse_property_value(
    spec: &freally_properties::PropertySpec,
    value: &str,
    key: &str,
) -> Result<PropertyPredicate, ParseError> {
    use freally_properties::ValueKind;

    let invalid = |reason: &str| ParseError::InvalidModifierValue {
        name: key.to_string(),
        value: value.to_string(),
        reason: reason.to_string(),
    };
    let value = value.trim();

    let test = match spec.kind {
        ValueKind::Int | ValueKind::Float => {
            let (op, body) = split_op(value);
            let body = body.trim();
            if body.is_empty() {
                return Err(invalid("expected a number (try `width:>1920`)"));
            }
            let parsed: f64 = body
                .parse()
                .map_err(|_| invalid("expected a number (try `width:>1920`)"))?;
            if !parsed.is_finite() {
                return Err(invalid("expected a finite number"));
            }
            PropertyTest::Number { op, value: parsed }
        }
        ValueKind::Text => {
            // The namespace form puts the comparator between key and
            // value â `property:camera-make=canon`. `split_op` is what
            // strips it for numbers, and text needs it too: without
            // this the `=` ended up *inside* the needle, so no text
            // property was reachable through `property:` at all. It
            // failed silently, as zero rows.
            let (op, body) = split_op(value);
            if !matches!(op, SizeOp::Eq) {
                return Err(invalid(
                    "text properties compare with `=` (try `property:camera-make=canon`)",
                ));
            }
            // Semicolon-separated alternatives, exactly as `ext:` and
            // `codec:` already work.
            //
            // `to_lowercase`, not `to_ascii_lowercase`: the haystack is
            // folded with the full-Unicode one at match time, and the
            // two halves have to agree. They did not, so `MÃLLER` kept
            // its `Ã` here, met a `Ã¼` there, and never matched.
            let needles: Vec<String> = body
                .split(';')
                .map(|s| s.trim().to_lowercase())
                .filter(|s| !s.is_empty())
                .collect();
            if needles.is_empty() {
                return Err(invalid("expected text to match"));
            }
            PropertyTest::Text(needles)
        }
        ValueKind::Bool => {
            // Same comparator strip as Text above; `has-alpha=yes`
            // otherwise arrived as the value `=yes` and errored.
            let (op, body) = split_op(value);
            if !matches!(op, SizeOp::Eq) {
                return Err(invalid(
                    "boolean properties compare with `=` (try `property:has-alpha=yes`)",
                ));
            }
            match body.trim().to_ascii_lowercase().as_str() {
                // Bare `flash:` means "yes". Nobody writes `flash:yes`
                // twice before noticing the shorter spelling works.
                "" | "yes" | "y" | "true" | "1" | "on" => PropertyTest::Bool(true),
                "no" | "n" | "false" | "0" | "off" => PropertyTest::Bool(false),
                _ => return Err(invalid("expected yes / no (or true / false, 1 / 0)")),
            }
        }
        ValueKind::Date => PropertyTest::Date(parse_date_bound(value, key)?),
    };
    Ok(PropertyPredicate { id: spec.id, test })
}

/// `empty:` / `empty:file` / `empty:folder` / `empty:roots`.
fn parse_empty_kind(value: &str, key: &str) -> Result<EmptyKind, ParseError> {
    match value.to_ascii_lowercase().as_str() {
        "" => Ok(EmptyKind::Any),
        "file" | "files" => Ok(EmptyKind::File),
        "folder" | "folders" | "dir" | "dirs" => Ok(EmptyKind::Folder),
        "root" | "roots" => Ok(EmptyKind::Roots),
        _ => Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected one of: file, folder, roots (or bare `empty:`)".into(),
        }),
    }
}

/// `name-dupe:` / `size-dupe:` take no value — the key is in the name.
fn reject_dupe_value(value: &str, key: &str, implied: DupeKey) -> Result<DupeKey, ParseError> {
    if value.is_empty() {
        return Ok(implied);
    }
    Err(ParseError::InvalidModifierValue {
        name: key.to_string(),
        value: value.to_string(),
        reason: format!("`{key}:` takes no value — did you mean `dupe:{value}`?"),
    })
}

/// `dupe:` value form. Bare `dupe:` is name+size, matching Everything's
/// Find Duplicates default.
fn parse_dupe_key(value: &str, key: &str) -> Result<DupeKey, ParseError> {
    match value.to_ascii_lowercase().as_str() {
        "" | "name-size" | "namesize" => Ok(DupeKey::NameSize),
        "name" => Ok(DupeKey::Name),
        "size" => Ok(DupeKey::Size),
        "content" => Ok(DupeKey::Content),
        _ => Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected one of: name, size, name-size, content (or bare `dupe:`)".into(),
        }),
    }
}

/// `child-count:` / `descendant-count:` — a comparator plus a plain
/// count. No size suffixes: `child-count:5k` means nothing.
fn parse_count(value: &str, key: &str) -> Result<(SizeOp, u64), ParseError> {
    let (op, rest) = split_comparator(value);
    let n: u64 = rest.parse().map_err(|_| ParseError::InvalidModifierValue {
        name: key.to_string(),
        value: value.to_string(),
        reason: "expected a whole number, optionally prefixed with >, >=, <, <= or =".into(),
    })?;
    Ok((op, n))
}

/// Peel a leading comparator off a modifier value. Absent comparator
/// means equality, matching `size:42`.
fn split_comparator(value: &str) -> (SizeOp, &str) {
    if let Some(rest) = value.strip_prefix(">=") {
        (SizeOp::Ge, rest)
    } else if let Some(rest) = value.strip_prefix("<=") {
        (SizeOp::Le, rest)
    } else if let Some(rest) = value.strip_prefix('>') {
        (SizeOp::Gt, rest)
    } else if let Some(rest) = value.strip_prefix('<') {
        (SizeOp::Lt, rest)
    } else if let Some(rest) = value.strip_prefix('=') {
        (SizeOp::Eq, rest)
    } else {
        (SizeOp::Eq, value)
    }
}

fn parse_size(value: &str, key: &str) -> Result<ModifierKind, ParseError> {
    let mut chars = value.chars().peekable();
    let op = match chars.peek() {
        Some('>') => {
            chars.next();
            if matches!(chars.peek(), Some('=')) {
                chars.next();
                SizeOp::Ge
            } else {
                SizeOp::Gt
            }
        }
        Some('<') => {
            chars.next();
            if matches!(chars.peek(), Some('=')) {
                chars.next();
                SizeOp::Le
            } else {
                SizeOp::Lt
            }
        }
        Some('=') => {
            chars.next();
            SizeOp::Eq
        }
        _ => SizeOp::Eq,
    };
    let rest: String = chars.collect();
    let (num_str, suffix) = split_number_suffix(&rest);
    if num_str.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "missing number".into(),
        });
    }
    let n: f64 = num_str
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "not a number".into(),
        })?;
    let unit = match suffix.to_ascii_lowercase().as_str() {
        "" | "b" => SizeUnit::Byte,
        "k" | "kb" | "kib" => SizeUnit::Kilo,
        "m" | "mb" | "mib" => SizeUnit::Mega,
        "g" | "gb" | "gib" => SizeUnit::Giga,
        "t" | "tb" | "tib" => SizeUnit::Tera,
        _ => {
            return Err(ParseError::InvalidModifierValue {
                name: key.to_string(),
                value: value.to_string(),
                reason: format!("unknown size unit `{suffix}`"),
            });
        }
    };
    let bytes = (n * unit.multiplier() as f64) as u64;
    Ok(ModifierKind::Size { op, bytes })
}

fn split_number_suffix(s: &str) -> (&str, &str) {
    let mut split = s.len();
    for (i, c) in s.char_indices() {
        if !(c.is_ascii_digit() || c == '.') {
            split = i;
            break;
        }
    }
    s.split_at(split)
}

fn parse_date(value: &str, key: &str) -> Result<ModifierKind, ParseError> {
    Ok(ModifierKind::Date(parse_date_bound(value, key)?))
}

/// The `date:` value grammar, without the `ModifierKind` wrapper.
///
/// SRC-N01's `date-taken:` and `mail-date:` are the same grammar over a
/// different field, and one parser is what keeps `date:lastweek` and
/// `date-taken:lastweek` from drifting apart.
fn parse_date_bound(value: &str, key: &str) -> Result<DateBound, ParseError> {
    let v = value.trim();
    let (op, body) = if let Some(rest) = v.strip_prefix(">=") {
        (SizeOp::Ge, rest)
    } else if let Some(rest) = v.strip_prefix("<=") {
        (SizeOp::Le, rest)
    } else if let Some(rest) = v.strip_prefix('>') {
        (SizeOp::Gt, rest)
    } else if let Some(rest) = v.strip_prefix('<') {
        (SizeOp::Lt, rest)
    } else if let Some(rest) = v.strip_prefix('=') {
        (SizeOp::Eq, rest)
    } else {
        (SizeOp::Eq, v)
    };
    let body_trim = body.trim();
    if let Ok(rd) = parse_relative_date(body_trim) {
        if op != SizeOp::Eq {
            return Err(ParseError::InvalidModifierValue {
                name: key.to_string(),
                value: value.to_string(),
                reason: "comparator not allowed with relative dates".into(),
            });
        }
        return Ok(DateBound::Relative(rd));
    }
    let day = parse_iso_day(body_trim).ok_or_else(|| ParseError::InvalidModifierValue {
        name: key.to_string(),
        value: value.to_string(),
        reason: "expected YYYY-MM-DD or relative (today / yesterday / lastweek / …)".into(),
    })?;
    Ok(DateBound::Day { epoch_day: day, op })
}

fn parse_relative_date(s: &str) -> Result<RelativeDate, ()> {
    match s.to_ascii_lowercase().as_str() {
        "today" => Ok(RelativeDate::Today),
        "yesterday" => Ok(RelativeDate::Yesterday),
        "thisweek" | "this-week" => Ok(RelativeDate::ThisWeek),
        "lastweek" | "last-week" => Ok(RelativeDate::LastWeek),
        "thismonth" | "this-month" => Ok(RelativeDate::ThisMonth),
        "lastmonth" | "last-month" => Ok(RelativeDate::LastMonth),
        "thisyear" | "this-year" => Ok(RelativeDate::ThisYear),
        "lastyear" | "last-year" => Ok(RelativeDate::LastYear),
        _ => Err(()),
    }
}

/// Parse a `YYYY-MM-DD` into a Unix epoch-day (days since 1970-01-01).
/// Pure arithmetic — no date crate needed.
pub(crate) fn parse_iso_day(s: &str) -> Option<i64> {
    if s.len() != 10 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let y: i32 = std::str::from_utf8(&bytes[0..4]).ok()?.parse().ok()?;
    let m: u32 = std::str::from_utf8(&bytes[5..7]).ok()?.parse().ok()?;
    let d: u32 = std::str::from_utf8(&bytes[8..10]).ok()?.parse().ok()?;
    civil_to_epoch_day(y, m, d)
}

/// Howard Hinnant's days-from-civil algorithm. Public-domain in his
/// CC0-licensed write-up; one of the cleanest ways to skip pulling in
/// `chrono`/`time`. Returns days since 1970-01-01 (negative for earlier).
fn civil_to_epoch_day(y: i32, m: u32, d: u32) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Reject days that don't exist in the specified month (Feb 30,
    // Apr 31, etc.). Voidtools rejects these — Standing Rule #8 says
    // we follow.
    if d > days_in_month(y, m) {
        return None;
    }
    let m = m as i32;
    let d = d as i32;
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i64;
    let doy = ((153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1) as i64;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era as i64) * 146097 + doe - 719468)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn is_leap_year(y: i32) -> bool {
    (y.rem_euclid(4) == 0 && y.rem_euclid(100) != 0) || y.rem_euclid(400) == 0
}

pub(crate) fn now_epoch_day() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs.div_euclid(SECS_PER_DAY)
}

/// Resolve a relative-date alias to the half-open day range
/// `[start, end)` (Unix epoch days). Used by both the executor and
/// the parser's diagnostic round-trips.
pub(crate) fn relative_day_range(rd: RelativeDate) -> (i64, i64) {
    let today = now_epoch_day();
    let weekday = epoch_day_weekday(today); // 0 = Monday
    match rd {
        RelativeDate::Today => (today, today + 1),
        RelativeDate::Yesterday => (today - 1, today),
        RelativeDate::ThisWeek => {
            let start = today - weekday as i64;
            (start, start + 7)
        }
        RelativeDate::LastWeek => {
            let start = today - weekday as i64 - 7;
            (start, start + 7)
        }
        RelativeDate::ThisMonth => {
            let (y, m, _) = epoch_day_to_civil(today);
            let start = civil_to_epoch_day(y, m, 1).unwrap_or(today);
            let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
            let end = civil_to_epoch_day(ny, nm, 1).unwrap_or(start + 31);
            (start, end)
        }
        RelativeDate::LastMonth => {
            let (y, m, _) = epoch_day_to_civil(today);
            let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
            let start = civil_to_epoch_day(py, pm, 1).unwrap_or(today - 31);
            let end = civil_to_epoch_day(y, m, 1).unwrap_or(today);
            (start, end)
        }
        RelativeDate::ThisYear => {
            let (y, _, _) = epoch_day_to_civil(today);
            let start = civil_to_epoch_day(y, 1, 1).unwrap_or(today);
            let end = civil_to_epoch_day(y + 1, 1, 1).unwrap_or(start + 366);
            (start, end)
        }
        RelativeDate::LastYear => {
            let (y, _, _) = epoch_day_to_civil(today);
            let start = civil_to_epoch_day(y - 1, 1, 1).unwrap_or(today);
            let end = civil_to_epoch_day(y, 1, 1).unwrap_or(today);
            (start, end)
        }
    }
}

/// Inverse of `civil_to_epoch_day`. Used only by relative-date math
/// so we can keep the algorithm self-contained.
/// Days-since-epoch to (year, month, day), Howard Hinnant's
/// civil-from-days. Public because `freally-ui`'s crash reporter needs
/// the same conversion for its UTC timestamp, and two copies of the
/// trickiest arithmetic in the tree is one too many — this one is
/// exercised by the whole `datemodified:` suite.
pub fn epoch_day_to_civil(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m, d)
}

fn epoch_day_weekday(epoch_day: i64) -> u32 {
    // 1970-01-01 was a Thursday (weekday 3 in Mon-based indexing).
    ((epoch_day + 3).rem_euclid(7)) as u32
}

fn parse_ext(value: &str) -> ModifierKind {
    let exts: Vec<String> = value
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_start_matches('.').to_ascii_lowercase())
        .collect();
    ModifierKind::Ext(exts)
}

/// Split a modifier value's leading comparator (`<`, `<=`, `>`, `>=`,
/// `=`) from its remainder. A bare value (no leading op) defaults to
/// [`SizeOp::Eq`]. Mirrors Phase 5's `parse_size` op extraction so
/// every comparator-bearing modifier reads the same way to a user.
fn split_op(value: &str) -> (SizeOp, &str) {
    if let Some(rest) = value.strip_prefix(">=") {
        (SizeOp::Ge, rest)
    } else if let Some(rest) = value.strip_prefix("<=") {
        (SizeOp::Le, rest)
    } else if let Some(rest) = value.strip_prefix('>') {
        (SizeOp::Gt, rest)
    } else if let Some(rest) = value.strip_prefix('<') {
        (SizeOp::Lt, rest)
    } else if let Some(rest) = value.strip_prefix('=') {
        (SizeOp::Eq, rest)
    } else {
        (SizeOp::Eq, value)
    }
}

fn parse_audio_lufs(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    if value.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "missing LUFS value".into(),
        });
    }
    let (op, rest) = split_op(value);
    let n: f32 = rest
        .trim()
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected a numeric LUFS value (e.g. `lufs:<-14`)".into(),
        })?;
    Ok(AudioPredicate::Lufs { op, lufs: n })
}

/// `peak:>-1`: the measured peak in dBFS, a comparator and a number.
fn parse_audio_peak(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    let (op, rest) = split_op(value);
    let dbfs: f32 = rest
        .trim()
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected a peak in dBFS (e.g. `peak:>-1`)".into(),
        })?;
    Ok(AudioPredicate::Peak { op, dbfs })
}

/// `channels:2`, `channels:>=6`: the channel count, a whole number.
fn parse_audio_channels(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    let (op, rest) = split_op(value);
    let count: u16 = rest
        .trim()
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected a number of channels (e.g. `channels:2`)".into(),
        })?;
    Ok(AudioPredicate::Channels { op, count })
}

fn parse_audio_codec(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    let codecs: Vec<String> = value
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase())
        .collect();
    if codecs.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected at least one codec name (e.g. `codec:flac` or `codec:flac;mp3`)"
                .into(),
        });
    }
    Ok(AudioPredicate::Codec(codecs))
}

fn parse_audio_length(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    if value.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "missing length value".into(),
        });
    }
    let (op, rest) = split_op(value);
    let secs =
        parse_duration_seconds(rest.trim()).ok_or_else(|| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected `<seconds>`, `mm:ss`, or `hh:mm:ss` (e.g. `length:>3:00`)".into(),
        })?;
    Ok(AudioPredicate::Length { op, seconds: secs })
}

fn parse_audio_rate(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    if value.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "missing sample-rate value".into(),
        });
    }
    let (op, rest) = split_op(value);
    let trimmed = rest.trim();
    let (num_str, unit) = split_number_suffix(trimmed);
    let n: f64 = num_str
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected an integer sample rate in Hz (e.g. `rate:48000`)".into(),
        })?;
    let multiplier: f64 = match unit.to_ascii_lowercase().as_str() {
        "" | "hz" => 1.0,
        "k" | "khz" => 1000.0,
        other => {
            return Err(ParseError::InvalidModifierValue {
                name: key.to_string(),
                value: value.to_string(),
                reason: format!("unknown rate unit `{other}`"),
            });
        }
    };
    let hz = (n * multiplier) as u32;
    if hz == 0 {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "sample rate must be > 0 Hz".into(),
        });
    }
    Ok(AudioPredicate::Rate { op, hz })
}

fn parse_audio_silence(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    if value.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "missing silence value".into(),
        });
    }
    let (op, rest) = split_op(value);
    let mut trimmed = rest.trim();
    let mut as_percent = false;
    if let Some(stripped) = trimmed.strip_suffix('%') {
        as_percent = true;
        trimmed = stripped.trim();
    }
    let n: f32 = trimmed
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected `<ratio>` in 0..1 or `<percent>%` (e.g. `silence:>50%`)".into(),
        })?;
    let ratio = if as_percent { n / 100.0 } else { n };
    if !(0.0..=1.0).contains(&ratio) {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "silence ratio must be in [0%, 100%] / [0.0, 1.0]".into(),
        });
    }
    Ok(AudioPredicate::Silence { op, ratio })
}

fn parse_audio_dr(value: &str, key: &str) -> Result<AudioPredicate, ParseError> {
    if value.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "missing dynamic-range value".into(),
        });
    }
    let (op, rest) = split_op(value);
    let n: f32 = rest
        .trim()
        .parse()
        .map_err(|_| ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "expected a numeric LU value (e.g. `dr:>10`)".into(),
        })?;
    if n < 0.0 {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "dynamic range cannot be negative".into(),
        });
    }
    Ok(AudioPredicate::DynamicRange { op, lu: n })
}

/// Parse a duration string into seconds. Accepts:
///   - bare integer / float seconds (`30`, `12.5`)
///   - `mm:ss` (`3:00`)
///   - `hh:mm:ss` (`1:30:00`)
fn parse_duration_seconds(s: &str) -> Option<f32> {
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        1 => parts[0].parse::<f32>().ok(),
        2 => {
            let m: f32 = parts[0].parse().ok()?;
            let sec: f32 = parts[1].parse().ok()?;
            if !(0.0..60.0).contains(&sec) {
                return None;
            }
            Some(m * 60.0 + sec)
        }
        3 => {
            let h: f32 = parts[0].parse().ok()?;
            let m: f32 = parts[1].parse().ok()?;
            let sec: f32 = parts[2].parse().ok()?;
            if !(0.0..60.0).contains(&m) || !(0.0..60.0).contains(&sec) {
                return None;
            }
            Some(h * 3600.0 + m * 60.0 + sec)
        }
        _ => None,
    }
}

fn parse_attrib(value: &str, key: &str) -> Result<ModifierKind, ParseError> {
    let mut flags = Vec::new();
    for c in value.chars() {
        if c.is_ascii_whitespace() {
            continue;
        }
        match AttribFlag::from_letter(c) {
            Some(f) => {
                if !flags.contains(&f) {
                    flags.push(f);
                }
            }
            None => {
                return Err(ParseError::InvalidModifierValue {
                    name: key.to_string(),
                    value: value.to_string(),
                    reason: format!("unknown attrib letter `{c}`"),
                });
            }
        }
    }
    if flags.is_empty() {
        return Err(ParseError::InvalidModifierValue {
            name: key.to_string(),
            value: value.to_string(),
            reason: "no recognised attrib letters".into(),
        });
    }
    Ok(ModifierKind::Attrib(flags))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-25 (Gemini, 2026-12-01): every `(` and `!` was a level of recursion, so
    /// a query (a `freally://` link's included) a few thousand deep overflowed
    /// the stack and aborted the process. Past 64 levels it is refused.
    #[test]
    fn a_query_nested_past_the_limit_is_refused_not_a_crash() {
        // 2 MiB, a spawned thread's default: 5,000 levels overflowed it.
        let refused = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(|| {
                let parens = format!("{}a{}", "(".repeat(5_000), ")".repeat(5_000));
                let bangs = format!("{}a", "!".repeat(5_000));
                [parse(&parens), parse(&bangs)]
                    .iter()
                    .all(|r| matches!(r, Err(ParseError::TooDeep { .. })))
            })
            .unwrap()
            .join()
            .expect("the parser did not overflow its stack");
        assert!(refused);
        assert!(parse(&format!("{}a{}", "(".repeat(50), ")".repeat(50))).is_ok());
    }

    fn pp(s: &str) -> Query {
        parse(s).expect("parse")
    }

    #[test]
    fn empty_query_errors() {
        assert!(matches!(parse("   "), Err(ParseError::Empty)));
    }

    /// Search › Enable Regex (found 2026-11-17 by the app leg: the toggle
    /// moved a checkmark, sent nothing, and the search stayed literal).
    #[test]
    fn enable_regex_reads_the_whole_search_as_one_pattern() {
        let on = ParseOpts {
            regex: true,
            ..ParseOpts::default()
        };
        let raw_of = |q: &Query| match q.root() {
            QueryNode::Text(TextPattern::Regex { raw, .. }) => Some(raw.clone()),
            _ => None,
        };
        let q = parse_with("srcfx-no.es-alpha", on).expect("parse");
        assert_eq!(raw_of(&q).as_deref(), Some("srcfx-no.es-alpha"));
        // A space is part of the pattern, never an AND.
        let q = parse_with("srcfx no.es", on).expect("parse");
        assert_eq!(raw_of(&q).as_deref(), Some("srcfx no.es"));
        // The regex builder's leading `regex:` says the same thing.
        let q = parse_with("regex:^srcfx", on).expect("parse");
        assert_eq!(raw_of(&q).as_deref(), Some("^srcfx"));
        // A pattern that does not compile is the parse's error.
        assert!(matches!(
            parse_with("srcfx(", on),
            Err(ParseError::InvalidRegex { .. })
        ));
        // Off, the same text is the literal it always was.
        assert_eq!(raw_of(&pp("srcfx-no.es-alpha")), None);
    }

    /// The kinds (Filters toolbar, sidebar, Search menu) are read on their
    /// own and ANDed onto the search (found 2026-11-17: glued into the
    /// source, Enable Regex read `(picture: OR attrib:D) term` as one
    /// pattern, and the empty search's `*` failed to compile, a silent "no
    /// matches").
    #[test]
    fn the_kinds_are_read_apart_from_the_search() {
        let on = ParseOpts {
            regex: true,
            ..ParseOpts::default()
        };
        // Regex reads the term alone; the kinds stay a quick filter.
        let q = parse_with_filter("srcfx-.*-photo", "picture:", on).expect("parse");
        match q.root() {
            QueryNode::And(parts) => {
                assert!(matches!(parts[0], QueryNode::QuickFilter(_)));
                assert!(matches!(
                    parts[1],
                    QueryNode::Text(TextPattern::Regex { .. })
                ));
            }
            other => panic!("expected kinds AND search, got {other:?}"),
        }
        // No term: the kinds alone.
        let q = parse_with_filter("  ", "picture:", on).expect("parse");
        assert!(matches!(q.root(), QueryNode::QuickFilter(_)));
        // No kinds: the search alone, as `parse_with` reads it.
        let q = parse_with_filter("srcfx", "", ParseOpts::default()).expect("parse");
        assert!(matches!(q.root(), QueryNode::Text(TextPattern::Literal(_))));
        // Neither is the empty query it always was.
        assert!(matches!(
            parse_with_filter("", "", on),
            Err(ParseError::Empty)
        ));
    }

    #[test]
    fn literal_term() {
        let q = pp("report");
        match q.root() {
            QueryNode::Text(TextPattern::Literal(l)) => assert_eq!(l, "report"),
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn quoted_preserves_whitespace() {
        let q = pp("\"final draft.docx\"");
        match q.root() {
            QueryNode::Text(TextPattern::Literal(l)) => assert_eq!(l, "final draft.docx"),
            n => panic!("unexpected: {n:?}"),
        }
    }

    /// Build 6 (found by TASK-034's over-the-wire test): a modifier's value
    /// in quotes keeps its spaces, as voidtools' Everything reads
    /// `path:"C:\Program Files"`. The lexer split it at the space, so the
    /// value kept a stray quote and matched nothing.
    #[test]
    fn a_quoted_modifier_value_keeps_its_spaces() {
        match pp(r#"path:"C:\Program Files""#).root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Path(p) => assert_eq!(p, r"C:\Program Files"),
                k => panic!("unexpected: {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
        match pp(r#"title:"note g" ext:mp3"#).root() {
            QueryNode::And(parts) => {
                assert_eq!(parts.len(), 2, "{parts:?}");
                match &parts[0] {
                    QueryNode::Modifier(m) => match &m.kind {
                        ModifierKind::Property(p) => {
                            assert!(format!("{p:?}").contains("\"note g\""), "{p:?}")
                        }
                        k => panic!("unexpected: {k:?}"),
                    },
                    n => panic!("unexpected: {n:?}"),
                }
            }
            n => panic!("unexpected: {n:?}"),
        }
        // An unclosed quote is a half-typed query, said as one.
        assert!(parse(r#"path:"C:\Program"#).is_err());
    }

    #[test]
    fn wildcard_compiles() {
        let q = pp("*.txt");
        match q.root() {
            QueryNode::Text(TextPattern::Wildcard { raw, compiled }) => {
                assert_eq!(raw, "*.txt");
                assert!(compiled.is_match("hello.txt"));
                assert!(!compiled.is_match("foo.md"));
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn regex_term() {
        let q = pp("regex:^report-\\d+$");
        match q.root() {
            QueryNode::Text(TextPattern::Regex { raw, compiled }) => {
                assert_eq!(raw, "^report-\\d+$");
                assert!(compiled.is_match("report-42"));
                assert!(!compiled.is_match("xreport-42"));
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn implicit_and() {
        let q = pp("report draft");
        match q.root() {
            QueryNode::And(parts) => assert_eq!(parts.len(), 2),
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn explicit_or_lower_precedence() {
        let q = pp("a b OR c");
        match q.root() {
            QueryNode::Or(alts) => {
                assert_eq!(alts.len(), 2);
                assert!(matches!(&alts[0], QueryNode::And(_)));
                assert!(matches!(&alts[1], QueryNode::Text(_)));
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    /// Build 12 (TASK-066's parity test, Live-To-Do record 103): `|` on its own is OR, as the
    /// documentation's own example says (`(budget | forecast) !draft`) and voidtools' Everything
    /// reads it. It was read as a word, so the example looked for names holding "|" and found
    /// nothing. Glued inside a word it stays part of the word (`regex:^(a|b)` keeps its pattern).
    #[test]
    fn a_bar_on_its_own_is_or() {
        match pp("budget | forecast").root() {
            QueryNode::Or(alts) => assert_eq!(alts.len(), 2),
            n => panic!("unexpected: {n:?}"),
        }
        match pp("(budget | forecast) !draft").root() {
            QueryNode::And(parts) => {
                assert!(matches!(&parts[0], QueryNode::Or(_)), "{parts:?}");
                assert!(matches!(&parts[1], QueryNode::Not(_)), "{parts:?}");
            }
            n => panic!("unexpected: {n:?}"),
        }
        assert!(
            matches!(pp("budget|forecast").root(), QueryNode::Text(_)),
            "glued, it is one word"
        );
    }

    #[test]
    fn bang_prefix_is_not() {
        let q = pp("!draft");
        assert!(matches!(q.root(), QueryNode::Not(_)));
    }

    #[test]
    fn paren_grouping() {
        let q = pp("(a OR b) c");
        match q.root() {
            QueryNode::And(parts) => {
                assert!(matches!(&parts[0], QueryNode::Or(_)));
                assert!(matches!(&parts[1], QueryNode::Text(_)));
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn empty_paren_is_true() {
        let q = pp("()");
        assert!(matches!(q.root(), QueryNode::True));
    }

    #[test]
    fn size_modifier_with_units() {
        let q = pp("size:>100mb");
        match q.root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Size { op, bytes } => {
                    assert_eq!(*op, SizeOp::Gt);
                    assert_eq!(*bytes, 100 * 1024 * 1024);
                }
                k => panic!("unexpected: {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn ext_modifier_semicolon_list() {
        let q = pp("ext:txt;rs;py");
        match q.root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Ext(exts) => assert_eq!(exts, &["txt", "rs", "py"]),
                k => panic!("unexpected: {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn attrib_letters() {
        let q = pp("attrib:HRA");
        match q.root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Attrib(flags) => {
                    assert!(flags.contains(&AttribFlag::Hidden));
                    assert!(flags.contains(&AttribFlag::ReadOnly));
                    assert!(flags.contains(&AttribFlag::Archive));
                }
                k => panic!("unexpected: {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn date_relative() {
        let q = pp("date:lastweek");
        match q.root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Date(DateBound::Relative(RelativeDate::LastWeek)) => {}
                k => panic!("unexpected: {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn date_absolute() {
        let q = pp("date:>2024-01-01");
        match q.root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Date(DateBound::Day { op, .. }) => assert_eq!(*op, SizeOp::Gt),
                k => panic!("unexpected: {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn unknown_modifier_errors() {
        let err = parse("frobnicate:42").unwrap_err();
        assert!(matches!(err, ParseError::UnknownModifier { .. }));
    }

    #[test]
    fn quick_filter_alone() {
        let q = pp("audio:");
        match q.root() {
            QueryNode::QuickFilter(QuickFilter::Audio) => {}
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn quick_filter_with_suffix() {
        let q = pp("audio:beat");
        match q.root() {
            QueryNode::And(parts) => {
                assert!(matches!(
                    &parts[0],
                    QueryNode::QuickFilter(QuickFilter::Audio)
                ));
                match &parts[1] {
                    QueryNode::Text(TextPattern::Literal(l)) => assert_eq!(l, "beat"),
                    n => panic!("unexpected: {n:?}"),
                }
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn bang_after_rparen_is_not() {
        // Voidtools-Everything compat: `(a)!b` parses as `(a) AND !b`.
        // Regression gate for the tokenizer's prev-byte-is-boundary
        // check including `)`.
        let q = pp("(a)!b");
        match q.root() {
            QueryNode::And(parts) => {
                assert_eq!(parts.len(), 2);
                match &parts[0] {
                    QueryNode::Text(TextPattern::Literal(l)) => assert_eq!(l, "a"),
                    n => panic!("unexpected: {n:?}"),
                }
                match &parts[1] {
                    QueryNode::Not(_) => {}
                    n => panic!("expected NOT got {n:?}"),
                }
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn invalid_calendar_days_reject() {
        // Feb 30 / Apr 31 / Nov 31 / non-leap Feb 29 must not slip
        // past `parse_iso_day`.
        assert_eq!(parse_iso_day("2024-02-30"), None);
        assert_eq!(parse_iso_day("2024-04-31"), None);
        assert_eq!(parse_iso_day("2023-02-29"), None);
        // Sanity: real calendar days still round-trip.
        assert!(parse_iso_day("2024-02-29").is_some()); // leap
        assert!(parse_iso_day("2024-04-30").is_some());
    }

    #[test]
    fn similar_modifier_parses_with_needle() {
        let q = pp("similar:report-final");
        match q.root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Similar(needle) => assert_eq!(needle, "report-final"),
                k => panic!("expected Similar, got {k:?}"),
            },
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn similar_modifier_requires_needle() {
        // `similar:` with no value is a parse error — there's nothing
        // to compare against. Mirrors Phase 5's modifier-value gating.
        let err = parse("similar:").unwrap_err();
        match err {
            ParseError::InvalidModifierValue { name, .. } => assert_eq!(name, "similar"),
            other => panic!("expected InvalidModifierValue, got {other:?}"),
        }
    }

    #[test]
    fn voidtools_reserved_toggles_parse() {
        // Standing Rule #8: every query that parses today must keep
        // parsing through Phase 14. The `wfn:` / `case:` / `count:`
        // family is Everything muscle-memory; we accept-and-reserve so
        // users typing them get a typed
        // `QueryError::UnsupportedModifier` at execute time, not a
        // parse error.
        //
        // `dupe:` left this list in Build 1 (SRC-M07) the same way the
        // audio modifiers left it in Phase 9: now that it has an
        // executor, its values are validated at parse time — see
        // `dupe_family_parses_every_key`.
        for q in [
            "wfn:foo",
            "wholefilename:foo",
            "case:foo",
            "count:1",
            "type:audio",
        ] {
            let parsed = parse(q).unwrap_or_else(|e| panic!("`{q}` failed: {e}"));
            match parsed.root() {
                QueryNode::Modifier(m) => match &m.kind {
                    ModifierKind::Reserved { .. } => {}
                    k => panic!("`{q}` not Reserved: {k:?}"),
                },
                n => panic!("`{q}` unexpected: {n:?}"),
            }
        }
    }

    // ---- Build 1 (SRC-M07 / SRC-M08) modifier parsing ---------------

    fn modifier_of(q: &str) -> ModifierKind {
        match pp(q).root() {
            QueryNode::Modifier(m) => m.kind.clone(),
            n => panic!("`{q}` unexpected: {n:?}"),
        }
    }

    #[test]
    fn dupe_family_parses_every_key() {
        for (src, want) in [
            ("dupe:", DupeKey::NameSize),
            ("dupe:name-size", DupeKey::NameSize),
            ("dupe:name", DupeKey::Name),
            ("dupe:size", DupeKey::Size),
            ("dupe:content", DupeKey::Content),
            ("dupe:Content", DupeKey::Content),
            ("name-dupe:", DupeKey::Name),
            ("size-dupe:", DupeKey::Size),
        ] {
            match modifier_of(src) {
                ModifierKind::Dupe(k) => assert_eq!(k, want, "`{src}`"),
                k => panic!("`{src}` not Dupe: {k:?}"),
            }
        }
    }

    // SRC-N22: Everything compares names, sizes and dates, never bytes.
    #[test]
    fn dupe_content_is_not_everything_s() {
        let strict = ParseOpts {
            strict_everything: true,
            ..ParseOpts::default()
        };
        assert!(parse_with("dupe:", strict).is_ok());
        match parse_with("dupe:content", strict) {
            Err(ParseError::StrictEverythingViolation { token, .. }) => {
                assert_eq!(token, "dupe:content")
            }
            other => panic!("expected StrictEverythingViolation, got {other:?}"),
        }
    }

    #[test]
    fn dupe_rejects_an_unknown_key() {
        match parse("dupe:foo") {
            Err(ParseError::InvalidModifierValue { name, .. }) => assert_eq!(name, "dupe"),
            other => panic!("expected InvalidModifierValue, got {other:?}"),
        }
    }

    #[test]
    fn empty_parses_every_scope() {
        for (src, want) in [
            ("empty:", EmptyKind::Any),
            ("empty:file", EmptyKind::File),
            ("empty:files", EmptyKind::File),
            ("empty:folder", EmptyKind::Folder),
            ("empty:dirs", EmptyKind::Folder),
            ("empty:roots", EmptyKind::Roots),
        ] {
            match modifier_of(src) {
                ModifierKind::Empty(k) => assert_eq!(k, want, "`{src}`"),
                k => panic!("`{src}` not Empty: {k:?}"),
            }
        }
        assert!(matches!(
            parse("empty:sometimes"),
            Err(ParseError::InvalidModifierValue { .. })
        ));
    }

    #[test]
    fn count_modifiers_take_comparators() {
        for (src, want_op, want_n) in [
            ("child-count:0", SizeOp::Eq, 0u64),
            ("child-count:>3", SizeOp::Gt, 3),
            ("childcount:>=3", SizeOp::Ge, 3),
            ("descendant-count:<10", SizeOp::Lt, 10),
            ("descendantcount:<=10", SizeOp::Le, 10),
        ] {
            match modifier_of(src) {
                ModifierKind::ChildCount { op, count }
                | ModifierKind::DescendantCount { op, count } => {
                    assert_eq!((op, count), (want_op, want_n), "`{src}`");
                }
                k => panic!("`{src}` not a count modifier: {k:?}"),
            }
        }
        assert!(matches!(
            parse("child-count:many"),
            Err(ParseError::InvalidModifierValue { .. })
        ));
    }

    #[test]
    fn hyphenated_terms_that_are_not_modifiers_stay_literal() {
        // Standing Rule #8 guard for the widened key charset: only the
        // four names in `HYPHENATED_MODIFIERS` may take a `-`.
        for q in ["re-name:v2", "x-y:1"] {
            match pp(q).root() {
                QueryNode::Text(_) => {}
                n => panic!("`{q}` should be Text, got {n:?}"),
            }
        }
    }

    // ---- SRC-M23 anchored matching --------------------------------

    #[test]
    fn anchored_name_modifiers_parse() {
        match modifier_of("name^:report") {
            ModifierKind::NamePrefix(n) => assert_eq!(n, "report"),
            k => panic!("name^: not a prefix modifier: {k:?}"),
        }
        match modifier_of("name$:final") {
            ModifierKind::NameSuffix(n) => assert_eq!(n, "final"),
            k => panic!("name$: not a suffix modifier: {k:?}"),
        }
    }

    #[test]
    fn anchored_name_modifiers_reject_an_empty_needle() {
        // `name^:` on its own is a half-typed query; answering it with
        // every row hides the typo.
        for q in ["name^:", "name$:"] {
            assert!(
                matches!(parse(q), Err(ParseError::InvalidModifierValue { .. })),
                "`{q}` should reject an empty needle"
            );
        }
    }

    #[test]
    fn sigil_terms_that_are_not_modifiers_stay_literal() {
        // Standing Rule #8 guard, the same shape as the hyphen one
        // above: `^` and `$` are opted in for exactly two keys, so
        // everything else carrying them is still text. Widening the key
        // charset instead would turn each of these into a hard parse
        // error.
        for q in ["x^2:3", "total$:5", "a^b:c", "cost$:10"] {
            match pp(q).root() {
                QueryNode::Text(_) => {}
                n => panic!("`{q}` should be Text, got {n:?}"),
            }
        }
    }

    #[test]
    fn strict_everything_rejects_anchored_matching() {
        // voidtools' Everything has no anchored-match syntax.
        for q in ["name^:report", "name$:final"] {
            assert!(
                matches!(
                    parse_with(q, ParseOpts::strict()),
                    Err(ParseError::StrictEverythingViolation { .. })
                ),
                "`{q}` should violate strict-everything"
            );
        }
    }

    // ---- Phase 9 audio-modifier parsing ---------------------------

    fn audio_pred(q: &str) -> AudioPredicate {
        match pp(q).root() {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Audio(p) => p.clone(),
                k => panic!("`{q}` not Audio: {k:?}"),
            },
            n => panic!("`{q}` unexpected: {n:?}"),
        }
    }

    #[test]
    fn lufs_modifier_with_comparator() {
        match audio_pred("lufs:<-14") {
            AudioPredicate::Lufs { op, lufs } => {
                assert_eq!(op, SizeOp::Lt);
                assert!((lufs - -14.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("lufs:>=-23") {
            AudioPredicate::Lufs { op, lufs } => {
                assert_eq!(op, SizeOp::Ge);
                assert!((lufs - -23.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn lufs_modifier_empty_errors() {
        let err = parse("lufs:").unwrap_err();
        match err {
            ParseError::InvalidModifierValue { name, .. } => assert_eq!(name, "lufs"),
            other => panic!("expected InvalidModifierValue, got {other:?}"),
        }
    }

    #[test]
    fn codec_modifier_single_and_list() {
        match audio_pred("codec:flac") {
            AudioPredicate::Codec(c) => assert_eq!(c, vec!["flac".to_string()]),
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("codec:flac;mp3;aac") {
            AudioPredicate::Codec(c) => assert_eq!(c, vec!["flac", "mp3", "aac"]),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn codec_modifier_lowercases() {
        match audio_pred("codec:FLAC") {
            AudioPredicate::Codec(c) => assert_eq!(c, vec!["flac".to_string()]),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn length_modifier_seconds_and_mmss() {
        match audio_pred("length:>3:00") {
            AudioPredicate::Length { op, seconds } => {
                assert_eq!(op, SizeOp::Gt);
                assert!((seconds - 180.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("length:1:30:00") {
            AudioPredicate::Length { op, seconds } => {
                assert_eq!(op, SizeOp::Eq);
                assert!((seconds - 5400.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("length:>=42") {
            AudioPredicate::Length { op, seconds } => {
                assert_eq!(op, SizeOp::Ge);
                assert!((seconds - 42.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn length_modifier_rejects_minutes_overflow() {
        // mm:ss with seconds >= 60 is rejected (would otherwise parse
        // ambiguously — is `1:90` 1 minute 90 seconds or 2:30?).
        let err = parse("length:1:90").unwrap_err();
        assert!(matches!(err, ParseError::InvalidModifierValue { .. }));
    }

    /// Build 6, TASK-036A: `peak:` is the audio lens's measured peak in
    /// dBFS; `channels:` its channel count, out of the reserved list.
    #[test]
    fn peak_and_channels_modifiers() {
        match audio_pred("peak:>-1") {
            AudioPredicate::Peak { op, dbfs } => {
                assert_eq!(op, SizeOp::Gt);
                assert!((dbfs - -1.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("channels:2") {
            AudioPredicate::Channels { op, count } => {
                assert_eq!(op, SizeOp::Eq);
                assert_eq!(count, 2);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("channels:>=6") {
            AudioPredicate::Channels { op, count } => assert_eq!((op, count), (SizeOp::Ge, 6)),
            other => panic!("unexpected: {other:?}"),
        }
        assert!(parse("peak:loud").is_err());
        assert!(parse("channels:stereo").is_err());
    }

    #[test]
    fn rate_modifier_with_units() {
        match audio_pred("rate:>=44100") {
            AudioPredicate::Rate { op, hz } => {
                assert_eq!(op, SizeOp::Ge);
                assert_eq!(hz, 44_100);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("rate:48k") {
            AudioPredicate::Rate { hz, .. } => assert_eq!(hz, 48_000),
            other => panic!("unexpected: {other:?}"),
        }
        // `samplerate:` alias parses identically.
        match audio_pred("samplerate:96000") {
            AudioPredicate::Rate { hz, op } => {
                assert_eq!(hz, 96_000);
                assert_eq!(op, SizeOp::Eq);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn rate_modifier_zero_rejects() {
        let err = parse("rate:0").unwrap_err();
        assert!(matches!(err, ParseError::InvalidModifierValue { .. }));
    }

    #[test]
    fn silence_modifier_percent_and_ratio() {
        match audio_pred("silence:>50%") {
            AudioPredicate::Silence { op, ratio } => {
                assert_eq!(op, SizeOp::Gt);
                assert!((ratio - 0.5).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
        match audio_pred("silence:>0.5") {
            AudioPredicate::Silence { op, ratio } => {
                assert_eq!(op, SizeOp::Gt);
                assert!((ratio - 0.5).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn silence_modifier_out_of_range_rejects() {
        for q in ["silence:>150%", "silence:>1.5", "silence:<-10%"] {
            let err = parse(q).unwrap_err();
            assert!(
                matches!(err, ParseError::InvalidModifierValue { .. }),
                "`{q}` should reject"
            );
        }
    }

    #[test]
    fn dr_modifier_basic() {
        match audio_pred("dr:>10") {
            AudioPredicate::DynamicRange { op, lu } => {
                assert_eq!(op, SizeOp::Gt);
                assert!((lu - 10.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn dr_modifier_negative_rejects() {
        let err = parse("dr:>-5").unwrap_err();
        assert!(matches!(err, ParseError::InvalidModifierValue { .. }));
    }

    #[test]
    fn duration_alias_for_length() {
        match audio_pred("duration:30") {
            AudioPredicate::Length { op, seconds } => {
                assert_eq!(op, SizeOp::Eq);
                assert!((seconds - 30.0).abs() < 1e-6);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn audio_modifier_compose_with_filename() {
        // `lufs:<-14 codec:flac length:>3:00` — Phase 9 prompt
        // composes three audio modifiers via implicit-AND. The parser
        // builds an `And` of three Modifier nodes.
        let q = pp("lufs:<-14 codec:flac length:>3:00");
        match q.root() {
            QueryNode::And(parts) => {
                assert_eq!(parts.len(), 3);
                for p in parts {
                    assert!(
                        matches!(p, QueryNode::Modifier(m) if matches!(m.kind, ModifierKind::Audio(_))),
                        "non-audio child in AND: {p:?}"
                    );
                }
            }
            n => panic!("unexpected: {n:?}"),
        }
    }

    #[test]
    fn epoch_round_trip() {
        // 2024-03-04 → 19_786 days since 1970-01-01
        assert_eq!(parse_iso_day("2024-03-04"), Some(19_786));
        let (y, m, d) = epoch_day_to_civil(19_786);
        assert_eq!((y, m, d), (2024, 3, 4));
    }

    #[test]
    fn epoch_negative_dates_round_trip() {
        // 1969-12-31 → -1; the `era` arithmetic must not skip below 1970.
        let day = parse_iso_day("1969-12-31").unwrap();
        assert_eq!(day, -1);
        let (y, m, d) = epoch_day_to_civil(day);
        assert_eq!((y, m, d), (1969, 12, 31));
    }
}
