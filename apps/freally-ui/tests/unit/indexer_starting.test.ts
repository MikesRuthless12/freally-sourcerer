/**
 * Found 2026-12-05 by the app leg: the indexer starts only once the agreement is
 * accepted, and took 13 s on a busy machine. The first-run wizard's Finish sent
 * the person's folder before it was up; the add failed with "daemon not
 * initialized" and the folder was lost (a toast, and nothing indexed). A folder
 * add waits while the indexer is still starting, and fails at once on any
 * other error.
 */
import { describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { foldersStore } from "../../src/lib/stores/folders.svelte";
import { untilIndexerStarts } from "../../src/lib/ipc/starting";

const folder = {
  id: "wizard-1",
  path: "C:\leg",
  monitor_changes: true,
  buffer_kb: 64,
  rescan_on_full_buffer: true,
  rescan_schedule: { kind: "never" as const },
};

describe("a folder add while the indexer starts", () => {
  it("waits for the indexer, then adds the folder", async () => {
    invoke.mockReset();
    invoke
      .mockRejectedValueOnce("daemon not initialized")
      .mockRejectedValueOnce("daemon not initialized")
      .mockResolvedValueOnce(null);
    await foldersStore.add(folder);
    expect(invoke).toHaveBeenCalledTimes(3);
    expect(invoke).toHaveBeenLastCalledWith("folders_add", { folder });
    expect(foldersStore.list.map((f) => f.id)).toContain("wizard-1");
  });

  it("any other error is the person's to see, at once", async () => {
    invoke.mockReset();
    invoke.mockRejectedValueOnce("the folder does not exist");
    await expect(untilIndexerStarts(() => invoke("folders_add"), { every: 1, upTo: 1000 })).rejects.toBe(
      "the folder does not exist",
    );
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("gives up once the indexer has had its time", async () => {
    invoke.mockReset();
    invoke.mockRejectedValue("daemon not initialized");
    await expect(untilIndexerStarts(() => invoke("folders_add"), { every: 1, upTo: 20 })).rejects.toBe(
      "daemon not initialized",
    );
    expect(invoke.mock.calls.length).toBeGreaterThan(1);
  });
});
