// The statistics popover answers even when there is nothing to ask
// (Build 4 closeout's code review): with every kind switched off the
// search finds nothing and asks the daemon nothing, and the popover sat on
// "Loading…" for good. Nothing found is a summary of its own: no files, no
// folders, nothing held.

import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, waitFor } from "@testing-library/svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import { ALL_TYPE_FILTERS, typeFilterStore } from "../../src/lib/stores/type_filter.svelte";
import StatsPopover from "../../src/components/statusbar/StatsPopover.svelte";

afterEach(() => {
  cleanup();
  typeFilterStore.setFromIds([...ALL_TYPE_FILTERS]);
});

describe("the statistics popover", () => {
  it("with no kind selected, says nothing was found rather than waiting", async () => {
    const asked: string[] = [];
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      asked.push(cmd);
      return null as T;
    });
    typeFilterStore.setFromIds([]);
    const { container } = render(StatsPopover, { props: { source: "srcfx", onClose: () => {} } });
    await waitFor(() => expect(container.querySelector(".totals")).not.toBeNull());
    expect(container.querySelector(".loading")).toBeNull();
    const figures = [...container.querySelectorAll(".totals dd")].map((d) => d.textContent?.trim());
    expect(figures.slice(0, 2)).toEqual(["0", "0"]);
    expect(asked).not.toContain("query_stats");
  });
});
