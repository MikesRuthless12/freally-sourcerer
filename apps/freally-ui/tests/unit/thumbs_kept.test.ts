// Gemini's review, B-38 (2026-12-01): with more tiles near the screen than the
// thumbnail store keeps (400), every answer evicted a picture a tile was
// still showing; that tile asked for it again, its answer evicted another,
// and the asking never stopped: a busy CPU and endless IPC while idle.
// Tiles near the screen hold their pictures; only pictures no tile holds go.

import { describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => ({ asked: 0 }));
vi.mock("../../src/lib/ipc/files", () => ({
  thumbnail: vi.fn(async (path: string) => {
    h.asked += 1;
    return `data:${path}`;
  }),
}));

import { THUMBS_KEPT, thumbStore } from "../../src/lib/stores/thumbs.svelte";

async function answered(): Promise<void> {
  for (let i = 0; i < 5; i += 1) await new Promise((r) => setTimeout(r, 0));
}

describe("the thumbnail store, with more tiles near the screen than it keeps", () => {
  it("asks for each picture once, however often the tiles read it", async () => {
    const tiles = Array.from({ length: THUMBS_KEPT + 100 }, (_, i) => `/p/${i}.jpg`);
    const store = thumbStore as unknown as {
      hold?: (path: string, size: number) => () => void;
      get: (path: string, size: number) => string | null;
    };
    for (const path of tiles) store.hold?.(path, 48);
    for (const path of tiles) store.get(path, 48);
    await answered();
    // The tiles read again, as they do when pictures arrive, three times over.
    for (let round = 0; round < 3; round += 1) {
      for (const path of tiles) store.get(path, 48);
      await answered();
    }
    expect(h.asked).toBe(tiles.length);
    expect(tiles.every((path) => store.get(path, 48) === `data:${path}`)).toBe(true);
  });
});
