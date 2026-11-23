// Build 9 (TASK-051): the Snapshots dialog. Pinned here: Save keeps the
// search on screen as the search itself is asked (`searchRequest`), Compare
// with Now shows what was added, what is gone and what changed with their
// counts (or that nothing has), Delete asks the indexer, and a refusal (such
// as Privacy Mode) says why.

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import type { SnapshotComparison, SnapshotInfo } from "../../src/lib/ipc/snapshots";
import { queryStore } from "../../src/lib/stores/query.svelte";
import SnapshotsDialog from "../../src/components/dialogs/SnapshotsDialog.svelte";

const BEFORE: SnapshotInfo = { name: "Before", source: "ext:pdf", filter: "", taken_ms: 0, count: 2 };
const file = (path: string) => ({ path, size: 1, mtime_ns: 0 });

let calls: { cmd: string; args: Record<string, unknown> }[] = [];
let kept: SnapshotInfo[] = [];
let compared: SnapshotComparison | null = null;
let refuse: string | null = null;
const called = (cmd: string) => calls.filter((c) => c.cmd === cmd).map((c) => c.args);
const settle = async () => {
  for (let i = 0; i < 8; i++) await tick();
};

beforeEach(() => {
  calls = [];
  kept = [];
  compared = null;
  refuse = null;
  queryStore.source = "ext:pdf";
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args: args ?? {} });
    if (cmd === "snapshots_take" && refuse) throw refuse;
    if (cmd === "snapshots_take") {
      kept = [{ ...BEFORE, name: String(args?.name) }];
      return kept[0] as T;
    }
    if (cmd === "snapshots_list") return kept as T;
    if (cmd === "snapshots_compare") return compared as T;
    if (cmd === "snapshots_delete") {
      kept = [];
      return { deleted: true } as T;
    }
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
});

describe("Snapshots", () => {
  it("Save keeps the search on screen, asked as the search is", async () => {
    render(SnapshotsDialog, { open: true, onClose: () => {} });
    await settle();
    expect(screen.getByText("No snapshots yet.")).toBeTruthy();
    await fireEvent.input(screen.getByTestId("snapshot-name"), { target: { value: "Before" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save Snapshot" }));
    await settle();
    const [take] = called("snapshots_take");
    expect(take.name).toBe("Before");
    expect(take.source).toBe("ext:pdf");
    expect(take).toHaveProperty("filter");
    expect(take).toHaveProperty("searchOpts");
    expect(screen.getByText("Before")).toBeTruthy();
  });

  it("Compare with Now shows what changed, with the counts", async () => {
    kept = [BEFORE];
    compared = {
      snapshot: BEFORE,
      counts: { added: 1, gone: 1, changed: 0 },
      added: [file("C:\\new.pdf")],
      gone: [file("C:\\old.pdf")],
      changed: []
    };
    render(SnapshotsDialog, { open: true, onClose: () => {} });
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: "Compare with Now" }));
    await settle();
    expect(called("snapshots_compare")).toEqual([{ name: "Before" }]);
    expect(screen.getByTestId("snapshot-added").textContent).toContain("Added:");
    expect(screen.getByTestId("snapshot-gone").textContent).toContain("Gone:");
    expect(screen.queryByTestId("snapshot-changed")).toBeNull();
    expect(screen.getByText("C:\\new.pdf")).toBeTruthy();
    expect(screen.getByText("C:\\old.pdf")).toBeTruthy();
  });

  it("says when nothing has changed", async () => {
    kept = [BEFORE];
    compared = { snapshot: BEFORE, counts: { added: 0, gone: 0, changed: 0 }, added: [], gone: [], changed: [] };
    render(SnapshotsDialog, { open: true, onClose: () => {} });
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: "Compare with Now" }));
    await settle();
    expect(screen.getByText("Nothing has changed since.")).toBeTruthy();
  });

  it("Delete asks the indexer, and the list follows", async () => {
    kept = [BEFORE];
    render(SnapshotsDialog, { open: true, onClose: () => {} });
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    await settle();
    expect(called("snapshots_delete")).toEqual([{ name: "Before" }]);
    expect(screen.getByText("No snapshots yet.")).toBeTruthy();
  });

  it("a refusal says why, and nothing is kept", async () => {
    refuse = "Privacy mode is on: no snapshot or monitor is taken while it is";
    render(SnapshotsDialog, { open: true, onClose: () => {} });
    await settle();
    await fireEvent.input(screen.getByTestId("snapshot-name"), { target: { value: "Private" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save Snapshot" }));
    await settle();
    expect(screen.getByRole("alert").textContent).toContain("Privacy mode is on");
    expect(screen.getByText("No snapshots yet.")).toBeTruthy();
  });
});
