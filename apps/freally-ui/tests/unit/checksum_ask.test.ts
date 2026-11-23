// Build 9 (TASK-053): a checksum that would read more than 10,000 files or
// 10 GB reads nothing until the person agrees. What is pinned here:
//   * the daemon's answer (`ask_files`, `ask_bytes`) asks the person, once;
//   * a yes searches again with `wide_checksums_ok`, and the passes that
//     carry it on keep the yes;
//   * a no reads nothing more;
//   * a new search forgets the yes.

import { beforeEach, describe, expect, it, vi } from "vitest";

const asked = vi.hoisted(() => ({ answer: true, questions: [] as string[] }));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: vi.fn(async (q: string) => {
    asked.questions.push(q);
    return asked.answer;
  })
}));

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

const TIMINGS = { filename_ms: 1, content_ms: 0, audio_ms: 0, similarity_ms: 0, total_ms: 1 };

interface Run {
  source: string;
  wide: boolean;
}

/** A daemon that asks first unless the search carries the yes; the first
 *  pass with it leaves files to read (`left`), the next none. */
function daemon(runs: Run[], left = 0) {
  let n = 0;
  let passes = 0;
  setIpcMock(async (cmd, args) => {
    if (cmd !== "query_run") return null;
    const a = args as { source: string; searchOpts: { wide_checksums_ok: boolean } };
    const wide = a.searchOpts.wide_checksums_ok;
    runs.push({ source: a.source, wide });
    n += 1;
    const handle = `k${n}`;
    const total = wide
      ? { lens: "filename", matched: 0, truncated: false, to_compare: 3, compare_left: passes++ === 0 ? left : 0 }
      : { lens: "filename", matched: 0, truncated: false, ask_files: 12000, ask_bytes: 2048 };
    queueMicrotask(() => {
      handlers.get("query:batch")?.({ payload: { handle, lens: "filename", hits: [], done: true } });
      handlers.get("query:done")?.({ payload: { handle, timings: TIMINGS, totals: [total] } });
    });
    return { handle };
  });
}

beforeEach(() => {
  asked.answer = true;
  asked.questions = [];
});

describe("a checksum that would read widely asks first", () => {
  it("asks once, and a yes searches again with it, kept through the passes", async () => {
    const runs: Run[] = [];
    daemon(runs, 2);
    await resultsStore.run("sha256:ba7816bf");
    await vi.waitFor(() => expect(runs).toHaveLength(3));
    expect(asked.questions).toHaveLength(1);
    expect(asked.questions[0]).toContain("12,000");
    expect(runs.map((r) => r.wide)).toEqual([false, true, true]);
  });

  it("a no reads nothing more", async () => {
    asked.answer = false;
    const runs: Run[] = [];
    daemon(runs);
    await resultsStore.run("sha256:ba7816bf");
    await new Promise((r) => setTimeout(r, 20));
    expect(asked.questions).toHaveLength(1);
    expect(runs.map((r) => r.wide)).toEqual([false]);
  });

  it("a new search forgets the yes", async () => {
    const runs: Run[] = [];
    daemon(runs);
    await resultsStore.run("sha256:ba7816bf");
    await vi.waitFor(() => expect(runs).toHaveLength(2));
    await resultsStore.run("md5:90015098");
    await vi.waitFor(() => expect(runs.length).toBeGreaterThanOrEqual(3));
    expect(runs[2]).toEqual({ source: "md5:90015098", wide: false });
  });
});
