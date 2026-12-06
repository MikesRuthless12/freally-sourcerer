// Build 13 (TASK-071): connected to another PC's Sourcerer, a search is that PC's, its rows
// badged with its name, and a row from there is never opened here (its path is that PC's;
// the same path here is another file).

import { afterEach, describe, expect, it } from "vitest";

import { setIpcMock } from "../../src/lib/ipc/client";
import { entryHandlers } from "../../src/lib/result_entry";
import { remoteHit, remoteStore } from "../../src/lib/stores/remote.svelte";
import { resultsStore } from "../../src/lib/stores/results.svelte";
import { toastStore } from "../../src/lib/stores/toast.svelte";

afterEach(() => {
  setIpcMock(null);
  remoteStore.active = null;
  toastStore.dismiss();
});

const DESK = { address: "192.168.1.20", name: "DESK", fingerprint: "AB:CD" };

describe("searching another PC", () => {
  it("asks that PC, and badges each row with its name", async () => {
    const asked: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
      asked.push({ cmd, args });
      if (cmd === "remote_search")
        return {
          rows: [
            { name: "report.pdf", path: "D:\\Docs\\report.pdf", size: 10, modified_ms: 5, folder: false },
            { name: "Docs", path: "D:\\Docs", size: 0, modified_ms: 5, folder: true }
          ],
          truncated: false
        } as T;
      return null as T;
    });
    remoteStore.active = DESK;
    await resultsStore.run("report");
    expect(asked.map((a) => a.cmd)).not.toContain("query_run");
    expect(asked.find((a) => a.cmd === "remote_search")?.args?.query).toBe("report");
    const hits = resultsStore.batches[0].hits;
    expect(hits.map((h) => [h.name, h.remote, h.attrs])).toEqual([
      ["report.pdf", "DESK", 0],
      ["Docs", "DESK", 0x10]
    ]);
  });

  it("an empty search asks for everything, as here", async () => {
    let query: unknown;
    setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
      if (cmd === "remote_search") query = args?.query;
      return { rows: [], truncated: false } as T;
    });
    remoteStore.active = DESK;
    await resultsStore.run("   ");
    expect(query).toBe("*");
  });

  it("a row from another PC is never opened here, and says where it is", async () => {
    const opened: string[] = [];
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      opened.push(cmd);
      return null as T;
    });
    const hit = remoteHit({ name: "report.pdf", path: "C:\\Users\\me\\report.pdf", size: 1, modified_ms: 1, folder: false }, "DESK");
    const on = entryHandlers(() => hit);
    await on.ondblclick();
    await on.onkeydown(new KeyboardEvent("keydown", { key: "Enter" }));
    await on.onkeydown(new KeyboardEvent("keydown", { key: "Enter", ctrlKey: true }));
    expect(opened).toEqual([]);
    expect(toastStore.current?.message).toContain("DESK");
  });
});

describe("what counts this PC's index stays shut while another PC is searched", () => {
  it("the result count opens no statistics: they would be this PC's", async () => {
    const { render } = await import("@testing-library/svelte");
    const StatusBar = (await import("../../src/components/statusbar/StatusBar.svelte")).default;
    setIpcMock(async <T,>(): Promise<T> => null as T);
    remoteStore.active = DESK;
    const { container } = render(StatusBar);
    const count = container.querySelector<HTMLButtonElement>('[data-testid="result-count"]');
    expect(count?.disabled).toBe(true);
  });
});

describe("the kinds narrow another PC's search too", () => {
  it("the Filters toolbar's kinds go with the words", async () => {
    const { typeFilterStore } = await import("../../src/lib/stores/type_filter.svelte");
    let query: unknown = "never asked";
    setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
      if (cmd === "remote_search") query = args?.query;
      return { rows: [], truncated: false } as T;
    });
    remoteStore.active = DESK;
    typeFilterStore.setFromIds(["picture"]);
    try {
      await resultsStore.run("holiday");
      expect(query).toBe("picture: holiday");
      typeFilterStore.setFromIds([]);
      query = "never asked";
      await resultsStore.run("holiday");
      expect(query, "no kind chosen: nothing to ask").toBe("never asked");
      expect(resultsStore.batches.flatMap((b) => b.hits)).toEqual([]);
    } finally {
      typeFilterStore.toggleEverything();
      if (!typeFilterStore.isEverythingChecked()) typeFilterStore.toggleEverything();
    }
  });
});
