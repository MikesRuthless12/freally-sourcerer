// ⛔⛔ NO FLAT BUTTON (Build 5.9, TASK-028; Freally Oscillate's MASTER §3, the owner, 2026-11-17: "it
// should be the same as Oscillates look"). Every button the app writes by hand is one of the kit's:
// - the rendered key (`HardButton`), one per panel, its main action;
// - a text button (`freally-textbutton`): a lesser action with words;
// - a link action (`freally-link`): a tertiary action inside a sentence;
// - a cap (`IconButton`, `IconToggle`), a segmented switch, a dropdown: the kit's own components.
// What is left is a row, never a control to a person (a menu item, a tree or list row, a column's
// heading, a disclosure, a status segment), each named below with its reason; and the toggles with
// words, whose four looks `toggles.test.ts` holds (TASK-031B). A button no list names fails here.

import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const COMPONENTS = resolve("src", "components");

function svelteFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return entry.name === "kit" || entry.name === "hardware" ? [] : svelteFiles(path);
    return entry.name.endsWith(".svelte") ? [path] : [];
  });
}

/** Each `<button …>` start tag of a component's markup, braces respected. */
function buttonTags(markup: string): string[] {
  const out: string[] = [];
  for (let at = markup.indexOf("<button"); at >= 0; at = markup.indexOf("<button", at + 1)) {
    let depth = 0;
    let i = at + 7;
    for (; i < markup.length; i += 1) {
      const ch = markup[i];
      if (ch === "{") depth += 1;
      else if (ch === "}") depth -= 1;
      else if (ch === ">" && depth === 0) break;
    }
    out.push(markup.slice(at, i + 1));
  }
  return out;
}

const KIT_CLASSES = ["freally-textbutton", "freally-link"];

/** Rows, never controls to a person (MASTER: menu items, tree rows, column grips keep their rows). */
const ROWS: Record<string, { classes: string[]; why: string }> = {
  "menu/MenuBar.svelte": { classes: ["root-btn", "submenu-trigger", "item"], why: "the menu bar's menus and their items" },
  "titlebar/TitleBar.svelte": {
    classes: ["control", "control close"],
    why: "− □ ✕, the window's own controls, drawn as the system's are (Oscillate's WindowControls)"
  },
  "results/ResultContextMenu.svelte": { classes: ["-"], why: "the result menu's items" },
  "bookmarks/BookmarksDropdown.svelte": { classes: ["bm-trigger", "bm-item"], why: "the Bookmarks menu and its items" },
  "results/ColumnHeaderRow.svelte": { classes: ["item"], why: "the column menu's items" },
  "results/ColumnHeader.svelte": { classes: ["title", "remove"], why: "a column's heading, which sorts by it, and its own × (part of the heading)" },
  "results/ResultRow.svelte": { classes: ["row {hit.lens}"], why: "a result row" },
  "results/ResultTile.svelte": { classes: ["tile {hit.lens}"], why: "a result's tile (View › Thumbnails), as its row is" },
  "search-bar/RefineBar.svelte": { classes: ["chip-remove"], why: "a refine chip's own × (part of the chip)" },
  "results/LensSection.svelte": { classes: ["caret"], why: "a lens section's disclosure" },
  "settings/SettingsTreeNav.svelte": { classes: ["leaf", "leaf top"], why: "Options' tree rows" },
  "dialogs/PermissionHealthDialog.svelte": { classes: ["group-head"], why: "a volume's disclosure row" },
  "settings/panels/FileListsPanel.svelte": { classes: ["-"], why: "the file lists' rows (one chosen at a time)" },
  "settings/panels/FoldersPanel.svelte": { classes: ["-"], why: "the folders' rows (one chosen at a time)" },
  "settings/panels/CataloguesPanel.svelte": { classes: ["-"], why: "the catalogues' rows (one chosen at a time), as the folders' are" },
  "settings/panels/VolumesPanel.svelte": { classes: ["-"], why: "the volumes' rows (one chosen at a time)" },
  "sidebar/Sidebar.svelte": {
    classes: ["-", "open", "icon"],
    why: "the sidebar's rows: a bookmark, a filter, a folder, a collection (its name, then its own Rename and Delete)"
  },
  "dialogs/AnnotationDialogs.svelte": { classes: ["x"], why: "a tag chip's own × (part of the chip)" },
  "statusbar/StatusBar.svelte": { classes: ["seg count", "seg denied", "theme-pip"], why: "the status bar's segments: each opens its readout, the pip cycles the theme" }
};

/** The toggles with words (a chip, a kind, a match switch): gray, white under the pointer, green on, held by `toggles.test.ts` (TASK-031B). */
const TOGGLES: Record<string, string[]> = {
  "filters/QuickFiltersPalette.svelte": ["chip"],
  "search-bar/SearchBar.svelte": ["tool"],
  "settings/panels/ExcludePanel.svelte": ["{pressed}"],
  "sidebar/Sidebar.svelte": ["{pressed}"]
};

/** A button's place in the lists above: its static classes, `{pressed}` for `aria-pressed`, `-` for none. */
function signature(tag: string): string {
  const cls = /\sclass="([^"]*)"/.exec(tag)?.[1];
  if (cls !== undefined) return cls.trim();
  if (/\saria-pressed=/.test(tag)) return "{pressed}";
  return "-";
}

describe("no flat button: every button is the kit's, or a row with its reason", () => {
  it("names a role for every hand-written button", () => {
    const strays: string[] = [];
    for (const file of svelteFiles(COMPONENTS)) {
      const at = relative(COMPONENTS, file).replaceAll("\\", "/");
      const markup = readFileSync(file, "utf8")
        .replace(/<style[\s\S]*?<\/style>/g, "")
        .replace(/<script[\s\S]*?<\/script>/g, "")
        .replace(/<!--[\s\S]*?-->/g, "");
      for (const tag of buttonTags(markup)) {
        const sig = signature(tag);
        if (sig.split(/\s+/).some((c) => KIT_CLASSES.includes(c))) continue;
        if (ROWS[at]?.classes.includes(sig)) continue;
        if (TOGGLES[at]?.includes(sig)) continue;
        strays.push(`${at}: <button class="${sig}">`);
      }
    }
    expect(strays).toEqual([]);
  });

  it("the link action is MASTER's: green ink, underlined 1 px, 2 px under the pointer", () => {
    const css = readFileSync(resolve("src", "app.css"), "utf8");
    const rule = /\.freally-link\s*\{([^}]*)\}/.exec(css)?.[1] ?? "";
    expect(rule).toMatch(/color:\s*var\(--color-primary-ink\)/);
    expect(rule).toMatch(/text-decoration-thickness:\s*1px/);
    expect(css).toMatch(/\.freally-link:hover:not\(:disabled\)\s*\{[^}]*text-decoration-thickness:\s*2px/);
  });
});
