// Multi-select type filter (Audio / Video / Image / Document / Executable /
// Archive / Folder). Backs the chip row + Search menu's filter section.
//
// Semantics:
//   - Empty set OR full set  =  no type restriction ("Everything")
//   - 1 type                 =  e.g. `audio:` prefix
//   - 2+ types               =  `(audio: OR video: …)` group
//
// "Everything" appears checked when every individual type is checked, so a
// click on Everything toggles between all-selected and none-selected.

export type TypeFilterId =
  | "audio"
  | "video"
  | "picture"
  | "document"
  | "executable"
  | "compressed"
  | "folder";

export const ALL_TYPE_FILTERS: TypeFilterId[] = [
  "audio",
  "video",
  "picture",
  "document",
  "executable",
  "compressed",
  "folder",
];

const TOKEN: Record<TypeFilterId, string> = {
  audio: "audio:",
  video: "video:",
  picture: "picture:",
  document: "document:",
  executable: "exec:",
  compressed: "archive:",
  // Folders by their attribute. Never `folder:`: this parser reads that as
  // "in a folder named…" (`parent:`), and empty it matches every file, so
  // any set of kinds that held Folder filtered nothing (found 2026-11-17).
  folder: "attrib:D",
};

class TypeFilterStore {
  // Default: everything-mode (full set). Matches the user's mental model
  // where opening the Search menu shows a checkmark next to "Everything".
  selected = $state<Set<TypeFilterId>>(new Set(ALL_TYPE_FILTERS));

  has(id: TypeFilterId): boolean {
    return this.selected.has(id);
  }

  isNoneSelected(): boolean {
    return this.selected.size === 0;
  }

  isAllSelected(): boolean {
    return this.selected.size === ALL_TYPE_FILTERS.length;
  }

  // "Everything" is checked only when every individual type is in the set.
  // Deselect any one type and "Everything" loses its checkmark too.
  isEverythingChecked(): boolean {
    return this.selected.size === ALL_TYPE_FILTERS.length;
  }

  /** Resolves once the new set is in place: a search started after it
   *  asks for the kinds the press chose (found 2026-11-17: it asked for
   *  the set before the press when the press narrowed to one kind). */
  async toggle(id: TypeFilterId): Promise<void> {
    const next = new Set(this.selected);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    // SRC-N06 — narrowing to exactly one kind swaps in that kind's
    // automatic column set: Pictures shows dimensions, Video shows
    // duration and resolution.
    //
    // Only on the way *down* to one kind. Applying a layout every time
    // the set changed would fight a user who had just picked their own
    // columns, and there is no sensible layout for "audio and archives".
    //
    // Applied *before* `selected` is assigned, because that assignment
    // is what drives the re-query, and the query reads
    // `columnsStore.propertyKeys` synchronously. Adding the columns
    // after the fact asked the daemon for the previous set, so the new
    // columns rendered blank until some unrelated keystroke searched
    // again. `finally`, so a layout that fails still lets the filter
    // through: the chip is the thing the user clicked.
    if (next.size === 1) {
      try {
        await this.applyAutoLayout([...next][0]!);
      } finally {
        this.selected = next;
      }
    } else {
      this.selected = next;
    }
  }

  /** The registry name a filter chip maps to. `picture` is the chip;
   *  `image` is what the property registry and the quick filter call
   *  it, and one of the two had to give. */
  private layoutKind(id: TypeFilterId): string {
    return id === "picture" ? "image" : id === "compressed" ? "archive" : id;
  }

  private async applyAutoLayout(id: TypeFilterId) {
    // Imported lazily: this store is constructed at module load, and
    // the columns store reads settings, which are not hydrated yet.
    const { columnsStore } = await import("./columns.svelte");
    try {
      await columnsStore.applyAutoLayout(this.layoutKind(id));
    } catch (e) {
      // A column layout is a convenience. Failing to apply one must not
      // take the filter click with it.
      console.warn("[type-filter] auto layout failed:", e);
    }
  }

  // Click "Everything": when all are selected, clear them; otherwise
  // restore the full set. Acts as a select-all / deselect-all toggle.
  toggleEverything() {
    this.selected = this.isEverythingChecked() ? new Set() : new Set(ALL_TYPE_FILTERS);
  }

  /** Replace the entire set with the given ids. Unknown ids are ignored
   *  so an older bookmark whose persisted ids don't all exist anymore
   *  still loads safely. */
  setFromIds(ids: string[]) {
    const valid = new Set<TypeFilterId>();
    for (const id of ids) {
      if ((ALL_TYPE_FILTERS as string[]).includes(id)) {
        valid.add(id as TypeFilterId);
      }
    }
    this.selected = valid;
  }

  /** Snapshot the current set as an array — what gets persisted to a
   *  bookmark. Order is the canonical ALL_TYPE_FILTERS order for
   *  deterministic JSON output. */
  toIds(): TypeFilterId[] {
    return ALL_TYPE_FILTERS.filter((id) => this.selected.has(id));
  }

  /** Parser-level fragment for the active selection.
   *  Empty string when no filter should be applied. */
  toQueryFragment(): string {
    const n = this.selected.size;
    if (n === 0 || n === ALL_TYPE_FILTERS.length) return "";
    const tokens = ALL_TYPE_FILTERS.filter((id) => this.selected.has(id)).map(
      (id) => TOKEN[id],
    );
    if (tokens.length === 1) return tokens[0]!;
    return `(${tokens.join(" OR ")})`;
  }
}

export const typeFilterStore = new TypeFilterStore();
