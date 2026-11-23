// Build 10 (TASK-056): which of the app's windows this page is. The first window (`main`) is the
// one the global hotkey and a `freally://` link bring forward; File › New Search Window opens
// others (`search-1`, `search-2`, …), each its own search and results over the same index.

import { getCurrentWindow } from "@tauri-apps/api/window";

/** The label the shell gives each search window: the prefix, then a number. */
export const SEARCH_WINDOW_PREFIX = "search-";

export type WindowRole = "main" | "search";

/** The role of the window whose label is `label`. */
export function roleOf(label: string): WindowRole {
  return label.startsWith(SEARCH_WINDOW_PREFIX) ? "search" : "main";
}

/** This page's window's role: `main` wherever no window can be asked (a test, a browser). */
export function windowRole(): WindowRole {
  try {
    return roleOf(getCurrentWindow().label);
  } catch {
    return "main";
  }
}
