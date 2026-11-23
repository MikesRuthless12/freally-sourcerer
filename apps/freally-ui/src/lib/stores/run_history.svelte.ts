// Build 11 (TASK-060): each file's runs from the app, what View › Sort by › Run Count and Date Run
// sort by. The app records a run when a result is opened (never in Privacy Mode or with Run
// History off) and tells every window (`run-history-changed`), which reads the history again.

import * as ipc from "../ipc/run_history";
import type { Run } from "../ipc/types";

class RunHistoryStore {
  /** Replaced whole on each read, never changed in place: the sort reads it per comparison. */
  runs = $state.raw<Record<string, Run>>({});

  async hydrate() {
    try {
      this.runs = await ipc.get();
    } catch (e) {
      console.warn("[run history] reading it failed:", e);
    }
  }

  of(path: string): Run | undefined {
    return this.runs[path];
  }

  /** Options › History › Clear Now. */
  async clear() {
    await ipc.clear();
    this.runs = {};
  }
}

export const runHistoryStore = new RunHistoryStore();
