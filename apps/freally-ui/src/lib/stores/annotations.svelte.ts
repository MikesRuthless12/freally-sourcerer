// Build 8 (TASK-044 to TASK-046): what a person gives their files, kept by
// the indexer beside its index, never in the files.
//
// Holds the tags and collections in use (the sidebar and the dialogs read
// them) and which dialog is open on which files. Every edit asks the
// indexer, reads the listing again, and searches again when the search on
// screen asks about tags, notes or collections, so it shows the change at
// once; any other search keeps its results and its selection.

import * as ipc from "../ipc/annotations";
import type { CollectionCount, FileAnnotations, TagCount } from "../ipc/annotations";
import { t } from "../i18n/t";
import { queryStore } from "./query.svelte";
import { resultsStore } from "./results.svelte";
import { toastStore } from "./toast.svelte";

export type AnnotationEdit =
  | { kind: "tags"; paths: string[]; files: FileAnnotations[] }
  | { kind: "note"; path: string; name: string; note: string }
  | { kind: "collection-new"; paths: string[] }
  | { kind: "collection-rename"; name: string };

/** Whether `source` asks about what a person gave their files. */
export function asksAboutAnnotations(source: string): boolean {
  return /(^|[\s(!|])(tag|note|collection):/i.test(source);
}

/** Tags typed into one box: split at commas, trimmed, empty ones dropped,
 *  each once (without regard to case), as first typed. */
export function parseTags(typed: string): string[] {
  const out: string[] = [];
  for (const part of typed.split(",")) {
    const tag = part.trim();
    if (tag && !out.some((t) => t.toLowerCase() === tag.toLowerCase())) out.push(tag);
  }
  return out;
}

class AnnotationsStore {
  tags = $state<TagCount[]>([]);
  collections = $state<CollectionCount[]>([]);
  editing = $state<AnnotationEdit | null>(null);

  /** Read the tags and collections in use. The indexer may still be
   *  starting: an empty list is the right thing to show until it answers. */
  async refresh() {
    try {
      const listing = await ipc.get([]);
      this.tags = listing.tags;
      this.collections = listing.collections;
    } catch {
      /* not yet */
    }
  }

  /** As `refresh`, retried briefly while the indexer starts. */
  async hydrate() {
    for (let attempt = 0; attempt < 20; attempt++) {
      try {
        const listing = await ipc.get([]);
        this.tags = listing.tags;
        this.collections = listing.collections;
        return;
      } catch {
        await new Promise((r) => setTimeout(r, 500));
      }
    }
  }

  /** What each of `paths` carries. */
  async of(paths: string[]): Promise<FileAnnotations[]> {
    return (await ipc.get(paths)).files;
  }

  async openTags(paths: string[]) {
    this.editing = { kind: "tags", paths, files: await this.of(paths) };
  }

  async openNote(path: string, name: string) {
    const [file] = await this.of([path]);
    this.editing = { kind: "note", path, name, note: file?.note ?? "" };
  }

  openNewCollection(paths: string[]) {
    this.editing = { kind: "collection-new", paths };
  }

  openRenameCollection(name: string) {
    this.editing = { kind: "collection-rename", name };
  }

  close() {
    this.editing = null;
  }

  /** Run an edit, then bring the lists and the results up to date. The
   *  indexer's reason is shown when it refuses. */
  private async edit(work: () => Promise<void>, said: string): Promise<boolean> {
    try {
      await work();
    } catch (e) {
      toastStore.error(t("annotation-failed", { error: String(e) }), e);
      return false;
    }
    await this.refresh();
    if (asksAboutAnnotations(queryStore.source)) await resultsStore.run(queryStore.source);
    toastStore.show(said);
    return true;
  }

  editTags(paths: string[], add: string[], remove: string[]) {
    return this.edit(
      () => ipc.editTags(paths, add, remove),
      paths.length === 1
        ? t("toast-tags-saved-one")
        : t("toast-tags-saved-many", { count: paths.length })
    );
  }

  setNote(path: string, note: string) {
    return this.edit(
      () => ipc.setNote(path, note),
      note.trim() ? t("toast-note-saved") : t("toast-note-removed")
    );
  }

  addToCollection(name: string, paths: string[]) {
    return this.edit(
      () => ipc.collectionAdd(name, paths),
      t("toast-added-to-collection", { count: paths.length, name })
    );
  }

  removeFromCollection(name: string, paths: string[]) {
    return this.edit(
      () => ipc.collectionRemove(name, paths),
      t("toast-removed-from-collection", { count: paths.length, name })
    );
  }

  renameCollection(from: string, to: string) {
    return this.edit(
      () => ipc.collectionRename(from, to),
      t("toast-collection-renamed", { name: to })
    );
  }

  /** Delete a collection, asked first. Its files are untouched. */
  async deleteCollection(name: string) {
    const { ask } = await import("@tauri-apps/plugin-dialog");
    if (!(await ask(t("collection-delete-confirm", { name }), { kind: "warning" }))) return false;
    return this.edit(
      () => ipc.collectionDelete(name),
      t("toast-collection-deleted", { name })
    );
  }
}

export const annotationsStore = new AnnotationsStore();
