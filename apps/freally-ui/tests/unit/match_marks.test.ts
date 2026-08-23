import { describe, it, expect } from "vitest";
import { matchSegments, termsFromTokens } from "../../src/lib/util/match_marks";

/** Compact rendering of a segment list: `[hit]` around marked runs. */
const render = (segs: ReturnType<typeof matchSegments>) =>
  segs.map((s) => (s.hit ? `[${s.text}]` : s.text)).join("");

describe("matchSegments", () => {
  it("marks a single match", () => {
    expect(render(matchSegments("report-2024.json", ["report"]))).toBe(
      "[report]-2024.json",
    );
  });

  it("matches regardless of case, and marks the text as it is spelled", () => {
    // The row shows the filename the filesystem has; only the *matching*
    // is case-insensitive, not the display.
    expect(render(matchSegments("REPORT-Final.txt", ["report"]))).toBe(
      "[REPORT]-Final.txt",
    );
  });

  it("marks every occurrence, not just the first", () => {
    expect(render(matchSegments("a-report-report.txt", ["report"]))).toBe(
      "a-[report]-[report].txt",
    );
  });

  it("finds overlapping occurrences", () => {
    // `aa` occurs twice in `aaa`. Advancing by the needle length instead
    // of by one would find only the first.
    expect(render(matchSegments("aaa", ["aa"]))).toBe("[aaa]");
  });

  it("merges overlapping terms into one run rather than a seam", () => {
    // `report` and `rep` overlap. Two ranges, one bold run.
    expect(render(matchSegments("report.txt", ["report", "rep"]))).toBe(
      "[report].txt",
    );
  });

  it("merges adjacent terms", () => {
    expect(render(matchSegments("foobar", ["foo", "bar"]))).toBe("[foobar]");
  });

  it("returns one unmarked segment when nothing matches", () => {
    expect(matchSegments("alpha.txt", ["zzz"])).toEqual([
      { text: "alpha.txt", hit: false },
    ]);
  });

  it("returns one unmarked segment when there are no terms", () => {
    // The common case: a query of only modifiers, or an empty search bar.
    expect(matchSegments("alpha.txt", [])).toEqual([
      { text: "alpha.txt", hit: false },
    ]);
  });

  it("ignores empty terms rather than marking every gap", () => {
    expect(matchSegments("alpha.txt", ["", "  ".trim()])).toEqual([
      { text: "alpha.txt", hit: false },
    ]);
  });

  it("returns nothing for empty text", () => {
    expect(matchSegments("", ["a"])).toEqual([]);
  });

  it("keeps indices aligned when a character's lowercase is longer", () => {
    // `İ` (U+0130) lowercases to two code units. Lowercasing the whole
    // string and searching it would return an offset one past where the
    // character actually is, and the bold run would slide. The worst this
    // may do is miss a highlight; it must never mark the wrong span.
    const text = "İstanbul-report.txt";
    const segs = matchSegments(text, ["report"]);
    expect(segs.map((s) => s.text).join("")).toBe(text);
    const hit = segs.find((s) => s.hit);
    expect(hit?.text).toBe("report");
  });

  it("never loses or duplicates a character", () => {
    for (const terms of [["re"], ["report", "rt"], ["o"], ["z"]]) {
      const text = "quarterly-report-2024.pdf";
      expect(matchSegments(text, terms).map((s) => s.text).join("")).toBe(text);
    }
  });
});

describe("termsFromTokens", () => {
  const tok = (kind: string, text: string, name?: string) => ({
    kind: name ? { kind, name } : { kind },
    text,
  });

  it("takes literals and quoted phrases", () => {
    expect(
      termsFromTokens([tok("literal", "report"), tok("quoted", '"final draft"')]),
    ).toEqual(["report", "final draft"]);
  });

  it("leaves modifiers alone", () => {
    // `ext:json` filters; it is not text the user is looking for inside a
    // name, and bolding `json` in every row would mark them for a reason
    // nobody typed.
    expect(
      termsFromTokens([
        tok("modifier", "ext:json", "ext"),
        tok("literal", "report"),
      ]),
    ).toEqual(["report"]);
  });

  it("leaves structure alone", () => {
    expect(
      termsFromTokens([
        tok("l_paren", "("),
        tok("or", "OR"),
        tok("bang", "!"),
        tok("lens_prefix", "name:"),
        tok("r_paren", ")"),
      ]),
    ).toEqual([]);
  });

  it("survives a missing report", () => {
    expect(termsFromTokens(undefined)).toEqual([]);
  });
});
