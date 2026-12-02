// Gemini's review, S-40 (2026-12-01): Options › Logs & Debug's "Open log
// folder" handed whatever the "Log file location" field held, a string anyone
// could type, to the shell's opener; and the page kept the fs plugin's read
// permissions though nothing reads files through it any more. The button asks
// the app to open its own log folder, and the page holds no fs permission.

import { readFileSync } from "node:fs";
import { join } from "node:path";

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

const opened = vi.hoisted(() => ({ paths: [] as string[] }));
vi.mock("@tauri-apps/plugin-opener", () => ({
  openPath: vi.fn(async (p: string) => {
    opened.paths.push(p);
  })
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import LogsAndDebugPanel from "../../src/components/settings/panels/LogsAndDebugPanel.svelte";

afterEach(cleanup);

describe("Open log folder", () => {
  it("asks the app for its own log folder, never the typed location", async () => {
    const calls: string[] = [];
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      calls.push(cmd);
      return undefined as T;
    });
    await settingsStore.patch({
      logs_and_debug: { ...settingsStore.state.logs_and_debug, log_file_location: "C:\anything\typed" }
    });
    render(LogsAndDebugPanel);
    await fireEvent.click(screen.getByRole("button", { name: "Open log folder" }));
    for (let i = 0; i < 4; i++) await tick();
    expect(calls).toContain("logs_open_folder");
    expect(opened.paths).toEqual([]);
  });

  it("the page holds no fs permission", () => {
    const caps = JSON.parse(
      readFileSync(join(__dirname, "..", "..", "src-tauri", "capabilities", "default.json"), "utf8")
    ) as { permissions: unknown[] };
    const fs = caps.permissions.filter((p) => typeof p === "string" && p.startsWith("fs:"));
    expect(fs).toEqual([]);
  });
});
