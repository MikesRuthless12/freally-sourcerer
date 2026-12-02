// Gemini's review, B-43 (2026-12-01): a second search started while the first
// was still registering its event listeners returned at once, and ran its
// query before anything listened: its batches and its done were lost, and
// the results stayed loading.

import { describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => ({ registered: 0 }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => {
    // Registration takes a moment, as it does over the bridge.
    await new Promise((r) => setTimeout(r, 20));
    h.registered += 1;
    return () => {};
  }),
}));

import { resultsStore } from "../../src/lib/stores/results.svelte";

describe("the results store's listeners", () => {
  it("are in place for every caller before any of them goes on", async () => {
    const first = resultsStore.ensureListeners();
    await resultsStore.ensureListeners();
    expect(h.registered).toBe(2);
    await first;
    // Registered once, not once per caller.
    expect(h.registered).toBe(2);
  });
});
