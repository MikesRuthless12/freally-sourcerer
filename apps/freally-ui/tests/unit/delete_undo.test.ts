// Build 7's app leg (2026-11-22, @clean-up-select): Edit › Delete… sent the files to the Recycle Bin
// and the backend recorded it, but the app's history was never read again, so Edit › Undo right
// after had nothing to undo and did nothing, silently. A delete reads the history again, as a
// rename does, whether it moved every file or stopped at one it could not.

import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/plugin-dialog", () => ({ ask: vi.fn(async () => true) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

import { setIpcMock } from "../../src/lib/ipc/client";
import { deleteToTrash } from "../../src/lib/delete_files";
import { opsStore } from "../../src/lib/stores/rename.svelte";

let deleted = false;

function backend(fails: boolean) {
  deleted = false;
  setIpcMock(async <T,>(cmd: string): Promise<T> => {
    if (cmd === "files_delete") {
      deleted = true;
      if (fails) throw new Error("failed to trash the second file");
      return null as T;
    }
    if (cmd === "query_run") return { handle: "h" } as T;
    if (cmd === "ops_list")
      return (deleted
        ? {
            entries: [{ id: "op-1", kind: "delete", items: [], undoable: true, undone: false }],
            undo_id: "op-1",
            redo_id: null
          }
        : { entries: [], undo_id: null, redo_id: null }) as T;
    return null as T;
  });
}

describe("Delete, then Undo", () => {
  beforeEach(async () => {
    backend(false);
    await opsStore.refresh();
  });

  it("the delete is in the history Undo reads", async () => {
    expect(opsStore.canUndo).toBe(false);
    await deleteToTrash(["C:\\srcfx\\twinpic-holiday.jpg"]);
    expect(opsStore.undoId).toBe("op-1");
    expect(opsStore.canUndo).toBe(true);
  });

  it("and so is a delete that stopped partway", async () => {
    backend(true);
    await deleteToTrash(["C:\\srcfx\\a.jpg", "C:\\srcfx\\b.jpg"]);
    expect(opsStore.undoId).toBe("op-1");
  });
});
