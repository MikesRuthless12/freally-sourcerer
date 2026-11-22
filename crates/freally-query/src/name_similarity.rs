//! Build 7 (TASK-040): `similar:` answered from the name index itself.
//!
//! The names worth scoring are the ones that share letters with the
//! needle, which is exactly what the name index's trigram postings
//! hold; each is scored by [`freally_similarity::bigram_jaccard`], the measure a MinHash
//! signature only estimates. Nothing is kept per file: a MinHash
//! signature is 1 KiB a file, a gigabyte in the indexer for a million
//! files, and its 16 bands of 8 rows only ever meet names that are
//! nearly the same (two names a third alike share a band one time in a
//! thousand), so the trigram candidates also find more of what a
//! person means by "something like".

use freally_index::Index;
use freally_similarity::{
    SimilarNames, SimilarityHit, SimilarityOpts, letter_pairs, pairs_jaccard,
};

/// How many names sharing letters with the needle are scored, at most:
/// the most-shared first, so the cap keeps the most promising.
const SCORED_CAP: usize = 4_096;
/// Trigrams a name must share with the needle to be scored at all. Two
/// survives one typo in a short word.
const MIN_SHARED_TRIGRAMS: usize = 2;

/// [`SimilarNames`] over an index's own names.
pub struct NameSimilarity<'a>(pub &'a Index);

impl SimilarNames for NameSimilarity<'_> {
    fn similar(&self, needle_lower: &str, opts: &SimilarityOpts) -> Vec<SimilarityHit> {
        let mut hits = Vec::new();
        let needle = letter_pairs(needle_lower);
        self.0.name_index().for_each_fuzzy_candidate(
            needle_lower,
            MIN_SHARED_TRIGRAMS,
            SCORED_CAP,
            |file_id, name| {
                // SRC-M12 keeps a CJK name as `name<U+0001>reading`.
                let name = String::from_utf8_lossy(freally_index::phonetic::plain_name(name))
                    .to_lowercase();
                let jaccard = pairs_jaccard(&needle, &letter_pairs(&name));
                if jaccard >= opts.jaccard_threshold {
                    hits.push(SimilarityHit { file_id, jaccard });
                }
            },
        );
        hits.sort_by(|a, b| {
            b.jaccard
                .partial_cmp(&a.jaccard)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.file_id.cmp(&b.file_id))
        });
        if opts.candidate_cap > 0 {
            hits.truncate(opts.candidate_cap);
        }
        hits
    }
}
