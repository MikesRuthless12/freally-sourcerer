// Bold the part of a result row that the user actually typed.
//
// Everything does this and it is the difference between reading a result
// list and scanning one: with fifty rows on screen whose names differ by
// three characters, the eye needs telling where the match is.
//
// Distinct from `lib/tokenizer/highlight.ts`, which colours the *query*
// as you type it. This marks the *results* against what was typed.

export interface MatchSegment {
  text: string;
  /** True when this run is part of a term the user typed. */
  hit: boolean;
}

/**
 * Case-insensitive `indexOf` that never moves an index.
 *
 * `toLowerCase()` on a whole string is not length-preserving — `İ`
 * (U+0130) lowercases to two code units — so lowercasing the haystack and
 * searching it would return offsets that do not line up with the original,
 * and the bold run would land on the wrong characters. Comparing one
 * character at a time keeps every index an index into `hay`: a character
 * whose lowercase is two units simply fails the comparison, which costs a
 * missed highlight rather than a mangled one.
 *
 * `needle` must already be lowercased.
 */
function indexOfFold(hay: string, needle: string, from: number): number {
  const n = needle.length;
  if (n === 0 || n > hay.length) return -1;
  outer: for (let i = from; i + n <= hay.length; i++) {
    for (let j = 0; j < n; j++) {
      if (hay[i + j]!.toLowerCase() !== needle[j]) continue outer;
    }
    return i;
  }
  return -1;
}

/**
 * Split `text` into runs, marking the ones matching any of `terms`.
 *
 * Returns a single unmarked segment when nothing matches, so a caller can
 * render the result unconditionally without a separate "no highlight"
 * branch. Overlapping and adjacent matches are merged — searching
 * `report rep` should bold `report` once, not paint one run twice and
 * leave a one-character seam between them.
 */
export function matchSegments(
  text: string,
  terms: readonly string[],
): MatchSegment[] {
  if (!text) return [];
  const needles = terms
    .map((t) => t.toLowerCase())
    .filter((t) => t.length > 0);
  if (needles.length === 0) return [{ text, hit: false }];

  const ranges: Array<[number, number]> = [];
  for (const needle of needles) {
    let at = indexOfFold(text, needle, 0);
    while (at !== -1) {
      ranges.push([at, at + needle.length]);
      // Step by one rather than by the needle length: `aa` in `aaa`
      // occurs twice, and skipping the whole match would miss the second.
      at = indexOfFold(text, needle, at + 1);
    }
  }
  if (ranges.length === 0) return [{ text, hit: false }];

  ranges.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const merged: Array<[number, number]> = [];
  for (const r of ranges) {
    const last = merged[merged.length - 1];
    if (last && r[0] <= last[1]) {
      last[1] = Math.max(last[1], r[1]);
    } else {
      merged.push([r[0], r[1]]);
    }
  }

  const out: MatchSegment[] = [];
  let cursor = 0;
  for (const [start, end] of merged) {
    if (start > cursor) out.push({ text: text.slice(cursor, start), hit: false });
    out.push({ text: text.slice(start, end), hit: true });
    cursor = end;
  }
  if (cursor < text.length) out.push({ text: text.slice(cursor), hit: false });
  return out;
}

/**
 * The terms worth bolding, read off a parse report's tokens.
 *
 * Only `literal` and `quoted` tokens: those are the text the user is
 * looking for. A modifier like `ext:json` is a *filter*, and bolding
 * `json` inside every filename would mark rows for a reason the user did
 * not type. Booleans, parens and lens prefixes are structure, not text.
 *
 * Taking this from the parse report rather than splitting the raw query
 * on spaces is what makes that distinction possible at all — the parser
 * already knows which run of characters is a search term, and a quoted
 * phrase with a space in it stays one term.
 */
export function termsFromTokens(
  tokens: ReadonlyArray<{ kind: { kind: string }; text: string }> | undefined,
): string[] {
  if (!tokens) return [];
  const out: string[] = [];
  for (const tok of tokens) {
    if (tok.kind.kind !== "literal" && tok.kind.kind !== "quoted") continue;
    // A quoted token carries its quotes in `text`; the phrase inside is
    // what appears in a filename.
    const raw = tok.text;
    const term =
      raw.length >= 2 && (raw.startsWith('"') || raw.startsWith("'"))
        ? raw.slice(1, raw.endsWith(raw[0]!) ? -1 : undefined)
        : raw;
    if (term) out.push(term);
  }
  return out;
}
