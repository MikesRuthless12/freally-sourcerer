// Column model — derived from settings.column_profiles[active]. Mutating a
// column width round-trips through settings IPC so the change persists.
//
// SRC-N06 makes this data-driven: a column id is either one of the six
// built-ins or `prop:<registry key>`, and the property half comes from
// `lib/properties.ts` rather than from a union in this file. Adding a
// property to the registry adds a column you can pick, with no change
// here.

import type { BuiltinColumnId, ColumnId, ColumnProfile } from "../ipc/types";
import {
  AUTO_LAYOUTS,
  propertyColumnId,
  propertyKeyOf,
  propertyLabel
} from "../properties";
import { settingsStore } from "./settings.svelte";

export interface VisibleColumn {
  id: ColumnId;
  width_px: number;
}

// Fluent keys per built-in column id. Consumers call `columnLabel(id)`
// so the header re-renders on locale switch.
export const COLUMN_LABEL_KEYS: Record<BuiltinColumnId, string> = {
  name: "column-name",
  path: "column-path",
  size: "column-size",
  modified: "column-modified",
  type: "column-type",
  ext: "column-ext"
};

export const MIN_COL_WIDTH = 60;
export const MAX_COL_WIDTH = 800;

/** Width a freshly-added property column starts at. Wide enough for a
 *  camera model, narrow enough not to shove the name column off. */
export const DEFAULT_PROP_WIDTH = 120;

class ColumnsStore {
  get profile(): ColumnProfile | null {
    const id = settingsStore.state.active_column_profile;
    return settingsStore.state.column_profiles.find((p) => p.id === id) ?? null;
  }

  get visible(): VisibleColumn[] {
    const p = this.profile;
    if (!p) return [];
    return p.columns
      .filter((c) => c.visible)
      .map((c) => ({ id: c.id, width_px: c.width_px }));
  }

  /** Registry keys of the property columns on screen — what the daemon
   *  needs to send values for. Empty for a profile with none, which is
   *  the default and costs the daemon nothing. */
  get propertyKeys(): string[] {
    return this.visible
      .map((c) => propertyKeyOf(c.id))
      .filter((k): k is string => k !== null);
  }

  /** `keep: false` while a drag is under way: the width moves on screen
   *  and is kept once, by `keepWidths`, when the drag ends (found
   *  2026-11-17: every pointer move wrote the whole settings file). */
  async setWidth(id: ColumnId, width_px: number, { keep = true }: { keep?: boolean } = {}) {
    const clamped = Math.max(MIN_COL_WIDTH, Math.min(MAX_COL_WIDTH, Math.round(width_px)));
    await this.patchActive(
      (columns) => columns.map((c) => (c.id === id ? { ...c, width_px: clamped } : c)),
      keep
    );
  }

  /** Keeps the widths a drag left on screen. */
  async keepWidths() {
    await settingsStore.save({ column_profiles: settingsStore.state.column_profiles });
  }

  async setVisible(id: ColumnId, visible: boolean) {
    await this.patchActive((columns) =>
      columns.map((c) => (c.id === id ? { ...c, visible } : c))
    );
  }

  /** SRC-N06 — add a property column from the header context menu.
   *  Re-showing a column the profile already carries rather than
   *  appending a second copy of it, which is what a user who hid it
   *  yesterday expects. */
  async addProperty(key: string) {
    const id = propertyColumnId(key);
    await this.patchActive((columns) => {
      const existing = columns.find((c) => c.id === id);
      if (existing) {
        return columns.map((c) => (c.id === id ? { ...c, visible: true } : c));
      }
      return [...columns, { id, width_px: DEFAULT_PROP_WIDTH, visible: true }];
    });
  }

  /** Drop a property column entirely. Built-in columns hide rather than
   *  leave — there is nowhere to add them back from. */
  async removeProperty(key: string) {
    const id = propertyColumnId(key);
    await this.patchActive((columns) => columns.filter((c) => c.id !== id));
  }

  /** SRC-N06 — swap in the automatic column set for a quick filter.
   *
   *  The built-in columns are left exactly as they were; only property
   *  columns are replaced, so a user who widened `name` keeps that.
   *  Returns false when the kind has no layout or the setting is off. */
  async applyAutoLayout(kind: string): Promise<boolean> {
    if (settingsStore.state.lens_property.auto_layouts === false) return false;
    const keys = AUTO_LAYOUTS[kind];
    if (!keys) return false;
    await this.patchActive((columns) => [
      ...columns.filter((c) => propertyKeyOf(c.id) === null),
      ...keys.map((key) => {
        const previous = columns.find((c) => c.id === propertyColumnId(key));
        return {
          id: propertyColumnId(key),
          width_px: previous?.width_px ?? DEFAULT_PROP_WIDTH,
          visible: true
        };
      })
    ]);
    return true;
  }

  private async patchActive(
    update: (columns: ColumnProfile["columns"]) => ColumnProfile["columns"],
    keep = true
  ) {
    const active = settingsStore.state.active_column_profile;
    const profiles = settingsStore.state.column_profiles.map((p) =>
      p.id === active ? { ...p, columns: update(p.columns) } : p
    );
    if (keep) await settingsStore.save({ column_profiles: profiles });
    else await settingsStore.patch({ column_profiles: profiles });
  }
}

/** The Fluent key for a built-in column, or `null` for a property one —
 *  whose label is derived from its key rather than translated. */
export function columnLabelKey(id: ColumnId): string | null {
  return propertyKeyOf(id) === null ? COLUMN_LABEL_KEYS[id as BuiltinColumnId] : null;
}

/** The header text for a property column. */
export function propertyColumnLabel(id: ColumnId): string {
  const key = propertyKeyOf(id);
  return key === null ? id : propertyLabel(key);
}

export const columnsStore = new ColumnsStore();
