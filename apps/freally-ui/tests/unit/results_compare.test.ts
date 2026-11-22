// SRC-N22 (Build 7, TASK-039): `dupe:content` reads files for about a second
// and a half a pass, and says how many it has not reached. The app asks
// again until nothing is left, which carries on from the hashes the daemon
// kept. What is pinned here:
//   * it asks again while files are left, saying how far it has got;
//   * what is on screen stays there while it asks again (no flash of an
//     empty list every pass);
//   * a pass that makes no progress ends it: never a search that runs forever;
//   * a new search ends it.

import { describe, expect, it, vi } from "vitest";

type Handler = (e: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, fn: Handler) => {
    handlers.set(name, fn);
    return () => handlers.delete(name);
  }
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import { resultsStore } from "../../src/lib/stores/results.svelte";

function emit(name: string, payload: unknown) {
  handlers.get(name)?.({ payload });
}

const TIMINGS = { filename_ms: 1, content_ms: 0, audio_ms: 0, similarity_ms: 0, total_ms: 1 };

function hit(name: string) {
  return {
    file_id: name,
    lens: "filename",
    name,
    path: `C:\\srcfx\\${name}`,
    ext: "jpg",
    size: 9,
    modified_ms: 0,
    kind: "JPG",
    score: 1,
    attrs: 0,
    volume: "wvol-test"
  };
}

interface Asked {
  source: string;
  comparing: typeof resultsStore.comparing;
  onScreen: number;
}

/** A daemon whose `dupe:content` passes leave `lefts[i]` files of six. */
function daemon(lefts: number[], asked: Asked[]) {
  let n = 0;
  setIpcMock(async (cmd, args) => {
    if (cmd !== "query_run") return null;
    const source = (args as { source: string }).source;
    asked.push({
      source,
      comparing: resultsStore.comparing ? { ...resultsStore.comparing } : null,
      onScreen: resultsStore.batches.flatMap((b) => b.hits).length
    });
    n += 1;
    const handle = `c${n}`;
    const left = source === "dupe:content" ? (lefts[n - 1] ?? 0) : 0;
    queueMicrotask(() => {
      emit("query:batch", { handle, lens: "filename", hits: [hit("a.jpg"), hit("b.jpg")], done: true });
      emit("query:done", {
        handle,
        timings: TIMINGS,
        totals: [{ lens: "filename", matched: 2, truncated: false, to_compare: 6, compare_left: left }]
      });
    });
    return { handle };
  });
}


describe("comparing contents, pass after pass", () => {
  it("asks again while files are left, saying how far it has got", async () => {
    const asked: Asked[] = [];
    daemon([4, 1, 0], asked);
    await resultsStore.run("dupe:content");
    await vi.waitFor(() => expect(asked).toHaveLength(3));
    await vi.waitFor(() => expect(resultsStore.comparing).toBeNull());
    expect(asked.map((a) => a.source)).toEqual(["dupe:content", "dupe:content", "dupe:content"]);
    expect(asked.map((a) => a.comparing)).toEqual([null, { done: 2, total: 6 }, { done: 5, total: 6 }]);
  });

  it("keeps what is on screen while it asks again", async () => {
    const asked: Asked[] = [];
    daemon([3, 0], asked);
    await resultsStore.run("dupe:content");
    await vi.waitFor(() => expect(asked).toHaveLength(2));
    expect(asked[1]!.onScreen).toBe(2);
  });

  it("ends when a pass makes no progress", async () => {
    const asked: Asked[] = [];
    daemon([3, 3, 3, 3], asked);
    await resultsStore.run("dupe:content");
    await vi.waitFor(() => expect(asked).toHaveLength(2));
    await new Promise((r) => setTimeout(r, 20));
    expect(asked).toHaveLength(2);
    expect(resultsStore.comparing).toBeNull();
  });

  it("ends when another search starts", async () => {
    const asked: Asked[] = [];
    daemon([5, 4, 3, 2, 1, 0], asked);
    await resultsStore.run("dupe:content");
    await resultsStore.run("srcfx");
    await new Promise((r) => setTimeout(r, 20));
    expect(asked.map((a) => a.source).slice(-1)).toEqual(["srcfx"]);
    expect(asked.filter((a) => a.source === "dupe:content").length).toBeLessThanOrEqual(2);
    expect(resultsStore.comparing).toBeNull();
  });
});
