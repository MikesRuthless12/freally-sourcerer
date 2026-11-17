// Build 4 (found by the app leg, 2026-11-17): a choice made outside the
// Options dialog was never kept. `settingsStore.patch` is the dialog's local
// edit (kept by its OK, undone by Cancel), and every menu item, the status
// bar, the sidebar, the column header and the first-run wizard called it and
// nothing else: a theme, a zoom, a window size, On Top, a pane, a search
// option, a column, even the wizard's own "done", lasted until the app closed.
// Pinned here: those choices reach `settings_set`, with only what changed.

import { beforeEach, describe, expect, it } from "vitest";

import { setIpcMock } from "../../src/lib/ipc/client";
import { columnsStore } from "../../src/lib/stores/columns.svelte";
import { searchOptsStore } from "../../src/lib/stores/search_opts.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";

let saved: Record<string, unknown>[] = [];

beforeEach(() => {
  saved = [];
  setIpcMock(async (cmd, args) => {
    if (cmd === "settings_set") {
      const patch = (args as { patch: Record<string, unknown> }).patch;
      saved.push(patch);
      return { ...settingsStore.state, ...patch };
    }
    return null;
  });
});

describe("a choice made outside the Options dialog", () => {
  it("is kept: save() sends only what changed", async () => {
    await settingsStore.save({ theme: "light" });
    expect(settingsStore.state.theme).toBe("light");
    expect(saved).toEqual([{ theme: "light" }]);
  });

  it("a Search option, toggled from the menu, is kept", async () => {
    const before = searchOptsStore.get("match_case");
    await searchOptsStore.toggle("match_case");
    expect(saved).toHaveLength(1);
    expect((saved[0]!.search_opts as Record<string, boolean>).match_case).toBe(!before);
  });

  it("a column added from the header is kept", async () => {
    await columnsStore.addProperty("width");
    expect(saved).toHaveLength(1);
    expect(Object.keys(saved[0]!)).toEqual(["column_profiles"]);
  });

  it("the dialog's own edit stays local until its OK", async () => {
    await settingsStore.patch({ theme: "dark" });
    expect(saved).toEqual([]);
  });
});
