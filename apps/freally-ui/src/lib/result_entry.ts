// One result on screen behaves the same whether it is drawn as a row (View › Details) or as a
// tile (View › Extra Large, Large and Medium Thumbnails, Build 10): a click selects it, a double
// click or Enter opens it, the right button opens its result menu, and the pointer resting on it
// opens the hover preview. Spread the handlers onto the element that draws the entry.

import type { QueryHit } from "./ipc/types";
import { selectionStore } from "./stores/selection.svelte";
import { contextMenuStore } from "./stores/context_menu.svelte";
import { hoverPeekStore } from "./stores/hover_peek.svelte";
import { registry } from "./commands/registry.svelte";
import * as files from "./ipc/files";
import { t } from "./i18n/t";
import { toastStore } from "./stores/toast.svelte";

/** Whether the entry is a folder (the directory attribute). */
export function isFolder(hit: QueryHit): boolean {
  return ((hit.attrs ?? 0) & 0x10) !== 0;
}

/** Build 13 (TASK-071): a row another PC found is that PC's file, never opened or previewed
 *  here (the app refuses it too, `remote::local_files_only`); said, instead of failing. */
function onAnotherPc(hit: QueryHit): boolean {
  if (!hit.remote) return false;
  toastStore.show(t("remote-open-there", { name: hit.name, pc: hit.remote }));
  return true;
}

/** The handlers for the entry `hitOf()` names, read at each event so a reused element follows it. */
export function entryHandlers(hitOf: () => QueryHit) {
  // The hover preview: the pointer resting on the file's entry, anywhere on it, opens a square
  // beside it after a second and a half (the owner, 2026-11-18: "if you hover over a file's entry
  // for more than 1.5 seconds, then it gets a preview"). A folder, or a file on a drive that is
  // not plugged in, has nothing to read.
  const peekable = () => {
    const hit = hitOf();
    return !isFolder(hit) && !hit.volume_offline && !hit.remote;
  };
  const onPointerOnEntry = (ev: PointerEvent) => {
    if (!peekable()) return;
    const hit = hitOf();
    hoverPeekStore.rest({ path: hit.path, name: hit.name, ext: hit.ext ?? "" }, ev.clientX, ev.clientY);
  };

  return {
    onclick(ev: MouseEvent) {
      const hit = hitOf();
      if (ev.metaKey || ev.ctrlKey) {
        selectionStore.toggle(hit.file_id);
      } else {
        selectionStore.clear();
        selectionStore.toggle(hit.file_id);
      }
    },
    async ondblclick() {
      const hit = hitOf();
      if (onAnotherPc(hit)) return;
      await files.open(hit.path);
    },
    oncontextmenu(ev: MouseEvent) {
      ev.preventDefault();
      const hit = hitOf();
      // Right-clicking outside the current selection retargets it, the way every file manager
      // behaves — otherwise the verbs would act on entries the user can't see they picked.
      if (!selectionStore.has(hit.file_id)) {
        selectionStore.clear();
        selectionStore.toggle(hit.file_id);
      }
      contextMenuStore.openAt(ev, hit);
    },
    onpointerover: onPointerOnEntry,
    onpointermove: onPointerOnEntry,
    onpointerout(ev: PointerEvent) {
      const entry = ev.currentTarget as Element;
      if (peekable() && !entry.contains(ev.relatedTarget as Node | null)) hoverPeekStore.leave();
    },
    async onkeydown(ev: KeyboardEvent) {
      const hit = hitOf();
      if (ev.key === "Enter") {
        if (onAnotherPc(hit)) return;
        if (ev.metaKey || ev.ctrlKey) await files.reveal(hit.path);
        else await files.open(hit.path);
      } else if (ev.key === "c" && (ev.metaKey || ev.ctrlKey)) {
        ev.preventDefault();
        // Route through the registry so the per-control wiring test covers this path the same
        // way as the Edit menu.
        await registry.run("edit.advanced.copy_filename");
      }
    }
  };
}
