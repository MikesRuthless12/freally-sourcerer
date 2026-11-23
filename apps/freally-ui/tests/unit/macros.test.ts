// Build 9 (TASK-050): Search › Organize Macros. Pinned here: a macro is
// checked by the shell before it is kept (the query crate's own rules), kept
// in the settings and told to the indexer at once; a refused one says why and
// changes nothing; Edit puts one back in the form and Save replaces it; Delete
// keeps the rest.

import { beforeEach, afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

// The settings store tells the indexer through Tauri's own invoke.
const raw = vi.hoisted(() => ({ calls: [] as string[] }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => {
    raw.calls.push(cmd);
    return null;
  })
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import type { SearchMacro } from "../../src/lib/ipc/types";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import OrganizeMacrosDialog from "../../src/components/dialogs/OrganizeMacrosDialog.svelte";

let calls: { cmd: string; args: Record<string, unknown> }[] = [];
let refuse: string | null = null;
/** While set, the settings' save waits on it: a macro being kept. */
let hold: Promise<void> | null = null;
const called = (cmd: string) => calls.filter((c) => c.cmd === cmd).map((c) => c.args);
const settle = async () => {
  for (let i = 0; i < 8; i++) await tick();
};
const kept = () => called("settings_set").map((a) => (a.patch as { macros: SearchMacro[] }).macros);

beforeEach(() => {
  calls = [];
  raw.calls = [];
  refuse = null;
  hold = null;
  settingsStore.state = { ...settingsStore.state, macros: [] };
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args: args ?? {} });
    if (cmd === "macros_check" && refuse) throw refuse;
    if (cmd === "settings_set" && hold) await hold;
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
});

async function type(testId: string, value: string) {
  await fireEvent.input(screen.getByTestId(testId), { target: { value } });
}

describe("Search › Organize Macros", () => {
  it("a macro added is checked by the shell, kept, and told to the indexer", async () => {
    render(OrganizeMacrosDialog, { open: true, onClose: () => {} });
    expect(screen.getByText("No macros yet.")).toBeTruthy();
    await type("macro-name", "work");
    await type("macro-query", "ext:pdf");
    await fireEvent.click(screen.getByRole("button", { name: "Add" }));
    await settle();
    const work = [{ name: "work", query: "ext:pdf" }];
    expect(called("macros_check")).toEqual([{ macros: work }]);
    expect(kept()).toEqual([work]);
    expect(raw.calls).toContain("settings_apply_to_daemon");
    expect(screen.getByText("work:")).toBeTruthy();
    expect((screen.getByTestId("macro-name") as HTMLInputElement).value).toBe("");
  });

  // Found by the app leg (2026-11-23): the form was emptied only once the macro had been kept
  // and told to the indexer, so the next one, typed meanwhile, was wiped and Add stayed off.
  it("the next macro, typed while one is being kept, stays in the form", async () => {
    let release = () => {};
    hold = new Promise<void>((resolve) => (release = resolve));
    render(OrganizeMacrosDialog, { open: true, onClose: () => {} });
    await type("macro-name", "work");
    await type("macro-query", "ext:pdf");
    await fireEvent.click(screen.getByRole("button", { name: "Add" }));
    await settle();
    await type("macro-name", "music");
    await type("macro-query", "ext:mp3");
    release();
    await settle();
    expect(kept()).toEqual([[{ name: "work", query: "ext:pdf" }]]);
    expect((screen.getByTestId("macro-name") as HTMLInputElement).value).toBe("music");
    expect((screen.getByTestId("macro-query") as HTMLInputElement).value).toBe("ext:mp3");
  });

  it("a refused macro says why, and nothing is kept", async () => {
    refuse = "`ext:` is already part of the search syntax";
    render(OrganizeMacrosDialog, { open: true, onClose: () => {} });
    await type("macro-name", "ext");
    await type("macro-query", "x");
    await fireEvent.click(screen.getByRole("button", { name: "Add" }));
    await settle();
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain("Not kept:");
    expect(alert.textContent).toContain("is already part of the search syntax");
    expect(kept()).toEqual([]);
    expect(raw.calls).not.toContain("settings_apply_to_daemon");
    expect((screen.getByTestId("macro-name") as HTMLInputElement).value).toBe("ext");
  });

  it("Edit puts a macro in the form, and Save replaces it", async () => {
    settingsStore.state = { ...settingsStore.state, macros: [{ name: "work", query: "ext:pdf" }] };
    render(OrganizeMacrosDialog, { open: true, onClose: () => {} });
    await fireEvent.click(screen.getByRole("button", { name: "Edit" }));
    await settle();
    expect((screen.getByTestId("macro-query") as HTMLInputElement).value).toBe("ext:pdf");
    await type("macro-query", "ext:docx");
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await settle();
    expect(kept()).toEqual([[{ name: "work", query: "ext:docx" }]]);
  });

  it("Delete keeps the rest", async () => {
    settingsStore.state = {
      ...settingsStore.state,
      macros: [
        { name: "work", query: "ext:pdf" },
        { name: "music", query: "ext:mp3" }
      ]
    };
    render(OrganizeMacrosDialog, { open: true, onClose: () => {} });
    await fireEvent.click(screen.getAllByRole("button", { name: "Delete" })[0]);
    await settle();
    expect(kept()).toEqual([[{ name: "music", query: "ext:mp3" }]]);
  });
});
