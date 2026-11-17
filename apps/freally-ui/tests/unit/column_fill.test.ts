// A property column that comes on screen is filled, whatever brought it
// (Build 4 closeout's code review): only the header's + menu searched
// again, so a hidden column shown again, another profile or a kind's
// automatic layout showed a column that stayed blank until the next
// keystroke. The rows on screen were asked for without it; one rule,
// wherever the columns change, asks again.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render } from "@testing-library/svelte";
import { tick } from "svelte";

vi.mock("@tauri-apps/api/event", () => ({
  listen: async () => () => {}
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import { columnsStore } from "../../src/lib/stores/columns.svelte";
import { resultsStore } from "../../src/lib/stores/results.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import ColumnHeaderRow from "../../src/components/results/ColumnHeaderRow.svelte";

/** The property columns each `query_run` asked values for. */
let asked: string[][] = [];

beforeEach(() => {
  asked = [];
  let n = 0;
  setIpcMock(async (cmd, args) => {
    const a = (args ?? {}) as Record<string, unknown>;
    if (cmd === "query_run") {
      asked.push(a.propertyColumns as string[]);
      return { handle: `h${++n}` };
    }
    if (cmd === "settings_set") return { ...settingsStore.state, ...(a.patch as object) };
    return null;
  });
});

afterEach(cleanup);

const settle = async () => {
  for (let i = 0; i < 8; i++) await tick();
};

describe("a property column that comes on screen", () => {
  it("shown again after hiding, is filled: the rows are asked for again with it", async () => {
    await columnsStore.addProperty("width");
    await columnsStore.setVisible("prop:width", false);
    await resultsStore.run("srcfx");
    render(ColumnHeaderRow);
    await settle();
    asked = [];

    await columnsStore.setVisible("prop:width", true);
    await settle();
    expect(asked.some((cols) => cols.includes("width"))).toBe(true);
  });

  it("asks once, and not again while the columns stay as they are", async () => {
    await columnsStore.addProperty("height");
    await resultsStore.run("srcfx");
    render(ColumnHeaderRow);
    await settle();
    expect(asked.filter((cols) => cols.includes("height"))).toHaveLength(1);
  });
});
