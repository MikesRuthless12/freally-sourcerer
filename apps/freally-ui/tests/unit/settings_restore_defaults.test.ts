// Gemini's review, B-45 (2026-12-01): Restore Defaults on two panels reset
// stores those panels do not show, and wrote the reset to the indexer at once,
// with no Apply: Indexes un-indexed every volume, and File Lists removed every
// watched folder. And Apply flushed every store whether or not it had loaded
// from the indexer, so an Apply right after Options opened wrote the
// built-in exclude rules over the user's.

import { beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => ({
  excludes: { value: {} as Record<string, unknown> },
  invoke: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: h.invoke }));

import { setIpcMock } from "../../src/lib/ipc/client";
import { foldersStore } from "../../src/lib/stores/folders.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { settingsDialog } from "../../src/lib/stores/settings_dialog.svelte";
import { volumesStore } from "../../src/lib/stores/volumes.svelte";

let sent: string[] = [];
let disk: Record<string, unknown> = {};

beforeEach(async () => {
  sent = [];
  h.invoke.mockReset();
  h.invoke.mockImplementation(async (cmd: string) => {
    sent.push(cmd);
    if (cmd === "folders_list") return [{ id: "w1", path: "C:/work" }];
    if (cmd === "excludes_get") {
      // The indexer answers after a moment, as it does over the pipe.
      await new Promise((r) => setTimeout(r, 20));
      return h.excludes.value;
    }
    return null;
  });
  setIpcMock(async (cmd, args) => {
    sent.push(cmd);
    if (cmd === "volumes_list") return [{ id: "v1", indexed: true }];
    if (cmd === "settings_set") {
      disk = { ...disk, ...(args as { patch: Record<string, unknown> }).patch };
      return disk;
    }
    if (cmd === "settings_get") return disk;
    return null;
  });
  disk = { ...settingsStore.state };
  await volumesStore.hydrate();
  await foldersStore.hydrate();
});

describe("Options: Restore Defaults and Apply", () => {
  it("Restore Defaults on Indexes leaves the volumes alone", async () => {
    await settingsDialog.resetPanel("indexes.top");
    expect(sent).not.toContain("volumes_update");
  });

  it("Restore Defaults on File Lists removes no watched folder", async () => {
    await settingsDialog.resetPanel("indexes.file_lists");
    expect(sent).not.toContain("folders_remove");
  });

  it("Apply right after opening writes the indexer's own exclude rules back, not the defaults", async () => {
    h.excludes.value = { patterns: ["*.tmp"], marker: Math.random() };
    settingsDialog.openDialog(true);
    await settingsDialog.apply();
    const set = h.invoke.mock.calls.find(([cmd]) => cmd === "excludes_set");
    expect(set?.[1]).toEqual({ rules: h.excludes.value });
    settingsDialog.openDialog(false);
  });
});
