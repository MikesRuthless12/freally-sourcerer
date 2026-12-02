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
let sent: Record<string, Record<string, unknown> | undefined> = {};
/** What the shell's open dialog hands back: the text of the file picked. */
let opened: string | null = null;

beforeEach(() => {
  calls = [];
  sent = {};
  opened = null;
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push(cmd);
    sent[cmd] = args;
    if (cmd === "text_file_save") return "C:\\backup\\freally-settings.toml" as T;
    if (cmd === "text_file_open") return opened as T;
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

// Found 2026-11-23 by Build 8's app leg: the exports and imports called the fs plugin, which the
// app's capability never allowed, so each said "not allowed by ACL". The shell opens the dialog
// and writes or reads the file itself (`text_files.rs`); the page gives the text, or takes it.
describe("Options › Backup's exports and imports, through the shell", () => {
  it("Export settings hands the settings to the shell to save, and says where", async () => {
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Export settings" }));
    await settle();
    expect(calls).toContain("text_file_save");
    const args = sent.text_file_save ?? {};
    expect(args.fileName).toBe("freally-settings.toml");
    expect(JSON.parse(String(args.contents))).toBeTypeOf("object");
    expect(await screen.findByText(/Exported settings to/)).toBeTruthy();
  });

  it("Import settings takes the file's text from the shell and keeps it", async () => {
    opened = JSON.stringify({ theme: "light" });
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Import settings" }));
    await settle();
    expect(calls).toContain("text_file_open");
    expect(await screen.findByText("Imported settings")).toBeTruthy();
  });

  // Gemini's review, S-37 (2026-12-01): the question named only the
  // programs, so `powershell` hid `-EncodedCommand ...`; and a save that
  // failed still said "Imported settings", the values kept in the app.
  it("asks about a file's commands with their arguments shown", async () => {
    asked.answer = false;
    opened = JSON.stringify({
      custom_commands: [{ name: "tidy", program: "powershell", args: ["-EncodedCommand", "AAAA"] }]
    });
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Import settings" }));
    await settle();
    const { ask } = await import("@tauri-apps/plugin-dialog");
    expect(String(vi.mocked(ask).mock.lastCall?.[0])).toContain("powershell -EncodedCommand AAAA");
  });

  it("a save that fails keeps nothing, and does not say it imported", async () => {
    const { settingsStore } = await import("../../src/lib/stores/settings.svelte");
    const before = settingsStore.state.theme;
    opened = JSON.stringify({ theme: before === "light" ? "dark" : "light" });
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      calls.push(cmd);
      if (cmd === "text_file_open") return opened as T;
      if (cmd === "settings_set") throw new Error("disk full");
      return {} as T;
    });
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Import settings" }));
    await settle();
    expect(calls).toContain("settings_set");
    expect(screen.queryByText("Imported settings")).toBeNull();
    expect(settingsStore.state.theme).toBe(before);
  });

  it("Cancel in the shell's dialog changes nothing", async () => {
    opened = null;
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Import settings" }));
    await settle();
    expect(calls).toContain("text_file_open");
    expect(calls).not.toContain("settings_set");
  });

  it("Export bookmarks bundle hands the bookmarks to the shell to save", async () => {
    render(BackupPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Export bookmarks bundle" }));
    await settle();
    expect(calls).toContain("text_file_save");
    expect(JSON.parse(String(sent.text_file_save?.contents)).kind).toBe("srcb");
  });
});
