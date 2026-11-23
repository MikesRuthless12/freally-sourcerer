// Build 9 (TASK-051): snapshots, kept and compared by the indexer.

import { call } from "./client";
import { searchOptsWire, type RunOpts } from "./query";

export interface SnapshotInfo {
  name: string;
  /** The search it was taken from, and the kinds it was narrowed to. */
  source: string;
  filter: string;
  taken_ms: number;
  count: number;
}

export interface SnapshotFile {
  path: string;
  size: number;
  mtime_ns: number;
}

/** What changed since a snapshot; each list cut at 5,000, its count whole. */
export interface SnapshotComparison {
  snapshot: SnapshotInfo;
  counts: { added: number; gone: number; changed: number };
  added: SnapshotFile[];
  gone: SnapshotFile[];
  changed: SnapshotFile[];
}

/** Keep what a search finds now, asked as the search itself is (`searchRequest`). */
export function take(name: string, source: string, opts: RunOpts): Promise<SnapshotInfo> {
  return call<SnapshotInfo>("snapshots_take", {
    name,
    source,
    filter: opts.filter ?? "",
    strictEverything: opts.strict_everything ?? false,
    searchOpts: searchOptsWire(opts.search_opts),
    naturalSort: opts.natural_sort ?? true
  });
}

export function list(): Promise<SnapshotInfo[]> {
  return call<SnapshotInfo[]>("snapshots_list");
}

export function compare(name: string): Promise<SnapshotComparison> {
  return call<SnapshotComparison>("snapshots_compare", { name });
}

export function remove(name: string): Promise<{ deleted: boolean }> {
  return call<{ deleted: boolean }>("snapshots_delete", { name });
}
