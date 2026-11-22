// Build 7 (TASK-040): the Similarity lens ("You might mean") asks the indexer for nothing while it
// is switched off (Options › Lenses › Similarity › Enable) or hidden (View › Lenses › Similarity),
// so its work is not done for a section no one sees; otherwise for the smaller of its two caps
// (Options › Results' per-lens limit and the lens's own result cap).

import { describe, expect, it } from "vitest";

import { similarityLimit } from "../../src/lib/similarity";

const on = {
  lens_similarity: { enabled: true, result_cap: 50 },
  lens_visibility: { similarity: true },
  default_lens_result_limits: { similarity: 10 }
};

describe("how many names the Similarity lens asks for", () => {
  it("the smaller cap, while it is on and shown", () => {
    expect(similarityLimit(on)).toBe(10);
    expect(similarityLimit({ ...on, lens_similarity: { enabled: true, result_cap: 4 } })).toBe(4);
  });

  it("none while it is switched off or hidden", () => {
    expect(similarityLimit({ ...on, lens_similarity: { enabled: false, result_cap: 50 } })).toBe(0);
    expect(similarityLimit({ ...on, lens_visibility: { similarity: false } })).toBe(0);
  });
});
