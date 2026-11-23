// Build 7 (TASK-041A): Delete, from Edit › Delete…, the Delete key and the result menu. The files
// go to the Recycle Bin (the Trash elsewhere) after the question names them; Edit › Undo brings
// them back where the platform can (Windows, Linux). The search is asked again, so they leave the
// results at once (the indexer is told: `index.touched`).

import * as files from "./ipc/files";
import { t } from "./i18n/t";
import { deleteNames, recycleBin } from "./clean_up";
import { queryStore } from "./stores/query.svelte";
import { opsStore } from "./stores/rename.svelte";
import { resultsStore } from "./stores/results.svelte";
import { selectionStore } from "./stores/selection.svelte";
import { toastStore } from "./stores/toast.svelte";
import { formatCount } from "./util/format";

export async function deleteToTrash(paths: string[]): Promise<void> {
  if (paths.length === 0) return;
  const where = recycleBin() ? "bin" : "trash";
  const how = paths.length === 1 ? "one" : "many";
  const asked = t(`delete-confirm-${where}-${how}`, { count: formatCount(paths.length) });
  const { ask } = await import("@tauri-apps/plugin-dialog");
  if (!(await ask(`${asked}\n\n${deleteNames(paths)}`, { kind: "warning" }))) return;
  try {
    await files.remove(paths);
  } catch (e) {
    toastStore.error(String(e), e);
  }
  // What went is in the history now, even when the delete stopped partway:
  // read it again, as a rename does, or Edit › Undo has nothing to undo.
  await opsStore.refresh();
  selectionStore.clear();
  await resultsStore.run(queryStore.source);
}
