import { call } from "./client";
import type { PreviewPayload } from "./types";

export function open(path: string): Promise<void> {
  return call<void>("files_open", { path });
}

export function reveal(path: string): Promise<void> {
  return call<void>("files_reveal", { path });
}

/** The app's own log folder, opened by the app (S-40). */
export function openLogFolder(): Promise<void> {
  return call<void>("logs_open_folder");
}

export function copyPath(paths: string[]): Promise<void> {
  return call<void>("files_copy_path", { paths });
}

export function copyName(paths: string[]): Promise<void> {
  return call<void>("files_copy_name", { paths });
}

export function remove(paths: string[]): Promise<void> {
  return call<void>("files_delete", { paths });
}

/** The thumbnail the system draws for `path`, fitted inside `size` px; null where it has none. */
export function thumbnail(path: string, size: number): Promise<string | null> {
  return call<string | null>("files_thumbnail", { path, size });
}

export function preview(path: string): Promise<PreviewPayload> {
  return call<PreviewPayload>("files_preview", { path });
}

export function copyText(text: string): Promise<void> {
  return call<void>("files_copy_text", { text });
}

/// Records the path as user-chosen so subsequent file-ops commands pass
/// the security gate. `PreviewPane` invokes this right before calling
/// `preview()` — the user just clicked the row, which is a legitimate
/// trust signal. Re-exported from the `files` namespace for ergonomics;
/// the canonical implementation also lives in `bookmarks.ts`.
export function whitelistUserChosen(path: string): Promise<void> {
  return call<void>("files_whitelist_user_chosen", { path });
}

/** SRC-M19 — macOS only; rejects elsewhere. */
export function quickLookNative(path: string): Promise<void> {
  return call<void>("quick_look_native", { path });
}
