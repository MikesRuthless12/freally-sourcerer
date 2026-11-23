import { describe, it, expect, beforeEach } from "vitest";
import { sortStore } from "../../src/lib/stores/sort.svelte";
import type { QueryHit } from "../../src/lib/ipc/types";

const hits: QueryHit[] = [
  {
    file_id: "a",
    lens: "filename",
    name: "alpha.txt",
    path: "/p/alpha.txt",
    ext: "txt",
    size: 100,
    modified_ms: 3,
    type: "TXT",
    score: 0.5
  },
  {
    file_id: "b",
    lens: "filename",
    name: "beta.txt",
    path: "/p/beta.txt",
    ext: "txt",
    size: 50,
    modified_ms: 1,
    type: "TXT",
    score: 0.9
  },
  {
    file_id: "c",
    lens: "filename",
    name: "gamma.txt",
    path: "/p/gamma.txt",
    ext: "txt",
    size: 200,
    modified_ms: 2,
    type: "TXT",
    score: 0.7
  }
];

describe("sortStore", () => {
  beforeEach(() => {
    sortStore.setField("name");
    sortStore.setOrder("asc");
  });

  it("sorts by name ascending by default", () => {
    expect(sortStore.applied(hits).map((h) => h.file_id)).toEqual(["a", "b", "c"]);
  });
  it("toggling the same field flips order", () => {
    sortStore.toggle("name");
    expect(sortStore.order).toBe("desc");
    expect(sortStore.applied(hits).map((h) => h.file_id)).toEqual(["c", "b", "a"]);
  });
  it("toggling a different field jumps to ascending", () => {
    sortStore.toggle("size");
    expect(sortStore.field).toBe("size");
    expect(sortStore.order).toBe("asc");
    expect(sortStore.applied(hits).map((h) => h.file_id)).toEqual(["b", "a", "c"]);
  });
  it("similarity sorts by score desc", () => {
    sortStore.setField("similarity");
    expect(sortStore.applied(hits).map((h) => h.file_id)).toEqual(["b", "c", "a"]);
  });
});

describe("sorting a property column", () => {
  // SRC-N06. `applied()` multiplies `compare`'s answer by the direction,
  // so a fixed `1` for "this row has no value" meant last ascending and
  // *first* descending — a page of blanks where the largest values
  // should have been, which is the opposite of what the code said it
  // did.
  const mixed: QueryHit[] = [
    { ...hits[0]!, file_id: "big", props: { width: 4000 } },
    { ...hits[1]!, file_id: "small", props: { width: 100 } },
    { ...hits[2]!, file_id: "none" }
  ];

  beforeEach(() => {
    sortStore.setField("prop:width");
    sortStore.setOrder("asc");
  });

  it("sorts by the property value ascending, blanks last", () => {
    expect(sortStore.applied(mixed).map((h) => h.file_id)).toEqual(["small", "big", "none"]);
  });

  it("keeps blanks last when the arrow flips", () => {
    sortStore.setOrder("desc");
    expect(sortStore.applied(mixed).map((h) => h.file_id)).toEqual(["big", "small", "none"]);
  });
});

// Build 10 (TASK-056): View › Sort by sorts by what each choice says. Attributes and Length sorted
// by name before; the choices with nothing to sort by (dates the index does not keep, run counts,
// LUFS) left the menu.
describe("Sort by Attributes and Length", () => {
  const withAttrs = (id: string, name: string, attrs: number, duration?: number): QueryHit => ({
    ...hits[0]!,
    file_id: id,
    name,
    attrs,
    props: duration === undefined ? undefined : { duration }
  });

  beforeEach(() => {
    sortStore.setOrder("asc");
  });

  it("Attributes, by their letters as Explorer spells them", async () => {
    const { attributeLetters } = await import("../../src/lib/util/attributes");
    expect(attributeLetters(0x21)).toBe("RA");
    expect(attributeLetters(0x26)).toBe("HSA");
    expect(attributeLetters(0x10)).toBe("D");
    expect(attributeLetters(undefined)).toBe("");
    sortStore.setField("attributes");
    const sorted = sortStore.applied([
      withAttrs("1", "zeta", 0x20),
      withAttrs("2", "alpha", 0x10),
      withAttrs("3", "mid", 0x22)
    ]);
    expect(sorted.map((h) => h.name)).toEqual(["zeta", "alpha", "mid"]);
  });

  it("Length, by the duration the daemon sends; the rows without one last, either way", () => {
    sortStore.setField("length");
    expect(sortStore.propertyKeys).toEqual(["duration"]);
    const rows = [
      withAttrs("1", "a-long", 0, 300),
      withAttrs("2", "b-none", 0),
      withAttrs("3", "c-short", 0, 2.5)
    ];
    expect(sortStore.applied(rows).map((h) => h.name)).toEqual(["c-short", "a-long", "b-none"]);
    sortStore.setOrder("desc");
    expect(sortStore.applied(rows).map((h) => h.name)).toEqual(["a-long", "c-short", "b-none"]);
  });

  it("only Length asks the search for a property", () => {
    sortStore.setField("name");
    expect(sortStore.propertyKeys).toEqual([]);
  });
});

// Build 11 (TASK-060): Run Count and Date Run sort by the runs the app recorded (`run_history.rs`).
describe("Sort by Run Count and Date Run", () => {
  const at = (id: string, name: string): QueryHit => ({ ...hits[0]!, file_id: id, name, path: `/p/${name}` });
  const rows = [at("1", "a-never"), at("2", "b-thrice"), at("3", "c-once")];

  beforeEach(async () => {
    const { runHistoryStore } = await import("../../src/lib/stores/run_history.svelte");
    runHistoryStore.runs = {
      "/p/b-thrice": { count: 3, last_ms: 1_000 },
      "/p/c-once": { count: 1, last_ms: 2_000 }
    };
    sortStore.setOrder("asc");
  });

  it("Run Count, by the times each was opened from the app; one never opened has run none", () => {
    sortStore.setField("run_count");
    expect(sortStore.applied(rows).map((h) => h.name)).toEqual(["a-never", "c-once", "b-thrice"]);
    sortStore.setOrder("desc");
    expect(sortStore.applied(rows).map((h) => h.name)).toEqual(["b-thrice", "c-once", "a-never"]);
  });

  it("Date Run, by when each last ran; one never opened last, either way", () => {
    sortStore.setField("run_date");
    expect(sortStore.applied(rows).map((h) => h.name)).toEqual(["b-thrice", "c-once", "a-never"]);
    sortStore.setOrder("desc");
    expect(sortStore.applied(rows).map((h) => h.name)).toEqual(["c-once", "b-thrice", "a-never"]);
  });

  it("neither asks the search for a property", () => {
    sortStore.setField("run_count");
    expect(sortStore.propertyKeys).toEqual([]);
  });
});
