// Every search that finishes is counted, whatever answered it (found
// 2026-11-17 by the app leg's file-list spec): the results area counts the
// searches done (`data-searches-done`) so a test, or anything else, can
// wait for the search it started. A search an open file list answered, or
// one with no kind selected (nothing to ask), finished without being
// counted, so whatever waited for it waited forever.

import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

import { setIpcMock } from "../../src/lib/ipc/client";
import { fileListStore } from "../../src/lib/stores/file_list.svelte";
import { resultsStore } from "../../src/lib/stores/results.svelte";
import { ALL_TYPE_FILTERS, typeFilterStore } from "../../src/lib/stores/type_filter.svelte";

afterEach(() => {
  fileListStore.close();
  typeFilterStore.setFromIds([...ALL_TYPE_FILTERS]);
});

describe("searches done", () => {
  it("counts a search an open file list answered", async () => {
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      if (cmd === "file_list_import")
        return {
          opened: true,
          name: "srcfx-results.efu",
          entries: [{ path: "C:\\srcfx\\srcfx-notes-alpha.txt", size: 50, modified_ms: 0, attrs: 0 }]
        } as T;
      return null as T;
    });
    expect(await fileListStore.load()).toBe(1);
    const before = resultsStore.doneCount;
    await resultsStore.run("srcfx");
    expect(resultsStore.doneCount).toBe(before + 1);
  });

  it("counts a search with no kind selected", async () => {
    setIpcMock(async <T,>(): Promise<T> => null as T);
    typeFilterStore.setFromIds([]);
    const before = resultsStore.doneCount;
    await resultsStore.run("srcfx");
    expect(resultsStore.doneCount).toBe(before + 1);
  });
});
