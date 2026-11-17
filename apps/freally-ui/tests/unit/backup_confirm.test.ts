// Options › Backup asks before it resets every setting, and the answer
// counts (found 2026-11-17 by the app leg): it asked with `confirm()`, which
// Tauri's webview answers asynchronously (a Promise, always truthy), so
// "Reset all settings to defaults" reset them whatever the person answered.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

const asked = vi.hoisted(() => ({ answer: false }));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: vi.fn(async () => asked.answer),
  open: vi.fn(async () => null),
  save: vi.fn(async () => null)
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import BackupPanel from "../../src/components/settings/panels/BackupPanel.svelte";

let calls: string[] = [];

beforeEach(() => {
  calls = [];
  setIpcMock(async <T,>(cmd: string): Promise<T> => {
    calls.push(cmd);
    return {} as T;
  });
  // As Tauri's webview answers it: later, not now.
  window.confirm = (() => Promise.resolve(false)) as unknown as typeof window.confirm;
});

afterEach(cleanup);

const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};

describe("Options › Backup › Reset all settings to defaults", () => {
  it("declined, resets nothing", async () => {
    asked.answer = false;
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Reset all settings to defaults" }));
    await settle();
    expect(calls).not.toContain("settings_reset");
  });

  it("accepted, resets every setting", async () => {
    asked.answer = true;
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Reset all settings to defaults" }));
    await settle();
    expect(calls).toContain("settings_reset");
  });
});
