// Build 13 (TASK-069): Options › Indexes › Catalogues. Every drive indexed, plugged in or not; a
// name given sticks; Forget is for a drive not plugged in, and asks first, the answer counting.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

const asked = vi.hoisted(() => ({ answer: false, question: "" }));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: vi.fn(async (q: string) => {
    asked.question = q;
    return asked.answer;
  }),
  open: vi.fn(async () => null),
  save: vi.fn(async () => null)
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import CataloguesPanel from "../../src/components/settings/panels/CataloguesPanel.svelte";

const CATALOGUES = [
  { id: "dev-c", name: "System", mount_point: "C:\\", fs_kind: "ntfs", first_seen_ms: 1, last_seen_ms: 2, online: true },
  { id: "dev-e", name: "Old stick", mount_point: "E:\\", fs_kind: "exfat", first_seen_ms: 1, last_seen_ms: 2, online: false }
];

let calls: { cmd: string; args?: Record<string, unknown> }[] = [];

beforeEach(() => {
  calls = [];
  asked.answer = false;
  asked.question = "";
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args });
    if (cmd === "catalogs_list") return CATALOGUES as T;
    if (cmd === "catalogs_stats") return { files: 42, bytes: 2048 } as T;
    if (cmd === "catalogs_forget") return { forgotten: 42 } as T;
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
});

const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};
const sent = (cmd: string) => calls.filter((c) => c.cmd === cmd);

describe("Options › Indexes › Catalogues", () => {
  it("lists every drive indexed, plugged in or not", async () => {
    render(CataloguesPanel);
    await settle();
    expect(screen.getByRole("button", { name: /System\s+Plugged in/ })).toBeTruthy();
    expect(screen.getByRole("button", { name: /Old stick\s+Not plugged in/ })).toBeTruthy();
  });

  it("a catalogue chosen says what it holds, and is renamed", async () => {
    render(CataloguesPanel);
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: /Old stick/ }));
    await settle();
    expect(sent("catalogs_stats")[0]?.args).toEqual({ id: "dev-e" });
    // Fluent isolates a placeable with U+2068 and U+2069.
    expect(screen.getByText(/Files: \u2068?42\u2069?/)).toBeTruthy();
    const box = screen.getByRole("textbox");
    await fireEvent.input(box, { target: { value: "Camera card" } });
    await fireEvent.click(screen.getByRole("button", { name: "Rename" }));
    await settle();
    expect(sent("catalogs_rename")[0]?.args).toEqual({ id: "dev-e", name: "Camera card" });
  });

  it("a drive plugged in cannot be forgotten", async () => {
    render(CataloguesPanel);
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: /System/ }));
    await settle();
    expect((screen.getByRole("button", { name: "Forget…" }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("forgetting a drive not plugged in asks first, and the answer counts", async () => {
    render(CataloguesPanel);
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: /Old stick/ }));
    await settle();
    const forget = screen.getByRole("button", { name: "Forget…" });
    asked.answer = false;
    await fireEvent.click(forget);
    await settle();
    expect(asked.question).toContain("Old stick");
    expect(sent("catalogs_forget")).toHaveLength(0);
    asked.answer = true;
    await fireEvent.click(forget);
    await settle();
    expect(sent("catalogs_forget")[0]?.args).toEqual({ id: "dev-e" });
  });
});
