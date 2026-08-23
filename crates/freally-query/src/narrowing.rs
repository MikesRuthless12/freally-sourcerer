//! Incremental narrowing — reuse the last keystroke's survivors.
//!
//! Search-as-you-type asks the same question six times to spell one
//! word. `r`, `re`, `rep`, `repo`, `repor`, `report`: six full walks of
//! the trigram postings, each one re-deriving a set the walk before it
//! had already narrowed down. On a five-million-file index that walk is
//! most of the query's cost, and five sixths of it is thrown away.
//!
//! But a longer needle can only ever match fewer names. `report` is a
//! substring of nothing that `repor` did not already match, so the new
//! survivors are a **subset** of the old ones — and the whole query can
//! be answered by re-testing the previous result instead of touching the
//! index at all.
//!
//! That implication is the entire feature, and it is narrower than it
//! first looks. [`Narrowing::take_refinable`] refuses unless all of
//! these hold:
//!
//! * **The index has not changed.** A create or a rename since the
//!   cached run could have produced a name that matches the new needle
//!   and was never in the old survivor set. The mutation generation is
//!   the guard.
//! * **The old set is complete.** A run cut short by the candidate cap
//!   is a sample, not an answer; refining one propagates the missing
//!   rows into every keystroke that follows.
//! * **The match mode is identical.** Both needles are compared after
//!   the same normalization ladder, so a mode change invalidates the
//!   substring relation between them along with everything else.
//! * **Whole Word is off.** It is the one mode where a longer needle can
//!   match a name the shorter one did not: `repo` is not a whole word in
//!   `report.txt`, but `report` is.
//! * **Both queries are a single bare literal.** A wildcard or a regex
//!   grown by one character is not a narrowing of itself, and a modifier
//!   the name pass cannot decide would leave the cached set holding rows
//!   that were never really filtered.
//!
//! Get any of those wrong and nothing errors: the query returns too few
//! files, and the user concludes their file is not indexed.

use crate::opts::MatchMode;

/// One run's survivors, retained so the next keystroke can narrow them.
///
/// Hold one per search session — the daemon keeps one behind its query
/// mutex — and pass it to [`crate::execute_narrowing`]. Empty until the
/// first refinable query runs, and cheap to discard at any time: it is a
/// cache, so dropping it costs a slower keystroke and nothing else.
#[derive(Default)]
pub struct Narrowing {
    state: Option<State>,
}

pub(crate) struct State {
    /// The normalized literal these rows survived.
    pub(crate) needle: String,
    pub(crate) mode: MatchMode,
    pub(crate) generation: u64,
    pub(crate) ids: Vec<u64>,
    /// The survivors' stored name-index keys, packed end to end. Raw
    /// keys, not split names: SRC-M12 appends a CJK name's reading
    /// behind a separator, and a row that survived on its reading has to
    /// be re-tested against the reading too.
    pub(crate) keys: Vec<u8>,
    /// One end offset per key, so key `i` runs from `ends[i - 1]` to
    /// `ends[i]`.
    pub(crate) ends: Vec<u32>,
}

impl State {
    pub(crate) fn key_at(&self, i: usize) -> &[u8] {
        let start = if i == 0 { 0 } else { self.ends[i - 1] as usize };
        &self.keys[start..self.ends[i] as usize]
    }
}

impl Narrowing {
    pub fn new() -> Self {
        Self::default()
    }

    /// Take the cached survivors if `needle` is provably a narrowing of
    /// them under `mode`, at index generation `generation`.
    ///
    /// Taking rather than borrowing: the caller is about to replace the
    /// cache with this run's survivors either way, and moving the buffers
    /// out means the refinement reads and rebuilds without copying. A
    /// caller that takes and then bails leaves the cache empty, which
    /// costs one full walk and can never be wrong.
    pub(crate) fn take_refinable(
        &mut self,
        needle: &str,
        mode: &MatchMode,
        generation: u64,
    ) -> Option<State> {
        let s = self.state.as_ref()?;
        // Every condition here is documented in the module header. The
        // substring test is the load-bearing one: `needle` must require
        // everything the cached needle required, or the cached set is not
        // a superset of this query's answer.
        if s.generation != generation || &s.mode != mode || !needle.contains(&s.needle) {
            return None;
        }
        self.state.take()
    }

    pub(crate) fn store(&mut self, state: State) {
        self.state = Some(state);
    }

    /// Drop the cached survivors. The next query pays a full walk.
    pub fn clear(&mut self) {
        self.state = None;
    }
}
