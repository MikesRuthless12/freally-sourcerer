// Build 7 (TASK-041A): keep one, select the rest. In a duplicate search, Edit › Select Duplicates
// selects every row of each group but the one kept: the oldest (by modification date), the newest,
// or the one with the shortest path, ties by path. And Delete asks first, saying how many and
// naming them (the first five), before anything goes to the Recycle Bin.

import { describe, expect, it } from "vitest";

import { allButOne, deleteNames } from "../../src/lib/clean_up";

const hit = (id: string, path: string, modified_ms: number) => ({ file_id: id, path, modified_ms });

// Two groups, of three and of two.
const hits = [
  hit("a1", "C:/photos/holiday.jpg", 300),
  hit("a2", "C:/backup/2024/holiday (copy).jpg", 100),
  hit("a3", "C:/x/holiday.jpg", 200),
  hit("b1", "C:/notes/b.txt", 5),
  hit("b2", "C:/notes/a.txt", 5)
];
const groups = [
  { start: 0, len: 3 },
  { start: 3, len: 2 }
];

describe("keep one, select the rest", () => {
  it("keeps the oldest", () => {
    // a2 is the oldest; b1 and b2 tie, and a.txt comes first by path.
    expect(allButOne(hits, groups, "oldest").sort()).toEqual(["a1", "a3", "b1"]);
  });
  it("keeps the newest", () => {
    expect(allButOne(hits, groups, "newest").sort()).toEqual(["a2", "a3", "b1"]);
  });
  it("keeps the shortest path", () => {
    expect(allButOne(hits, groups, "shortest").sort()).toEqual(["a1", "a2", "b1"]);
  });
  it("selects nothing where there are no groups", () => {
    expect(allButOne(hits, [], "oldest")).toEqual([]);
  });
});

describe("what Delete asks first", () => {
  it("names the first five, and says there are more", () => {
    const paths = ["a", "b", "c", "d", "e", "f", "g"].map((n) => `C:\\x\\${n}.txt`);
    expect(deleteNames(paths)).toBe("a.txt\nb.txt\nc.txt\nd.txt\ne.txt\n…");
    expect(deleteNames(paths.slice(0, 2).map((p) => p.replaceAll("\\", "/")))).toBe("a.txt\nb.txt");
  });
});
