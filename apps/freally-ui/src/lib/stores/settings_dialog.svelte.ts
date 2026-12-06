// SettingsModel — the Phase 12 settings-dialog state machine.
//
// Holds:
//   * `view`  — the live, editable copy of every setting.
//   * `baseline` — the snapshot taken when the dialog opened. `dirty`
//     compares `view` against this. `Cancel` rolls `view` back to it.
//   * `selected` — the current tree node.
//   * `search`   — the search-the-options box value; filters the tree.
//   * `panelScroll` — per-panel scroll positions, persisted across
//     openings via localStorage.
//
// Apply pipeline:
//   * `apply()` writes `view` to the SettingsStore (which fans out to
//     the daemon for index-affecting fields) and refreshes the
//     `baseline`.
//   * `ok()` calls `apply()` and closes the dialog.
//   * `rollback()` reverts `view` to `baseline`.
//   * `resetPanel(id)` reverts only the fields the named panel owns.

import { settingsStore } from "./settings.svelte";
import { volumesStore } from "./volumes.svelte";
import { foldersStore } from "./folders.svelte";
import { excludesStore } from "./excludes.svelte";
import { networkStore } from "./network.svelte";
import { remoteStore } from "./remote.svelte";
import { customExtractorsStore } from "./custom_extractors.svelte";
import { historyStore } from "./history.svelte";
import { themeStore } from "./theme.svelte";
import { applyFontsAndColors } from "./fonts_apply.svelte";
import { applyAccessibilityFromSettings } from "./accessibility_apply";

export type PanelId =
  | "general.ui"
  | "general.accessibility"
  | "general.home"
  | "general.search"
  | "general.results"
  | "general.view"
  | "general.context_menu"
  | "general.custom_commands"
  | "general.fonts_colors"
  | "general.keyboard"
  | "history"
  | "indexes.top"
  | "indexes.volumes"
  | "indexes.catalogs"
  | "indexes.folders"
  | "indexes.file_lists"
  | "indexes.exclude"
  | "lenses.filename"
  | "lenses.content"
  | "lenses.audio"
  | "lenses.property"
  | "lenses.similarity"
  | "lenses.custom"
  | "network.https"
  | "network.api"
  | "privacy"
  | "logs"
  | "backup"
  | "locale"
  | "about";

export const PANEL_IDS: PanelId[] = [
  "general.ui",
  "general.accessibility",
  "general.home",
  "general.search",
  "general.results",
  "general.view",
  "general.context_menu",
  "general.custom_commands",
  "general.fonts_colors",
  "general.keyboard",
  "history",
  "indexes.top",
  "indexes.volumes",
  "indexes.catalogs",
  "indexes.folders",
  "indexes.file_lists",
  "indexes.exclude",
  "lenses.filename",
  "lenses.content",
  "lenses.audio",
  "lenses.property",
  "lenses.similarity",
  "lenses.custom",
  "network.https",
  "network.api",
  "privacy",
  "logs",
  "backup",
  "locale",
  "about"
];

const SCROLL_STORAGE_KEY = "freally.settings.scroll";
const SELECTED_STORAGE_KEY = "freally.settings.selected";

class SettingsDialogModel {
  selected = $state<PanelId>(loadSelected());
  search = $state("");
  open = $state(false);

  /// Panels with unsaved changes — set is keyed by PanelId. The `Apply`
  /// button enables when this is non-empty.
  dirtyPanels = $state<Set<PanelId>>(new Set());

  /// Per-panel scroll positions, persisted to localStorage.
  scroll = $state<Record<string, number>>(loadScroll());

  setSelected(p: PanelId) {
    this.selected = p;
    if (typeof window !== "undefined") {
      try {
        window.localStorage.setItem(SELECTED_STORAGE_KEY, p);
      } catch {
        // best-effort
      }
    }
  }

  setScroll(p: PanelId, n: number) {
    this.scroll = { ...this.scroll, [p]: n };
    if (typeof window !== "undefined") {
      try {
        window.localStorage.setItem(SCROLL_STORAGE_KEY, JSON.stringify(this.scroll));
      } catch {
        // best-effort
      }
    }
  }

  setSearch(s: string) {
    this.search = s;
  }

  markDirty(p: PanelId) {
    if (!this.dirtyPanels.has(p)) {
      const next = new Set(this.dirtyPanels);
      next.add(p);
      this.dirtyPanels = next;
    }
  }

  markClean(p: PanelId) {
    if (this.dirtyPanels.has(p)) {
      const next = new Set(this.dirtyPanels);
      next.delete(p);
      this.dirtyPanels = next;
    }
  }

  get dirty(): boolean {
    return this.dirtyPanels.size > 0;
  }

  /// Saving: the panels are inert meanwhile (found 2026-11-17 by the app
  /// leg's sweep: an edit made while a slow Apply was saving had its change
  /// mark wiped when the Apply finished, and could never be applied).
  saving = $state(false);

  /// Persist all dirty panels in one shot. Each store owns its own
  /// `flush()` that calls into IPC; we just clear the dirty set after.
  async apply(): Promise<void> {
    this.saving = true;
    try {
      await this.loaded;
      // Settings store handles UI-side persistence; calls flow into the
      // daemon for index-affecting fields via apply hooks.
      await settingsStore.flush();
      await volumesStore.flush();
      await foldersStore.flush();
      await excludesStore.flush();
      await networkStore.flush();
      await customExtractorsStore.flush();
      await historyStore.flush();
      applyAccessibilityFromSettings(settingsStore.state);
      this.dirtyPanels = new Set();
    } finally {
      this.saving = false;
    }
  }

  async ok(): Promise<void> {
    await this.apply();
    this.openDialog(false);
  }

  rollback(): void {
    settingsStore.rollback();
    // The theme and the fonts are shown the moment they are chosen; shown
    // again as they are now (found 2026-11-17: Cancel left the window in
    // the theme it had just cancelled).
    themeStore.set(settingsStore.state.theme);
    applyFontsAndColors();
    applyAccessibilityFromSettings(settingsStore.state);
    volumesStore.rollback();
    foldersStore.rollback();
    excludesStore.rollback();
    networkStore.rollback();
    customExtractorsStore.rollback();
    historyStore.rollback();
    this.dirtyPanels = new Set();
  }

  cancel(): void {
    this.rollback();
    this.openDialog(false);
  }

  /// Reset just the active panel to defaults (per Restore-Defaults
  /// button). Each panel maps to one or more store-level resets.
  async resetPanel(p: PanelId): Promise<void> {
    this.saving = true;
    try {
      await this.resetPanelStores(p);
    } finally {
      this.saving = false;
    }
    this.markClean(p);
  }

  private async resetPanelStores(p: PanelId): Promise<void> {
    switch (p) {
      case "general.ui":
      case "general.accessibility":
      case "general.home":
      case "general.search":
      case "general.results":
      case "general.view":
      case "general.context_menu":
      case "general.custom_commands":
      case "general.fonts_colors":
      case "general.keyboard":
      case "lenses.filename":
      case "privacy":
      case "logs":
      case "backup":
      case "locale":
      // The Indexes panel shows the index core's settings, not the volumes:
      // restoring it reset every volume, written to the indexer at once
      // (Gemini's review, B-45).
      case "indexes.top":
        await settingsStore.resetPanel(p);
        break;
      case "indexes.volumes":
        await volumesStore.reset();
        break;
      case "indexes.folders":
        await foldersStore.reset();
        break;
      // File Lists' choices are the panel's own, saved as it acts: restoring
      // it removed every watched folder, at once (B-45).
      case "indexes.file_lists":
        break;
      // Build 13 (TASK-069): nothing to restore. A name given and a drive forgotten are acts, done
      // at once, never settings waiting for OK.
      case "indexes.catalogs":
        break;
      case "indexes.exclude":
        await excludesStore.reset();
        break;
      case "lenses.content":
      case "lenses.audio":
      case "lenses.property":
      case "lenses.similarity":
        await settingsStore.resetPanel(p);
        break;
      case "lenses.custom":
        await customExtractorsStore.reset();
        break;
      case "network.https":
        await networkStore.reset();
        break;
      case "network.api":
        // Options › Other PCs has nothing to restore: a PC is forgotten one at a time, on
        // purpose (Build 13).
        break;
      case "history":
        await historyStore.reset();
        break;
      case "about":
        // About has no editable state; the button is disabled there.
        break;
    }
  }

  /// The daemon-backed stores loading as the dialog opens; Apply waits for it.
  private loaded: Promise<unknown> = Promise.resolve();

  openDialog(open: boolean) {
    this.open = open;
    if (open) {
      // Snapshot every store so Cancel rolls cleanly back: the settings at
      // once, and each daemon-backed store once it has loaded what the
      // indexer holds. Snapshotted before, Cancel put back what was there
      // before loading; and an Apply before the load finished wrote those
      // lists over the indexer's own, the built-in exclude rules over the
      // user's (Gemini's review, B-45).
      settingsStore.snapshot();
      this.loaded = Promise.all(
        [volumesStore, foldersStore, excludesStore, networkStore, remoteStore, customExtractorsStore, historyStore].map(
          (store) => store.hydrate().then(() => store.snapshot()),
        ),
      );
    } else if (this.dirty) {
      // Closed with changes not applied: Escape, or the window's own close.
      // That is Cancel, as in any dialog (found 2026-11-17: it only forgot
      // which panels had changed, so the app ran on with the change unsaved,
      // and the next Apply anywhere saved it). OK and Cancel arrive clean.
      this.rollback();
    }
  }
}

function loadSelected(): PanelId {
  if (typeof window === "undefined") return "general.ui";
  try {
    const raw = window.localStorage.getItem(SELECTED_STORAGE_KEY);
    if (raw && (PANEL_IDS as string[]).includes(raw)) {
      return raw as PanelId;
    }
  } catch {
    // best-effort
  }
  return "general.ui";
}

function loadScroll(): Record<string, number> {
  if (typeof window === "undefined") return {};
  try {
    const raw = window.localStorage.getItem(SCROLL_STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as unknown;
      if (parsed && typeof parsed === "object") {
        return parsed as Record<string, number>;
      }
    }
  } catch {
    // best-effort
  }
  return {};
}

export const settingsDialog = new SettingsDialogModel();
