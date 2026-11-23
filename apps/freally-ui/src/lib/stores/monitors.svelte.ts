// Build 9 (TASK-052): monitors, a search the indexer keeps watching. The
// list and its counts are asked for as the index state is (`index_state`'s
// poll); the indexer works a count out again only when the index changed.
// A count that grows while the window is open says so in a toast; opening a
// monitor lists its new files and marks them seen.

import * as ipcMonitors from "../ipc/monitors";
import type { MonitorItem, MonitorOpened } from "../ipc/monitors";
import { searchRequest } from "./results.svelte";
import { queryStore } from "./query.svelte";
import { toastStore } from "./toast.svelte";
import { t } from "../i18n/t";

class MonitorsStore {
  items = $state<MonitorItem[]>([]);
  /** The monitor last opened and what was new to it. */
  opened = $state<MonitorOpened | null>(null);
  /** Why the last action was refused, as the indexer said it. */
  refused = $state("");

  /** Ask the indexer again; a count that grew is said in a toast. */
  async refresh(): Promise<void> {
    let next: MonitorItem[];
    try {
      next = await ipcMonitors.list();
    } catch {
      // The indexer not ready yet, or a shared one: no monitors to show.
      return;
    }
    for (const m of next) {
      const before = this.items.find((i) => i.name === m.name);
      // A paused monitor reads 0: its count coming back is not news.
      if (before?.paused) continue;
      if (m.new > (before?.new ?? 0)) toastStore.show(t("monitors-toast", { name: m.name, count: m.new }));
    }
    this.items = next;
  }

  /** Watch the search on screen under `name`. */
  async add(name: string): Promise<boolean> {
    const request = searchRequest(queryStore.source);
    if (!request || !name.trim()) return false;
    try {
      await ipcMonitors.add(name.trim(), request.source, request.opts);
      this.refused = "";
    } catch (e) {
      this.refused = t("monitors-refused", { reason: String(e) });
      return false;
    }
    await this.refresh();
    return true;
  }

  async open(name: string): Promise<void> {
    try {
      this.opened = await ipcMonitors.open(name);
      this.refused = "";
    } catch (e) {
      this.refused = t("monitors-refused", { reason: String(e) });
    }
    await this.refresh();
  }

  async remove(name: string): Promise<void> {
    try {
      await ipcMonitors.remove(name);
      if (this.opened?.monitor.name === name) this.opened = null;
    } catch (e) {
      this.refused = t("monitors-refused", { reason: String(e) });
    }
    await this.refresh();
  }
}

export const monitorsStore = new MonitorsStore();
