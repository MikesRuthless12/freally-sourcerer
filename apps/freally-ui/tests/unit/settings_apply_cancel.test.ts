// Build 4 (found 2026-11-17 writing the app leg's Options sweep): Apply, then
// Cancel, put every setting in the running app back to what it was when
// Options opened, while the applied values stayed saved. Cancel rolls back to
// the snapshot taken at opening, and Apply never moved it (the excludes and
// history stores did). Pinned: Cancel undoes only what changed after Apply.

import { beforeEach, describe, expect, it, vi } from "vitest";

// The other stores Apply flushes (excludes, history, the daemon's copy) call
// the bridge directly: answered with nothing.
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));

import { setIpcMock } from "../../src/lib/ipc/client";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { settingsDialog } from "../../src/lib/stores/settings_dialog.svelte";
import { themeStore } from "../../src/lib/stores/theme.svelte";

let disk: Record<string, unknown> = {};

beforeEach(async () => {
  setIpcMock(async (cmd, args) => {
    if (cmd === "settings_set") {
      disk = { ...disk, ...(args as { patch: Record<string, unknown> }).patch };
      return disk;
    }
    if (cmd === "settings_get") return disk;
    if (cmd === "settings_reset") {
      disk = { ...disk, theme: "system" };
      return disk;
    }
    return null;
  });
  await settingsStore.patch({ theme: "system" });
  disk = { ...settingsStore.state };
});

describe("Options: Apply, then Cancel", () => {
  it("keeps what was applied, in the app as on disk", async () => {
    settingsDialog.openDialog(true);
    await settingsStore.patch({ theme: "dark" });
    settingsDialog.markDirty("general.ui");
    await settingsDialog.apply();
    settingsDialog.cancel();
    expect(disk.theme).toBe("dark");
    expect(settingsStore.state.theme).toBe("dark");
  });

  it("keeps a Reset all, in the app as on disk (the next Apply never writes the old settings back)", async () => {
    // Found the same day by the sweep: Backup › Reset all saved the defaults
    // at once, Cancel put the app back to the settings Options opened with,
    // and the next Apply anywhere wrote those over the defaults.
    await settingsStore.patch({ theme: "dark" });
    disk = { ...settingsStore.state };
    settingsDialog.openDialog(true);
    await settingsStore.reset();
    settingsDialog.cancel();
    expect(settingsStore.state.theme).toBe("system");
    settingsDialog.openDialog(true);
    settingsDialog.markDirty("general.ui");
    await settingsDialog.apply();
    expect(disk.theme).toBe("system");
  });

  it("Escape (or the window's own close) is Cancel: what was not applied is undone", async () => {
    // Found the same day: Escape closed Options and only forgot which panels
    // had changed, so the app ran on with the change unsaved, and the next
    // Apply anywhere saved it.
    settingsDialog.openDialog(true);
    await settingsStore.patch({ theme: "dark" });
    settingsDialog.markDirty("general.ui");
    settingsDialog.openDialog(false); // what Escape does: the dialog's `open` goes false
    expect(settingsStore.state.theme).toBe("system");
    expect(disk.theme).toBe("system");
  });

  it("a theme shown while choosing goes back with Cancel", async () => {
    // The UI panel shows a theme the moment it is chosen; Cancel put the
    // setting back and left the window in the cancelled theme.
    themeStore.set("system");
    settingsDialog.openDialog(true);
    await settingsStore.patch({ theme: "light" });
    themeStore.set("light");
    settingsDialog.markDirty("general.ui");
    settingsDialog.cancel();
    expect(themeStore.choice).toBe("system");
  });

  it("says it is saving while Apply runs, so no edit is made and lost meanwhile", async () => {
    // Found by the sweep's third run: an edit made while a slow Apply was
    // still saving had its change mark wiped when the Apply finished, so
    // it could never be applied. The panels are inert while saving.
    let finish: (v: Record<string, unknown>) => void = () => undefined;
    setIpcMock(async (cmd, args) => {
      if (cmd === "settings_set")
        return new Promise((resolve) => {
          finish = () => resolve({ ...disk, ...(args as { patch: Record<string, unknown> }).patch });
        });
      return null;
    });
    settingsDialog.openDialog(true);
    await settingsStore.patch({ theme: "dark" });
    settingsDialog.markDirty("general.ui");
    const applying = settingsDialog.apply();
    expect(settingsDialog.saving).toBe(true);
    await new Promise((resolve) => setTimeout(resolve, 0));
    finish({});
    await applying;
    expect(settingsDialog.saving).toBe(false);
    settingsDialog.cancel();
  });

  it("undoes what changed after Apply", async () => {
    settingsDialog.openDialog(true);
    await settingsStore.patch({ theme: "dark" });
    settingsDialog.markDirty("general.ui");
    await settingsDialog.apply();
    await settingsStore.patch({ theme: "light" });
    settingsDialog.markDirty("general.ui");
    settingsDialog.cancel();
    expect(settingsStore.state.theme).toBe("dark");
  });
});
