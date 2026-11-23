// Build 7's app leg (2026-11-22): You might mean lists names like the search, not what it found.
// Counted, exported or selected as results, a search for one file's whole name read "1,000
// results", Export Results wrote the near names into the list, and Select All (then Delete) would
// have sent files nobody searched for to the Recycle Bin. What the search found is every row on
// screen but You might mean's; the arrow keys and Quick Look still walk them all.

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";

import type { LensId, QueryBatch, QueryHit } from "../../src/lib/ipc/types";
import { resultsStore } from "../../src/lib/stores/results.svelte";

function hit(id: string, name: string, lens: LensId): QueryHit {
  return {
    file_id: id,
    lens,
    name,
    path: `/p/${name}`,
    ext: "dat",
    size: 1,
    modified_ms: 0,
    type: "DAT",
    score: 1
  };
}

const batch = (lens: LensId, hits: QueryHit[]): QueryBatch => ({ handle: "h", lens, hits, done: true });
const total = (lens: LensId, matched: number) => ({
  lens,
  matched,
  truncated: false,
  to_compare: 0,
  compare_left: 0
});

describe("what the search found", () => {
  beforeEach(() => {
    resultsStore.batches = [
      batch("filename", [hit("f1", "srcbench-000-000.dat", "filename")]),
      batch("similarity", [
        hit("s1", "srcbench-000-001.dat", "similarity"),
        hit("s2", "srcbench-000-002.dat", "similarity")
      ])
    ];
    resultsStore.totals = [total("filename", 1), total("similarity", 999)];
  });

  it("is every row on screen but You might mean's", () => {
    expect(resultsStore.visibleHits.map((h) => h.file_id)).toEqual(["f1", "s1", "s2"]);
    expect(resultsStore.foundHits.map((h) => h.file_id)).toEqual(["f1"]);
  });

  it("is what the status bar counts, from the daemon's totals or from the rows", () => {
    expect(resultsStore.matchTotal).toEqual({ count: 1, exact: true });
    resultsStore.totals = [];
    expect(resultsStore.matchTotal).toEqual({ count: 1, exact: true });
  });

  it("is what Export Results, Select All and Invert Selection take", () => {
    const bootstrap = readFileSync(resolve("src/lib/bootstrap.ts"), "utf8");
    for (const command of ["file.export_results", "edit.select_all", "edit.invert_selection"]) {
      const at = bootstrap.indexOf(`registry.register("${command}"`);
      expect(at, command).toBeGreaterThan(-1);
      const body = bootstrap.slice(at, bootstrap.indexOf("registry.register(", at + 1));
      expect(body, command).toContain("resultsStore.foundHits");
      expect(body, command).not.toContain("resultsStore.visibleHits");
    }
  });
});
