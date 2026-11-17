// Build 4 (found by the app leg, 2026-11-16): a search that matched showed
// "No matches". The daemon answers a small index in well under a
// millisecond, so its `query:batch` and `query:done` reach the page before
// `query_run`'s reply names their handle, and the store dropped them as
// strangers. What is pinned here:
//   * notifications that beat the reply are kept and taken once the handle
//     is known;
//   * a superseded search's early notifications never show up under the
//     search that replaced it.

import { beforeEach, describe, expect, it, vi } from "vitest";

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

function hit(name: string) {
  return {
    file_id: name,
    lens: "filename",
    name,
    path: `C:\\srcfx\\${name}`,
    ext: "txt",
    size: 1,
    modified_ms: 0,
    kind: "TXT",
    score: 1,
    attrs: 0,
    volume: "wvol-test"
  };
}

const TIMINGS = { filename_ms: 0.1, content_ms: 0, audio_ms: 0, similarity_ms: 0, total_ms: 0.1 };

/** `query_run` answers `handle`, but only after the daemon's notifications
 *  for it (and anything in `before`) have already been emitted. */
function daemonFasterThanItsReply(before: Array<[string, unknown]> = []) {
  let n = 0;
  setIpcMock(async (cmd) => {
    if (cmd === "query_run") {
      n += 1;
      const handle = `h${n}`;
      for (const [name, payload] of before) emit(name, payload);
      emit("query:batch", { handle, lens: "filename", hits: [hit(`srcfx-${handle}.txt`)], done: true });
      emit("query:done", { handle, timings: TIMINGS, totals: [] });
      return { handle };
    }
    return null;
  });
}

const shown = () => resultsStore.batches.flatMap((b) => b.hits.map((h) => h.name));

describe("results: notifications that beat query_run's reply", () => {
  beforeEach(async () => {
    resultsStore.batches = [];
    resultsStore.running = null;
    await resultsStore.ensureListeners();
  });

  it("keeps the batch and the done that arrived before the handle", async () => {
    daemonFasterThanItsReply();
    await resultsStore.run("srcfx");
    expect(shown()).toEqual(["srcfx-h1.txt"]);
    expect(resultsStore.timings).toEqual(TIMINGS);
    expect(resultsStore.running).toBeNull();
  });

  it("never shows another search's early batch", async () => {
    daemonFasterThanItsReply([
      ["query:batch", { handle: "h-old", lens: "filename", hits: [hit("srcfx-old.txt")], done: true }]
    ]);
    await resultsStore.run("srcfx");
    expect(shown()).toEqual(["srcfx-h1.txt"]);
  });
});
