// Keyboard shortcut → CommandId table. `mod` resolves to Ctrl on Win/Linux,
// Cmd on macOS at runtime via `isMac()`.

import type { CommandId } from "./ids";

export interface Shortcut {
  /** Lowercase key name (KeyboardEvent.key.toLowerCase() or .code). */
  key: string;
  mod?: boolean; // mod = Ctrl on Win/Linux, Cmd on macOS
  shift?: boolean;
  alt?: boolean;
  ctrl?: boolean; // explicit Ctrl regardless of platform
}

export interface Binding {
  shortcut: Shortcut;
  command: CommandId;
  /** Runs once a press: a key held down does not repeat it (Build 10: a held Ctrl+N would open
   *  a window at every repeat of the key). */
  once?: boolean;
}

// PRD §8.28 shortcut table.
export const BINDINGS: Binding[] = [
  // File
  { shortcut: { key: "n", mod: true }, command: "file.new_window", once: true },
  { shortcut: { key: "o", mod: true }, command: "file.open_file_list" },
  { shortcut: { key: "w", mod: true }, command: "file.close" },
  { shortcut: { key: "s", mod: true }, command: "file.export_results" },
  { shortcut: { key: "q", mod: true }, command: "file.exit" },
  // Edit
  { shortcut: { key: "x", mod: true }, command: "edit.cut" },
  { shortcut: { key: "c", mod: true }, command: "edit.copy" },
  { shortcut: { key: "v", mod: true }, command: "edit.paste" },
  { shortcut: { key: "a", mod: true }, command: "edit.select_all" },
  // View
  { shortcut: { key: "p", alt: true }, command: "view.preview" },
  { shortcut: { key: "1", mod: true, shift: true }, command: "view.thumbs.xl" },
  { shortcut: { key: "2", mod: true, shift: true }, command: "view.thumbs.l" },
  { shortcut: { key: "3", mod: true, shift: true }, command: "view.thumbs.m" },
  { shortcut: { key: "6", mod: true, shift: true }, command: "view.details" },
  { shortcut: { key: "1", alt: true }, command: "view.window_size.small" },
  { shortcut: { key: "2", alt: true }, command: "view.window_size.medium" },
  { shortcut: { key: "3", alt: true }, command: "view.window_size.large" },
  { shortcut: { key: "4", alt: true }, command: "view.window_size.auto" },
  { shortcut: { key: "=", mod: true }, command: "view.zoom.in" },
  { shortcut: { key: "-", mod: true }, command: "view.zoom.out" },
  { shortcut: { key: "0", mod: true }, command: "view.zoom.reset" },
  { shortcut: { key: "1", mod: true }, command: "view.sort.name" },
  { shortcut: { key: "2", mod: true }, command: "view.sort.path" },
  { shortcut: { key: "3", mod: true }, command: "view.sort.size" },
  { shortcut: { key: "4", mod: true }, command: "view.sort.ext" },
  { shortcut: { key: "5", mod: true }, command: "view.sort.type" },
  { shortcut: { key: "6", mod: true }, command: "view.sort.modified" },
  { shortcut: { key: "8", mod: true }, command: "view.sort.attributes" },
  { shortcut: { key: "l", mod: true, shift: true }, command: "view.sort.length" },
  { shortcut: { key: "F5" }, command: "view.refresh" },
  // Search
  { shortcut: { key: "i", mod: true }, command: "search.match_case" },
  { shortcut: { key: "b", mod: true }, command: "search.match_whole_word" },
  { shortcut: { key: "u", mod: true }, command: "search.match_path" },
  { shortcut: { key: "m", mod: true }, command: "search.match_diacritics" },
  { shortcut: { key: "r", mod: true }, command: "search.enable_regex" },
  // SRC-M02 claims Ctrl+Shift+F ("find within found") as the roadmap
  // specifies; Organize Filters moves to Ctrl+Shift+O, which was free.
  { shortcut: { key: "f", mod: true, shift: true }, command: "search.within_results" },
  { shortcut: { key: "o", mod: true, shift: true }, command: "search.organize_filters" },
  // SRC-M16 undo/redo for file operations. Nothing else claimed Ctrl+Z;
  // the search box is a plain input, so the browser still handles text
  // undo inside it and these only fire on the results surface.
  { shortcut: { key: "z", mod: true }, command: "edit.undo" },
  { shortcut: { key: "z", mod: true, shift: true }, command: "edit.redo" },
  // SRC-M15 bulk rename — F2 is the platform convention for rename.
  { shortcut: { key: "F2" }, command: "edit.bulk_rename" },
  // Bookmarks
  { shortcut: { key: "d", mod: true }, command: "bookmarks.add" },
  { shortcut: { key: "b", mod: true, shift: true }, command: "bookmarks.organize" },
  // Tools — Ctrl+, on Win/Linux to dodge the browser Print collision (M9 fix);
  // macOS keeps Cmd+, per HIG via the `mod` substitution.
  { shortcut: { key: ",", mod: true }, command: "tools.options" },
  // Help
  { shortcut: { key: "F1" }, command: "help.help" },
  { shortcut: { key: "F1", mod: true }, command: "help.about" }
];

export function isMac(): boolean {
  if (typeof navigator === "undefined") return false;
  const p = (navigator.platform || "").toLowerCase();
  return p.includes("mac");
}

/** Whether the key event runs `binding`: its shortcut, and not a held key's repeat of a once-only one. */
/**
 * What a text field does for itself: in a field, the field's own undo,
 * redo, cut, copy, paste and select all win. Ctrl+Z in the search box undid
 * the last delete or rename on disk (Gemini's review, B-39).
 */
const FIELD_OWNS = new Set<string>([
  "edit.undo",
  "edit.redo",
  "edit.cut",
  "edit.copy",
  "edit.paste",
  "edit.select_all",
]);

/** Does the app take this key for `binding`? Not a field's own editing keys while typing in one. */
export function claimsKey(ev: KeyboardEvent, binding: Binding, inTextEntry: boolean): boolean {
  if (!shortcutMatches(ev, binding.shortcut)) return false;
  return !(inTextEntry && FIELD_OWNS.has(binding.command));
}

export function bindingRuns(ev: KeyboardEvent, binding: Binding): boolean {
  return shortcutMatches(ev, binding.shortcut) && !(ev.repeat && binding.once === true);
}

export function shortcutMatches(ev: KeyboardEvent, sc: Shortcut): boolean {
  const key = (ev.key || "").toLowerCase();
  const wantKey = sc.key.toLowerCase();
  // A digit by its key's place too: with Shift it types a symbol (`!` for
  // 1), so Ctrl+Shift+1 never matched (B-39).
  const digit = /^[0-9]$/.test(wantKey) && ev.code.toLowerCase() === `digit${wantKey}`;
  if (key !== wantKey && ev.code.toLowerCase() !== wantKey && !digit) return false;
  const mac = isMac();
  const wantMod = sc.mod === true;
  const modPressed = mac ? ev.metaKey : ev.ctrlKey;
  if (wantMod !== modPressed) return false;
  // M23 fix: every modifier must match exactly. Absence in the spec means
  // "must NOT be pressed" — otherwise Ctrl+Shift+1 matched both
  // `view.thumbs.xl` AND `view.sort.name` and ordering decided the winner.
  const wantShift = sc.shift === true;
  if (wantShift !== ev.shiftKey) return false;
  const wantAlt = sc.alt === true;
  if (wantAlt !== ev.altKey) return false;
  // Explicit ctrl: only check when set; mod has already covered the
  // platform-aware Ctrl/⌘ case above.
  if (sc.ctrl !== undefined && ev.ctrlKey !== sc.ctrl) return false;
  return true;
}

export function formatShortcut(sc: Shortcut): string {
  const parts: string[] = [];
  if (sc.mod) parts.push(isMac() ? "⌘" : "Ctrl");
  if (sc.ctrl && !sc.mod) parts.push("Ctrl");
  if (sc.shift) parts.push(isMac() ? "⇧" : "Shift");
  if (sc.alt) parts.push(isMac() ? "⌥" : "Alt");
  parts.push(sc.key.length === 1 ? sc.key.toUpperCase() : sc.key);
  return parts.join(isMac() ? "" : "+");
}
