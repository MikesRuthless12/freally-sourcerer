// Sort store — mirrors the View → Sort by submenu state. Toggling a column
// header cycles asc → desc on the same column or jumps to a new column.

import type { ColumnId, QueryHit } from "../ipc/types";
import { propertyKeyOf } from "../properties";
import { naturalCompare } from "../util/natural";
import { attributeLetters } from "../util/attributes";
import { settingsStore } from "./settings.svelte";
import { runHistoryStore } from "./run_history.svelte";

// Build 10 (TASK-056): Attributes and Length sort by what they say; LUFS left the menu.
// Build 11 (TASK-060): Run Count and Date Run, from the app's run history.
export type SortField = ColumnId | "attributes" | "length" | "similarity" | "run_count" | "run_date";
export type SortOrder = "asc" | "desc";

class SortStore {
  field = $state<SortField>("name");
  order = $state<SortOrder>("asc");

  toggle(field: SortField) {
    if (this.field === field) {
      this.order = this.order === "asc" ? "desc" : "asc";
    } else {
      this.field = field;
      this.order = "asc";
    }
  }

  setField(field: SortField) {
    this.field = field;
  }

  setOrder(order: SortOrder) {
    this.order = order;
  }

  /** The property values the field sorts by, which the search must ask the daemon for. */
  get propertyKeys(): string[] {
    return this.field === "length" ? ["duration"] : [];
  }

  /** Sorted view of a lens's hits. */
  applied(hits: QueryHit[]): QueryHit[] {
    const dir = this.order === "asc" ? 1 : -1;
    const sorted = [...hits].sort((a, b) => dir * compare(a, b, this.field, dir));
    return sorted;
  }
}

/** SRC-M24 — every string column goes through the same comparator, so
 *  "natural sort" does not quietly mean "only the name column". Off by
 *  setting, in which case this is exactly the `localeCompare` that
 *  shipped before. */
function text(a: string, b: string): number {
  return settingsStore.state.natural_sort === false
    ? a.localeCompare(b)
    : naturalCompare(a, b);
}

function compare(a: QueryHit, b: QueryHit, field: SortField, dir: number): number {
  switch (field) {
    case "name": return text(a.name, b.name);
    case "path": return text(a.path, b.path);
    case "size": return a.size - b.size;
    case "modified": return a.modified_ms - b.modified_ms;
    case "type": return text(a.type, b.type);
    case "ext": return text(a.ext, b.ext);
    case "similarity": return b.score - a.score;
    // Build 10 (TASK-056): what View › Sort by says, never the name in their place.
    case "attributes": return text(attributeLetters(a.attrs), attributeLetters(b.attrs));
    case "length": return compareProperty(a, b, "duration", dir);
    // Build 11 (TASK-060): a file never opened from the app has run no times, and has no date run.
    case "run_count": return (runHistoryStore.of(a.path)?.count ?? 0) - (runHistoryStore.of(b.path)?.count ?? 0);
    case "run_date": return compareMaybe(runHistoryStore.of(a.path)?.last_ms, runHistoryStore.of(b.path)?.last_ms, a, b, dir);
    default: {
      // SRC-N06. A property column sorts on the value the daemon sent for it.
      const key = propertyKeyOf(field);
      return key === null ? text(a.name, b.name) : compareProperty(a, b, key, dir);
    }
  }
}

/** Two hits by the property `key` the daemon sent. Rows without it sort last whichever way the
 *  arrow points: "no camera model" is not a small camera model. */
function compareProperty(a: QueryHit, b: QueryHit, key: string, dir: number): number {
  return compareMaybe(a.props?.[key], b.props?.[key], a, b, dir);
}

/** Two hits by values either may lack (`av` is `a`'s, `bv` is `b`'s): a hit without one sorts
 *  last whichever way the arrow points, two without by name. */
function compareMaybe(av: unknown, bv: unknown, a: QueryHit, b: QueryHit, dir: number): number {
  if (av === undefined && bv === undefined) return text(a.name, b.name);
  // `dir`, not `1`. The caller multiplies this answer by `dir`, so a
  // fixed `1` here meant "last" ascending and *first* descending —
  // a page of blanks where the largest values should be. `dir * dir`
  // is 1 either way, which is what "last whichever way the arrow
  // points" actually requires.
  if (av === undefined) return dir;
  if (bv === undefined) return -dir;
  if (typeof av === "number" && typeof bv === "number") return av - bv;
  return text(String(av), String(bv));
}

// The results store now imports *this* module (its `visibleHits` applies
// the sort), so the old `void resultsStore` touch has to go: it ran at
// module scope and would read an uninitialised binding whenever the
// results store happened to be evaluated first.
export const sortStore = new SortStore();
