// Build 9 (TASK-052): monitors, a search the indexer keeps watching.

import { call } from "./client";
import { searchOptsWire, type RunOpts } from "./query";
import type { SnapshotFile } from "./snapshots";

export interface MonitorItem {
  name: string;
  source: string;
  filter: string;
  /** Files found since it was last opened. */
  new: number;
  /** Privacy Mode is on: it counts nothing. */
  paused: boolean;
}

/** The files new to a monitor; the list cut at 5,000, its count whole. */
export interface MonitorOpened {
  monitor: { name: string; source: string; filter: string };
  count: number;
  new: SnapshotFile[];
}

/** Keep watching a search, asked as the search itself is (`searchRequest`). */
export function add(name: string, source: string, opts: RunOpts): Promise<unknown> {
  return call("monitors_add", {
    name,
    source,
    filter: opts.filter ?? "",
    strictEverything: opts.strict_everything ?? false,
    searchOpts: searchOptsWire(opts.search_opts),
    naturalSort: opts.natural_sort ?? true
  });
}

export function list(): Promise<MonitorItem[]> {
  return call<MonitorItem[]>("monitors_list");
}

export function open(name: string): Promise<MonitorOpened> {
  return call<MonitorOpened>("monitors_open", { name });
}

export function remove(name: string): Promise<{ deleted: boolean }> {
  return call<{ deleted: boolean }>("monitors_delete", { name });
}
