// Build 9 (TASK-052): monitors in the app. Pinned here: Monitor watches the
// search on screen as the search itself is asked (`searchRequest`); a count
// that grows says so in a toast, one that stays or falls does not; Open lists
// what is new; a paused monitor says Privacy mode is on; a refusal says why.

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import type { MonitorItem, MonitorOpened } from "../../src/lib/ipc/monitors";
import { monitorsStore } from "../../src/lib/stores/monitors.svelte";
import { queryStore } from "../../src/lib/stores/query.svelte";
import { toastStore } from "../../src/lib/stores/toast.svelte";
import MonitorsDialog from "../../src/components/dialogs/MonitorsDialog.svelte";

const item = (name: string, n: number, paused = false): MonitorItem => ({
  name,
  source: "ext:pdf",
  filter: "",
  new: n,
  paused
});

let calls: { cmd: string; args: Record<string, unknown> }[] = [];
let listed: MonitorItem[] = [];
let opened: MonitorOpened | null = null;
let refuse: string | null = null;
const called = (cmd: string) => calls.filter((c) => c.cmd === cmd).map((c) => c.args);
const settle = async () => {
  for (let i = 0; i < 8; i++) await tick();
};
const toasted: string[] = [];
const show = toastStore.show.bind(toastStore);

beforeEach(() => {
  calls = [];
  listed = [];
  opened = null;
  refuse = null;
  toasted.length = 0;
  monitorsStore.items = [];
  monitorsStore.opened = null;
  monitorsStore.refused = "";
  queryStore.source = "ext:pdf";
  toastStore.show = (message: string) => void toasted.push(message);
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args: args ?? {} });
    if (cmd === "monitors_add" && refuse) throw refuse;
    if (cmd === "monitors_list") return listed as T;
    if (cmd === "monitors_open") return opened as T;
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
  toastStore.show = show;
});

describe("monitors", () => {
  it("a count that grows says so; one that stays or falls does not", async () => {
    listed = [item("Invoices", 0)];
    await monitorsStore.refresh();
    expect(toasted).toEqual([]);
    listed = [item("Invoices", 2)];
    await monitorsStore.refresh();
    expect(toasted).toHaveLength(1);
    expect(toasted[0]).toContain("Invoices");
    await monitorsStore.refresh();
    listed = [item("Invoices", 0)];
    await monitorsStore.refresh();
    expect(toasted).toHaveLength(1);
  });

  // Found by Build 9's review: a paused monitor reads 0, so its counts
  // coming back when Privacy mode turns off were said as newly found.
  it("counts coming back from a pause are not said as new", async () => {
    listed = [item("Invoices", 0, true)];
    await monitorsStore.refresh();
    listed = [item("Invoices", 4)];
    await monitorsStore.refresh();
    expect(toasted).toEqual([]);
    listed = [item("Invoices", 5)];
    await monitorsStore.refresh();
    expect(toasted).toHaveLength(1);
  });

  it("Monitor watches the search on screen, asked as the search is", async () => {
    render(MonitorsDialog, { open: true, onClose: () => {} });
    await settle();
    expect(screen.getByText("No monitors yet.")).toBeTruthy();
    listed = [item("Invoices", 0)];
    await fireEvent.input(screen.getByTestId("monitor-name"), { target: { value: "Invoices" } });
    await fireEvent.click(screen.getByRole("button", { name: "Monitor" }));
    await settle();
    const [add] = called("monitors_add");
    expect(add.name).toBe("Invoices");
    expect(add.source).toBe("ext:pdf");
    expect(add).toHaveProperty("searchOpts");
    expect(screen.getByText("Invoices")).toBeTruthy();
  });

  it("Open lists what is new", async () => {
    listed = [item("Invoices", 1)];
    opened = {
      monitor: { name: "Invoices", source: "ext:pdf", filter: "" },
      count: 1,
      new: [{ path: "C:\\inbox\\march.pdf", size: 1, mtime_ns: 0 }]
    };
    render(MonitorsDialog, { open: true, onClose: () => {} });
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: "Open" }));
    await settle();
    expect(called("monitors_open")).toEqual([{ name: "Invoices" }]);
    expect(screen.getByTestId("monitor-opened").textContent).toContain("C:\\inbox\\march.pdf");
  });

  it("a paused monitor says Privacy mode is on, and a refusal says why", async () => {
    listed = [item("Invoices", 0, true)];
    refuse = "Privacy mode is on: no snapshot or monitor is taken while it is";
    render(MonitorsDialog, { open: true, onClose: () => {} });
    await settle();
    expect(screen.getByText("Paused while Privacy mode is on")).toBeTruthy();
    await fireEvent.input(screen.getByTestId("monitor-name"), { target: { value: "Private" } });
    await fireEvent.click(screen.getByRole("button", { name: "Monitor" }));
    await settle();
    expect(screen.getByRole("alert").textContent).toContain("Privacy mode is on");
  });
});
