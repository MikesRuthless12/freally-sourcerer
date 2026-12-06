// App bootstrap — registers every CommandId with a real handler, hydrates
// stores, and binds the global keyboard listener. Importing this module
// is what wires the UI for use.

import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";

import { registry } from "./commands/registry.svelte";
import type { CommandId } from "./commands/ids";
import { COMMAND_IDS, isCommandId } from "./commands/ids";
import { BINDINGS, bindingRuns, claimsKey, shortcutMatches } from "./commands/shortcuts";
import { settingsStore } from "./stores/settings.svelte";
import { themeStore } from "./stores/theme.svelte";
import { indexStateStore } from "./stores/index_state.svelte";
import { annotationsStore } from "./stores/annotations.svelte";
import { bookmarksStore } from "./stores/bookmarks.svelte";
import { queryStore } from "./stores/query.svelte";
import { resultsStore } from "./stores/results.svelte";
import { remoteStore } from "./stores/remote.svelte";
import { selectionStore } from "./stores/selection.svelte";
import { zoomStore } from "./stores/zoom.svelte";
import { sortStore, type SortField } from "./stores/sort.svelte";
import { dialogsStore } from "./stores/dialogs.svelte";
import { windowRole } from "./window_role";
import { searchOptsStore, type SearchOptKey } from "./stores/search_opts.svelte";
import { typeFilterStore, type TypeFilterId } from "./stores/type_filter.svelte";
import { applyFontsAndColors } from "./stores/fonts_apply.svelte";
import { settingsDialog } from "./stores/settings_dialog.svelte";
import { fileListStore } from "./stores/file_list.svelte";
import { refineStore } from "./stores/refine.svelte";
import { toastStore } from "./stores/toast.svelte";
import { renameStore, opsStore } from "./stores/rename.svelte";
import { quickLookStore } from "./stores/quicklook.svelte";
import { runHistoryStore } from "./stores/run_history.svelte";
import { loadHistoryAndPrivacy } from "./stores/history.svelte";
import { followLanguage } from "./tray.svelte";
import * as files from "./ipc/files";
import { allButOne, deleteKeyActs } from "./clean_up";
import { deleteToTrash } from "./delete_files";
import * as fileLists from "./ipc/file_lists";
import * as indexIpc from "./ipc/index_api";
import { t } from "./i18n/t";
import { HELP_URLS, openHelp } from "./help_links";
import { folderOf } from "./util/path";

let booted = false;
let keyboardBound = false;
let nativeEventsBound = false;

export async function bootstrap() {
  if (booted) return;
  booted = true;

  await settingsStore.hydrate();
  // Privacy Mode and the history switches before any search (S-26).
  await loadHistoryAndPrivacy();
  await indexStateStore.hydrate();
  await bookmarksStore.hydrate();
  // Build 13 (TASK-071): a second search window searches the PC the first is connected to.
  await remoteStore.hydrate();
  // Build 8: the tags and collections in use, for the sidebar and the
  // result menu. Not awaited: they wait for the indexer, the window doesn't.
  void annotationsStore.hydrate();
  // Build 11 (TASK-060): the runs Sort by › Run Count and Date Run read.
  void runHistoryStore.hydrate();

  // Apply persisted theme + zoom on first paint.
  themeStore.set(settingsStore.state.theme);
  zoomStore.set(settingsStore.state.zoom ?? 1);
  applyFontsAndColors();
  // Restore the persisted window size, if any.
  const ws = (settingsStore.state as unknown as { window_size?: { w: number; h: number } })
    .window_size;
  if (ws && typeof ws.w === "number" && typeof ws.h === "number") {
    try {
      const { LogicalSize } = await import("@tauri-apps/api/window");
      await getCurrentWindow().setSize(new LogicalSize(ws.w, ws.h));
    } catch (e) {
      console.warn("[bootstrap] restore window size failed:", e);
    }
  }

  // Apply RTL layout when locale is Arabic. Phase 12 ships with a
  // single RTL ship-locale (`ar`); when more land, this `endsWith` /
  // table-driven check should grow into a proper rtl-locale list.
  applyRtlForLocale(settingsStore.state.locale ?? "en");

  registerHandlers();
  bindKeyboard();
  await bindNativeEvents();
  bindShutdownHooks();

  // Kick off the initial "Everything" query so first paint isn't empty.
  // resultsStore.run() composes a bare `*` when all type filters are
  // selected and the source is empty (the default boot state), which
  // matches voidtools-Everything behavior. Retries briefly because the
  // daemon may still be in its background canonical-store replay.
  void runInitialEverythingQuery();
}

async function runInitialEverythingQuery() {
  // Poll until results arrive. Crucially, we only fire a fresh `run()`
  // when nothing is in-flight — otherwise the next iteration would
  // cancel its own previous query before the daemon could respond
  // (the `*` query takes ~600 ms on a million-file index).
  for (let attempt = 0; attempt < 60; attempt++) {
    if (resultsStore.batches.length > 0) return;
    if (!resultsStore.running) {
      await resultsStore.run(queryStore.source);
    }
    await new Promise((r) => setTimeout(r, 800));
  }
}

/// RTL ship-locales. Phase 12 has only Arabic; if Hebrew / Persian /
/// Urdu join the ship list, append them here.
const RTL_LOCALES = new Set<string>(["ar"]);

export function applyRtlForLocale(locale: string) {
  if (typeof document === "undefined") return;
  const isRtl = RTL_LOCALES.has(locale);
  document.documentElement.setAttribute("dir", isRtl ? "rtl" : "ltr");
  document.documentElement.setAttribute("lang", locale);
}

function bindShutdownHooks() {
  if (typeof window === "undefined") return;
  window.addEventListener("beforeunload", () => {
    indexStateStore.stop();
  });
}

async function bindNativeEvents() {
  if (nativeEventsBound) return;
  nativeEventsBound = true;
  // Build 10 (TASK-056): every window hears what the shell emits. A menu command belongs to the
  // window in front (on macOS, the one with the focus); the global hotkey and a `freally://` link
  // belong to the first window.
  try {
    // macOS native menu clicks land here.
    await listen<string>("menu-command", async (event) => {
      const id = event.payload;
      if (!isCommandId(id)) return;
      if (!(await getCurrentWindow().isFocused())) return;
      void registry.run(id);
    });

    // Build 11 (TASK-060): a run recorded or cleared, in this window or another.
    await listen("run-history-changed", () => void runHistoryStore.hydrate());

    // Build 13 (TASK-071): another PC connected, disconnected or forgotten, in this window or
    // another: every window searches what the app does (the review found a second window
    // searching this PC while the app refused this PC's files).
    await listen("remote-changed", async () => {
      await remoteStore.hydrate();
      await resultsStore.run(queryStore.source);
    });

    if (windowRole() === "search") return;

    // Build 11 (TASK-061A): the tray icon's menu, in the person's language; its Options… opens
    // them here, in the first window.
    followLanguage();
    await listen("tray-options", () => void registry.run("tools.options"));

    // Global hotkey: focus the search input.
    await listen<string>("hotkey:fired", () => {
      const el = document.querySelector<HTMLInputElement>("[data-testid='search-input']");
      el?.focus();
    });

    // freally:// URL protocol incoming. Phase 11 supports the search shape.
    await listen<string>("url:opened", async (event) => {
      const u = event.payload;
      if (typeof u !== "string" || u.length > 8192) return;
      try {
        const url = new URL(u);
        if (url.protocol !== "freally:") return;
        if (url.hostname === "search" || url.pathname.startsWith("/search")) {
          const q = url.searchParams.get("q") ?? "";
          // Cap the query length defensively even though the Rust side
          // also caps. URL-protocol payloads are an attacker-controlled
          // surface (any webpage can fire one).
          const bounded = q.slice(0, 4096);
          await queryStore.setSource(bounded);
          await resultsStore.run(bounded);
        }
        // freally://bundle/<encoded-path> is parsed but Phase 11 does not
        // resolve bundles (Phase 12 wires it under daemon IPC).
      } catch {
        /* malformed URL — ignore */
      }
    });
  } catch (e) {
    console.warn("[bootstrap] native event listeners failed:", e);
  }
}

function bindKeyboard() {
  if (typeof window === "undefined") return;
  if (keyboardBound) return;
  keyboardBound = true;
  window.addEventListener("keydown", (ev) => {
    if (handleQuickLookKey(ev)) return;
    // Build 7 (TASK-041A): Delete, on the results only (never in a field, a dialog or a menu).
    if (deleteKeyActs(ev)) {
      ev.preventDefault();
      void registry.run("edit.delete");
      return;
    }
    const inField = isTextEntry(ev.target);
    for (const b of BINDINGS) {
      if (shortcutMatches(ev, b.shortcut)) {
        // In a field, its own editing keys are the field's (B-39).
        if (!claimsKey(ev, b, inField)) return;
        ev.preventDefault();
        if (bindingRuns(ev, b)) void registry.run(b.command);
        return;
      }
    }
  });
}

/** Is the user typing into something? */
function isTextEntry(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  if (!el) return false;
  const tag = el.tagName;
  return (
    tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || el.isContentEditable === true
  );
}

/**
 * SRC-M19 — Space / arrows / Escape for Quick Look.
 *
 * Handled here rather than in the component so there is exactly one
 * owner of these keys. Space is the delicate one: it is also a
 * character, so it must never be intercepted while the caret is in a
 * text field — otherwise the search box stops accepting spaces, which
 * is a far worse bug than a missing shortcut.
 *
 * Returns true when the event was consumed.
 */
function handleQuickLookKey(ev: KeyboardEvent): boolean {
  if (ev.ctrlKey || ev.metaKey || ev.altKey) return false;

  if (ev.key === " " || ev.code === "Space") {
    if (isTextEntry(ev.target)) return false;
    ev.preventDefault();
    quickLookStore.toggle();
    return true;
  }
  if (!quickLookStore.open) return false;

  // With the modal open the arrows drive it, even from a text field —
  // there is no text field to type into while it is up.
  if (ev.key === "ArrowDown" || ev.key === "ArrowRight") {
    ev.preventDefault();
    quickLookStore.step(1);
    return true;
  }
  if (ev.key === "ArrowUp" || ev.key === "ArrowLeft") {
    ev.preventDefault();
    quickLookStore.step(-1);
    return true;
  }
  if (ev.key === "Escape") {
    ev.preventDefault();
    quickLookStore.close();
    return true;
  }
  return false;
}

function selectedPaths(): string[] {
  const out: string[] = [];
  for (const batch of resultsStore.batches) {
    for (const hit of batch.hits) if (selectionStore.has(hit.file_id)) out.push(hit.path);
  }
  return out;
}

async function setWindowSize(w: number, h: number) {
  try {
    const win = getCurrentWindow();
    const { LogicalSize } = await import("@tauri-apps/api/window");
    await win.setSize(new LogicalSize(w, h));
    // Persist so the next launch restores this size. Stored in the
    // SettingsState extras as `window_size: { w, h }`.
    await settingsStore.save({ window_size: { w, h } });
  } catch (e) {
    console.warn("[cmd] window resize failed:", e);
  }
}

async function setAlwaysOnTop(on: boolean) {
  try {
    const win = getCurrentWindow();
    await win.setAlwaysOnTop(on);
  } catch (e) {
    console.warn("[cmd] always-on-top failed:", e);
  }
}

function isMacPlatform(): boolean {
  if (typeof navigator === "undefined") return false;
  return (navigator.platform || "").toLowerCase().includes("mac");
}

async function exitApp() {
  try {
    // On macOS, Cmd+Q quits the *application*, not just the window; and anywhere, Exit in a
    // search window (Build 10) ends the app, where File › Close ends that window alone.
    if (isMacPlatform() || windowRole() === "search") {
      await invoke("app_exit");
      return;
    }
    await getCurrentWindow().close();
  } catch (e) {
    console.warn("[cmd] exit failed:", e);
    try {
      await getCurrentWindow().close();
    } catch (e2) {
      console.warn("[cmd] exit fallback failed:", e2);
    }
  }
}

function registerHandlers() {
  // ---- File ----
  // Build 10 (TASK-056): a second search window, its own search and results over the same index.
  registry.register("file.new_window", async () => {
    try {
      await invoke("window_new_search");
    } catch (e) {
      toastStore.show(t("toast-new-window-failed", { error: String(e) }));
    }
  });
  registry.register("file.open_file_list", async () => {
    // SRC-M03: load an `.efu` (or NDJSON / JSON / TXT) list and search
    // it in place of the live index — that is how a catalogue of an
    // unplugged drive stays searchable. The backend opens the dialog
    // and reads the file; no path passes through this layer.
    try {
      const count = await fileListStore.load();
      if (count === null) return; // dialog dismissed
      await resultsStore.run(queryStore.source);
      toastStore.show(t("toast-file-list-opened", { name: fileListStore.label, count }));
    } catch (e) {
      console.warn("[cmd] file.open_file_list:", e);
      toastStore.error(t("toast-file-list-open-failed", { error: String(e) }), e);
    }
  });
  registry.register("file.close_file_list", async () => {
    if (!fileListStore.active) return;
    fileListStore.close();
    await resultsStore.run(queryStore.source);
  });
  registry.register("file.close", async () => {
    try {
      await getCurrentWindow().close();
    } catch (e) {
      console.warn("[cmd] file.close:", e);
    }
  });
  registry.register("file.export_results", async () => {
    // SRC-M03: the format follows the extension the user picks in the
    // save dialog — `.efu` for Everything interop, `.csv` for a
    // spreadsheet, `.m3u8` for a player, `.ndjson` for a script. The
    // backend runs that dialog and writes to the path it read from it;
    // a destination routed through this layer would be one the backend
    // has to take our word for.
    try {
      // What the search found on screen, not every batch: exporting rows
      // the user has refined off the screen, or You might mean's near
      // names, would be a surprise.
      const hits = resultsStore.foundHits;
      const summary = await fileLists.exportList(hits);
      if (!summary.saved) return;
      toastStore.show(
        summary.lossy
          ? t("toast-export-lossy", {
              written: summary.written,
              total: hits.length,
              format: summary.format
            })
          : t("toast-export-done", { written: summary.written, format: summary.format })
      );
    } catch (e) {
      console.warn("[cmd] file.export_results:", e);
      toastStore.error(t("toast-export-failed", { error: String(e) }), e);
    }
  });
  registry.register("file.exit", async () => exitApp());

  // ---- Edit ----
  // `execCommand` returns a boolean; the command registry expects `void`,
  // so we discard it. Failure to apply the clipboard op is silent here —
  // the OS-level clipboard is still the source of truth.
  registry.register("edit.cut", async () => {
    document.execCommand("cut");
  });
  registry.register("edit.copy", async () => {
    document.execCommand("copy");
  });
  registry.register("edit.paste", async () => {
    document.execCommand("paste");
  });
  // SRC-M15 / SRC-M16. Rename opens on the current selection; the
  // backend re-derives every name from the rule, so the dialog only ever
  // sends paths + the rule.
  registry.register("edit.bulk_rename", async () => {
    const paths = selectedPaths();
    if (paths.length === 0) {
      toastStore.show(t("rename-nothing-selected"));
      return;
    }
    renameStore.open(paths);
    dialogsStore.open("bulk_rename");
  });
  registry.register("edit.undo", async () => {
    // Say why before trying: `opsStore.undo()` is a no-op when the newest
    // entry cannot be undone, and a silent no-op reads as a broken Ctrl+Z.
    const blocked = opsStore.undoBlockedReason;
    if (blocked !== null) {
      toastStore.error(t(`ops-not-undoable-${blocked.replace(/_/g, "-")}`));
      return;
    }
    const moved = await opsStore.undo();
    if (moved !== null) {
      toastStore.show(t("ops-toast-undone", { count: moved }));
      await resultsStore.run(queryStore.source);
    } else if (opsStore.error) {
      toastStore.error(opsStore.error, opsStore.error);
    }
  });
  registry.register("edit.redo", async () => {
    const moved = await opsStore.redo();
    if (moved !== null) {
      toastStore.show(t("ops-toast-redone", { count: moved }));
      await resultsStore.run(queryStore.source);
    } else if (opsStore.error) {
      toastStore.error(opsStore.error, opsStore.error);
    }
  });
  registry.register("edit.copy_to_folder", async () => {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const dest = await open({ directory: true });
      if (typeof dest !== "string") return;
      // Phase 11 stops short of the actual copy — daemon-side file ops are
      // Phase 12 scope. Surface the chosen folder so the wiring is real.
      await files.copyText(`Copy ${selectedPaths().length} item(s) → ${dest}`);
    } catch (e) {
      console.warn("[cmd] edit.copy_to_folder:", e);
    }
  });
  registry.register("edit.move_to_folder", async () => {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const dest = await open({ directory: true });
      if (typeof dest !== "string") return;
      await files.copyText(`Move ${selectedPaths().length} item(s) → ${dest}`);
    } catch (e) {
      console.warn("[cmd] edit.move_to_folder:", e);
    }
  });
  registry.register("edit.select_all", async () => {
    // Select what the search found on screen, which after a refinement is
    // not every hit the daemon returned, and is never You might mean's
    // (Select All, then Delete, must not reach a file nobody searched for).
    selectionStore.selectAll(resultsStore.foundHits.map((h) => h.file_id));
  });
  // Build 7 (TASK-041A): keep one of each group of duplicates, select the rest.
  for (const keep of ["oldest", "newest", "shortest"] as const) {
    registry.register(`edit.select_dupes.keep_${keep}`, async () => {
      const view = resultsStore.viewForLens("filename");
      selectionStore.selectAll(allButOne(view.hits, view.groups, keep));
    });
  }
  // Build 7 (TASK-041A): the selected results to the Recycle Bin, asked first.
  registry.register("edit.delete", async () => deleteToTrash(selectedPaths()));
  registry.register("edit.invert_selection", async () => {
    const next = resultsStore.foundHits
      .map((h) => h.file_id)
      .filter((id) => !selectionStore.has(id));
    selectionStore.selectAll(next);
  });

  // Everything's three: the full name (the whole path), the path (the
  // folder it is in), the filename. Found 2026-11-17: Full Name copied the
  // name alone, the same as Filename, and Path copied the full name.
  registry.register("edit.advanced.copy_full_name", async () => files.copyPath(selectedPaths()));
  registry.register("edit.advanced.copy_path", async () =>
    files.copyText(selectedPaths().map(folderOf).join("\n"))
  );
  registry.register("edit.advanced.copy_filename", async () => files.copyName(selectedPaths()));
  registry.register("edit.advanced.copy_as_json", async () => {
    const hits = resultsStore.batches
      .flatMap((b) => b.hits)
      .filter((h) => selectionStore.has(h.file_id));
    await files.copyText(JSON.stringify(hits, null, 2));
  });
  registry.register("edit.advanced.copy_with_metadata", async () => {
    const hits = resultsStore.batches
      .flatMap((b) => b.hits)
      .filter((h) => selectionStore.has(h.file_id));
    const text = hits
      .map((h) => `${h.path}\t${h.size}\t${h.modified_ms}\t${h.type}`)
      .join("\n");
    await files.copyText(text);
  });

  // ---- View ----
  registry.register("view.filters", async () => {
    // "Filters" in voidtools Everything jumps to the Exclude settings
    // panel — that's where include/exclude rules live. Pre-select the
    // panel before opening so the user lands there directly.
    settingsDialog.setSelected("indexes.exclude");
    dialogsStore.open("settings");
  });
  registry.register("view.preview", async () =>
    settingsStore.save({ show_preview: !settingsStore.state.show_preview })
  );
  // SRC-M22 — the optional bookmarks/filters sidebar.
  registry.register("view.sidebar", async () =>
    settingsStore.save({ show_sidebar: !settingsStore.state.show_sidebar })
  );
  registry.register("view.status_bar", async () =>
    settingsStore.save({ show_status_bar: !settingsStore.state.show_status_bar })
  );
  registry.register("view.thumbs.xl", async () =>
    settingsStore.save({ thumb_size: "xl", row_density: "comfortable" })
  );
  registry.register("view.thumbs.l", async () =>
    settingsStore.save({ thumb_size: "l", row_density: "comfortable" })
  );
  registry.register("view.thumbs.m", async () =>
    settingsStore.save({ thumb_size: "m", row_density: "comfortable" })
  );
  registry.register("view.details", async () =>
    settingsStore.save({ thumb_size: "details", row_density: "compact" })
  );

  registry.register("view.window_size.small", async () => setWindowSize(900, 600));
  registry.register("view.window_size.medium", async () => setWindowSize(1100, 720));
  registry.register("view.window_size.large", async () => setWindowSize(1500, 960));
  registry.register("view.window_size.auto", async () => setWindowSize(1200, 800));

  registry.register("view.zoom.in", async () => {
    zoomStore.in();
    await settingsStore.save({ zoom: zoomStore.scale });
  });
  registry.register("view.zoom.out", async () => {
    zoomStore.out();
    await settingsStore.save({ zoom: zoomStore.scale });
  });
  registry.register("view.zoom.reset", async () => {
    zoomStore.reset();
    await settingsStore.save({ zoom: zoomStore.scale });
  });

  const sortMap: Record<string, SortField> = {
    "view.sort.name": "name",
    "view.sort.path": "path",
    "view.sort.size": "size",
    "view.sort.ext": "ext",
    "view.sort.type": "type",
    "view.sort.modified": "modified",
    "view.sort.attributes": "attributes",
    "view.sort.run_count": "run_count",
    "view.sort.run_date": "run_date",
    "view.sort.length": "length",
    "view.sort.similarity": "similarity"
  };
  for (const [id, field] of Object.entries(sortMap)) {
    registry.register(id as CommandId, async () => {
      sortStore.setField(field);
      // Build 10 (TASK-056): a field read from a property (Length: `duration`) the rows on screen
      // were not asked for is fetched with the search again.
      if (resultsStore.lacksColumns(sortStore.propertyKeys)) await resultsStore.run(queryStore.source);
    });
  }
  registry.register("view.sort.ascending", async () => sortStore.setOrder("asc"));
  registry.register("view.sort.descending", async () => sortStore.setOrder("desc"));

  registry.register("view.go_to", async () => {
    // Phase 11: pick a folder and reveal it. The dialog is the backend's,
    // and so is the grant (Gemini's review, S-13: the webview named the
    // folder to a command that took any string).
    try {
      await invoke("files_go_to");
    } catch (e) {
      console.warn("[cmd] view.go_to:", e);
    }
  });
  registry.register("view.refresh", async () => resultsStore.run(queryStore.source));

  registry.register("view.theme.system", async () => {
    themeStore.set("system");
    await settingsStore.save({ theme: "system" });
  });
  registry.register("view.theme.light", async () => {
    themeStore.set("light");
    await settingsStore.save({ theme: "light" });
  });
  registry.register("view.theme.dark", async () => {
    themeStore.set("dark");
    await settingsStore.save({ theme: "dark" });
  });

  registry.register("view.lens.filename", async () => toggleLens("filename"));
  registry.register("view.lens.content", async () => toggleLens("content"));
  registry.register("view.lens.audio", async () => toggleLens("audio"));
  registry.register("view.lens.similarity", async () => toggleLens("similarity"));

  // App.svelte owns a $effect that translates settings.state.on_top +
  // queryStore.source into setAlwaysOnTop calls, so these handlers just
  // record the user's choice and let reactivity do the rest.
  registry.register("view.on_top.never", async () => {
    await settingsStore.save({ on_top: "never" });
  });
  registry.register("view.on_top.always", async () => {
    await settingsStore.save({ on_top: "always" });
  });
  registry.register("view.on_top.while_searching", async () => {
    await settingsStore.save({ on_top: "while_searching" });
  });

  // ---- Search toggles ----
  const searchToggleIds: Record<string, SearchOptKey> = {
    "search.match_case": "match_case",
    "search.match_whole_word": "match_whole_word",
    "search.match_path": "match_path",
    "search.match_diacritics": "match_diacritics",
    "search.match_phonetic": "match_phonetic",
    "search.ignore_punctuation": "ignore_punctuation",
    "search.ignore_whitespace": "ignore_whitespace",
    "search.enable_regex": "enable_regex"
  };
  for (const [id, key] of Object.entries(searchToggleIds)) {
    registry.register(id as CommandId, async () => {
      await searchOptsStore.toggle(key);
      // The answer on screen was for the option as it was: read and
      // searched again, as a press on a kind does (found 2026-11-17: the
      // list stayed stale until the next keystroke). Read again too,
      // because Enable Regex changes how the box marks the search up.
      await queryStore.setSource(queryStore.source);
      await resultsStore.run(queryStore.source);
    });
  }
  // No query-builder dialog is built: Options › Search holds the search
  // language's own options. Selected first, so it never opens wherever
  // Options was left last.
  registry.register("search.advanced", async () => {
    settingsDialog.setSelected("general.search");
    dialogsStore.open("settings");
  });
  registry.register("search.within_results", async () => {
    // SRC-M02: open the refine bar and let it take focus. Pressing the
    // shortcut again while it is open re-focuses rather than closing —
    // the chips are the state, the bar is just where you type.
    refineStore.show();
  });
  registry.register("search.add_to_filters", async () => {
    if (queryStore.source.trim()) {
      await bookmarksStore.add(`Filter: ${queryStore.source.slice(0, 60)}`, queryStore.source);
    }
  });
  registry.register("search.organize_filters", async () => dialogsStore.open("organize_bookmarks"));
  registry.register("search.organize_macros", async () => dialogsStore.open("organize_macros"));
  // Build 9 (TASK-051): one dialog saves the search on screen and lists the snapshots.
  registry.register("search.snapshots", async () => dialogsStore.open("snapshots"));
  registry.register("file.save_snapshot", async () => dialogsStore.open("snapshots"));
  // Build 9 (TASK-052): watch the search on screen.
  registry.register("search.monitor", async () => dialogsStore.open("monitors"));

  // Quick-filter chips and Search-menu items toggle the multi-select
  // typeFilterStore; the actual lens-prefix composition happens inside
  // resultsStore.run via typeFilterStore.toQueryFragment().
  const filterMenuToId: Record<string, TypeFilterId> = {
    "search.filter.audio": "audio",
    "search.filter.compressed": "compressed",
    "search.filter.document": "document",
    "search.filter.executable": "executable",
    "search.filter.folder": "folder",
    "search.filter.picture": "picture",
    "search.filter.video": "video"
  };
  for (const [id, fid] of Object.entries(filterMenuToId)) {
    registry.register(id as CommandId, async () => {
      await typeFilterStore.toggle(fid);
      await resultsStore.run(queryStore.source);
    });
  }
  registry.register("search.filter.everything", async () => {
    typeFilterStore.toggleEverything();
    await resultsStore.run(queryStore.source);
  });
  registry.register("search.filter.custom", async () => dialogsStore.open("settings"));

  // ---- Bookmarks ----
  registry.register("bookmarks.add", async () => {
    const q = queryStore.source;
    const filters = typeFilterStore.toIds();
    // Dedupe on (query, filter-set). Bookmarks with the same query but
    // different filter selections are distinct entries.
    const exists = bookmarksStore.items.some(
      (b) =>
        b.query === q &&
        JSON.stringify(b.filters ?? []) === JSON.stringify(filters),
    );
    if (exists) return;
    const name = q.trim()
      ? q.slice(0, 60)
      : `Bookmark ${bookmarksStore.items.length + 1}`;
    await bookmarksStore.add(name, q, filters);
  });
  registry.register("bookmarks.organize", async () => {
    // Refresh from disk in case another window mutated the list while
    // this one was open — Organize then reflects the real persisted set.
    await bookmarksStore.hydrate();
    dialogsStore.open("organize_bookmarks");
  });

  // ---- Tools ----
  registry.register("tools.connect_endpoint", async () => dialogsStore.open("connect_endpoint"));
  // Build 13 (TASK-071): back to this PC's own index, searched again at once.
  registry.register("tools.disconnect_endpoint", async () => {
    await remoteStore.disconnect();
    await resultsStore.run(queryStore.source);
  });
  registry.register("tools.file_list_editor", async () => {
    settingsDialog.setSelected("indexes.file_lists");
    dialogsStore.open("settings");
  });
  registry.register("tools.custom_extractor_manager", async () =>
    dialogsStore.open("custom_extractor_manager")
  );
  registry.register("tools.index_health", async () => dialogsStore.open("index_health"));
  // SRC-M21 — the drill-down of what the scanner could not read.
  registry.register("tools.permission_health", async () =>
    dialogsStore.open("permission_health")
  );
  registry.register("tools.verify_index", async () => indexIpc.verify());
  registry.register("tools.compact_index", async () => indexIpc.compact());
  registry.register("tools.rebuild_index", async () => indexIpc.rebuild());
  registry.register("tools.options", async () => dialogsStore.open("settings"));

  // ---- Help ----
  for (const id of Object.keys(HELP_URLS)) {
    registry.register(id as CommandId, async () => {
      try {
        await openHelp(id);
      } catch (e) {
        console.warn("[cmd] open url failed:", e);
      }
    });
  }
  registry.register("help.about", async () => dialogsStore.open("about"));
  // TASK-UP1 — this used to open the releases page in a browser, which
  // told the user nothing about the copy they are running. It opens the
  // Updates panel, which asks the updater and can install from there.
  registry.register("help.check_for_updates", async () => {
    settingsDialog.setSelected("privacy");
    dialogsStore.open("settings");
  });

  // Sanity: every CommandId must have a handler. Cheap startup check.
  for (const id of COMMAND_IDS) {
    if (!registry.has(id)) {
      console.warn(`[bootstrap] missing handler for ${id}`);
    }
  }
}

function toggleLens(lens: "filename" | "content" | "audio" | "similarity") {
  const current = settingsStore.state.lens_visibility;
  const saved = settingsStore.save({
    lens_visibility: { ...current, [lens]: !current[lens] }
  });
  // Build 7 (TASK-040): hidden, the Similarity lens was asked for nothing; shown again, the
  // search is asked again so its section fills.
  if (lens === "similarity" && !current.similarity) void saved.then(() => resultsStore.run(queryStore.source));
}
