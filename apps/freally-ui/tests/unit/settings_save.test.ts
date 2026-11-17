// Build 4 (found by the app leg, 2026-11-17): a choice made outside the
// Options dialog was never kept. `settingsStore.patch` is the dialog's local
// edit (kept by its OK, undone by Cancel), and every menu item, the status
// bar, the sidebar, the column header and the first-run wizard called it and
// nothing else: a theme, a zoom, a window size, On Top, a pane, a search
// option, a column, even the wizard's own "done", lasted until the app closed.
// Pinned here: those choices reach `settings_set`, with only what changed.

import { beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";

import ColumnHeader from "../../src/components/results/ColumnHeader.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";
import { columnsStore } from "../../src/lib/stores/columns.svelte";
import { recentSearchesStore } from "../../src/lib/stores/recent_searches.svelte";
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

  it("a column dragged wider is kept once, when the drag ends", async () => {
    // Found 2026-11-17 by /simplify: every pointer move wrote the whole
    // settings file, sixty and more times a second.
    for (const w of [180, 190, 200, 210]) await columnsStore.setWidth("name", w, { keep: false });
    expect(saved).toEqual([]);
    expect(columnsStore.visible.find((c) => c.id === "name")?.width_px).toBe(210);
    await columnsStore.keepWidths();
    expect(saved).toHaveLength(1);
    expect(Object.keys(saved[0]!)).toEqual(["column_profiles"]);
  });

  it("a column widened from the keyboard is kept once, when the key is let go", async () => {
    // Build 4 closeout's code review: each press, and each auto-repeat of
    // a held arrow, wrote the whole settings file.
    const { container } = render(ColumnHeader, { props: { id: "name", width: 200 } });
    const grip = container.querySelector(".grip")!;
    for (let i = 0; i < 5; i++) await fireEvent.keyDown(grip, { key: "ArrowRight" });
    expect(saved).toEqual([]);
    await fireEvent.keyUp(grip, { key: "ArrowRight" });
    expect(saved).toHaveLength(1);
    expect(Object.keys(saved[0]!)).toEqual(["column_profiles"]);
    cleanup();
  });

  it("recent searches are kept once typing pauses, not per keystroke", async () => {
    // Found 2026-11-17 by /simplify: the list reached the settings file
    // only when the Options dialog's OK happened to save everything.
    vi.useFakeTimers();
    try {
      for (const q of ["srcfx-a", "srcfx-al", "srcfx-alp"]) await recentSearchesStore.record(q);
      expect(saved).toEqual([]);
      await vi.runAllTimersAsync();
      expect(saved).toHaveLength(1);
      expect(Object.keys(saved[0]!)).toEqual(["recent_searches"]);
      expect((saved[0]!.recent_searches as string[])[0]).toBe("srcfx-alp");
    } finally {
      vi.useRealTimers();
    }
  });

  it("clearing recent searches is kept at once, and nothing pending undoes it", async () => {
    // Build 4 closeout's code review: a clear waited 1.5 s like a
    // keystroke, so quitting straight after it brought the list back.
    vi.useFakeTimers();
    try {
      await recentSearchesStore.record("srcfx-private");
      await recentSearchesStore.clear();
      expect(saved).toEqual([{ recent_searches: [] }]);
      await vi.runAllTimersAsync();
      expect(saved).toEqual([{ recent_searches: [] }]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("the dialog's own edit stays local until its OK", async () => {
    await settingsStore.patch({ theme: "dark" });
    expect(saved).toEqual([]);
  });
});
