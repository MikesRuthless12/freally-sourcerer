// ⛔⛔ EVERY TOGGLE: GRAY OFF, WHITE UNDER THE POINTER, GREEN ON (Build 5.9, TASK-031B; the owner,
// 2026-10-23, for every Freally app: "it should be white when it is off and the cursor is over it and
// green when it is toggled on when the cursor is over it and green when the cursor isn't over it and
// its toggled on and gray when its toggled off when the mouse cursor isn't over it").
//
// ▶ After Freally Oscillate's `src/styles/toggles.test.ts` (Freally Flipcopy's the reference),
// pointed at this app's stylesheets AND its components' `<style>` blocks. Every rule that draws a
// toggle on (`[aria-pressed='true']`, `[aria-checked='true']`, `[data-on]`) is Freally green: its words
// and lines `--color-primary-ink`, or a `--color-primary` fill; a chosen segment may keep its line), never the
// signal colour or gold; and it carries its own `:hover` selector, so a toggle switched on under the
// pointer is green there and then. Off, it is gray at rest and white under the pointer.
// ⚠ The hardware set's art keeps its own lit state: the switch and the key are not read here.

import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = resolve("src");
const SYNCED = /[\\/](ui-kit|plot-kit|cursor-kit|eula-kit|intro-kit)[\\/]/;

function files(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return files(path);
    return /\.(css|svelte)$/.test(entry.name) && !SYNCED.test(path) ? [path] : [];
  });
}

interface Rule {
  file: string;
  selectors: string[];
  decls: Map<string, string>;
}

/** A selector list split at its top-level commas. */
function splitList(list: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < list.length; i += 1) {
    if (list[i] === "(") depth += 1;
    else if (list[i] === ")") depth -= 1;
    else if (list[i] === "," && depth === 0) {
      out.push(list.slice(start, i).trim());
      start = i + 1;
    }
  }
  out.push(list.slice(start).trim());
  return out.filter(Boolean).map((s) => s.replace(/\s+/g, " ").replaceAll('"', "'"));
}

const RULES: Rule[] = files(SRC).flatMap((file) => {
  let css = readFileSync(file, "utf8");
  if (file.endsWith(".svelte")) css = /<style[^>]*>([\s\S]*?)<\/style>/.exec(css)?.[1] ?? "";
  css = css.replace(/\/\*[\s\S]*?\*\//g, "").replace(/url\((?:[^()'"]|'[^']*'|"[^"]*")*\)/g, "url()");
  return [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)]
    .filter((m) => !m[1]!.trim().startsWith("@"))
    .map((m) => {
      const decls = new Map<string, string>();
      for (const d of m[2]!.split(";")) {
        const [property = "", value = ""] = d.split(/:(.*)/s).map((s) => s.trim());
        if (property && value) decls.set(property, value);
      }
      return { file: relative(SRC, file).replaceAll("\\", "/"), selectors: splitList(m[1]!.replace(/:global\(([^)]*)\)/g, "$1")), decls };
    });
});

/** The hardware set's art: it draws on and off in its own renders. */
const ART = /freally-toggle\b|freally-hard-button/;
const ON = /\[aria-pressed='true'\]|\[aria-checked='true'\]|\[data-on(?:='true')?\]/;
/** The last compound of a selector: the element it styles. */
const subject = (selector: string): string => selector.split(/\s*[\s>+~]\s*(?![^(]*\))/).pop() ?? "";
const GREEN = /var\(--color-primary(?:-ink)?\)/;
/** ⛔ The owner: "Never the signal colour, never gold." */
const NEVER = /var\(--(?:color-signal|color-warning|warning|accent-orange|accent-violet)\)/;

const onRules = RULES.filter((r) => r.selectors.some((s) => ON.test(s) && !ART.test(s) && !s.includes(":hover")));

describe("every toggle: gray off, white under the pointer, green on", () => {
  it("found the toggles it holds", () => {
    expect(onRules.length).toBeGreaterThan(5);
  });

  it("⛔ on is Freally green, never the signal colour or gold", () => {
    const wrong: string[] = [];
    for (const rule of onRules) {
      const paint = ["color", "border-color", "background", "background-color"].filter((p) => rule.decls.has(p));
      for (const p of ["color"]) {
        const v = rule.decls.get(p);
        if (v !== undefined && !GREEN.test(v)) wrong.push(`${rule.file}: ${rule.selectors[0]} ${p}: ${v}`);
      }
      for (const p of paint) if (NEVER.test(rule.decls.get(p)!)) wrong.push(`${rule.file}: ${rule.selectors[0]} ${p}: ${rule.decls.get(p)}`);
      if (paint.length && !paint.some((p) => GREEN.test(rule.decls.get(p)!))) wrong.push(`${rule.file}: ${rule.selectors[0]}: no green`);
    }
    expect(wrong).toEqual([]);
  });

  it("⛔ the on rule outranks the hover: it carries its own :hover selector", () => {
    const missing: string[] = [];
    for (const rule of onRules)
      // ⚠ the toggle itself: a lit pip inside it is drawn by its toggle's state, not hovered alone
      for (const s of rule.selectors.filter((sel) => ON.test(subject(sel)) && !sel.includes(":hover") && !ART.test(sel)))
        if (!rule.selectors.some((other) => other.startsWith(`${s}:hover`))) missing.push(`${rule.file}: ${s}`);
    expect(missing).toEqual([]);
  });

  it("off, this app's own toggles are gray at rest and white under the pointer", () => {
    const look = (file: string, selector: string) =>
      RULES.find((r) => r.file === file && r.selectors.includes(selector.replaceAll('"', "'")))?.decls.get("color");
    const GRAY = /var\(--(?:color-text-2|text-secondary)\)/;
    const WHITE = /var\(--(?:color-text|text-primary)\)/;
    for (const [file, rest, hover] of [
      ["components/filters/QuickFiltersPalette.svelte", ".chip", ".chip:hover:not(:disabled)"],
      ["components/search-bar/SearchBar.svelte", ".tool", ".tool:hover:not(:disabled)"],
      ["components/settings/panels/ExcludePanel.svelte", "button[aria-pressed]", "button[aria-pressed]:hover:not(:disabled)"],
      ["components/sidebar/Sidebar.svelte", "li button[aria-pressed]", "li button[aria-pressed]:hover:not(:disabled)"]
    ]) {
      expect(look(file, rest), `${file} ${rest}`).toMatch(GRAY);
      expect(look(file, hover), `${file} ${hover}`).toMatch(WHITE);
    }
  });
});
