// Build 11 (TASK-060): the run history the app keeps (`src-tauri/src/run_history.rs`). A run is
// recorded by the app itself when a result is opened; the page only reads it and clears it.

import { call } from "./client";
import type { Run } from "./types";

export function get(): Promise<Record<string, Run>> {
  return call<Record<string, Run>>("run_history_get");
}

export function clear(): Promise<void> {
  return call<void>("run_history_clear");
}
