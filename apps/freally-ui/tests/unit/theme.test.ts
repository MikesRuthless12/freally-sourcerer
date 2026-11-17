import { readFileSync } from "node:fs";
import { relative, resolve } from "node:path";
import { describe, it, expect, beforeEach, afterEach, vi } from "vitest";
import { themeStore } from "../../src/lib/stores/theme.svelte";
import { APP_CSS, blocks, colour, DARK, KIT_CSS, LIGHT, lowPairs, OWN, ownFiles, SRC, theme, uncommented } from "./tokens.parse";

/**
 * The system's own theme, as the page reads it. jsdom has no `matchMedia`;
 * this one answers `(prefers-color-scheme: dark)` from `dark`, and `turn`
 * tells whoever listens that the system changed.
 */
function system(dark: boolean) {
  const listeners = new Set<() => void>();
  const query = {
    get matches() {
      return dark;
    },
    addEventListener: (_type: string, heard: () => void) => listeners.add(heard),
    removeEventListener: (_type: string, heard: () => void) => listeners.delete(heard)
  };
  vi.stubGlobal("matchMedia", () => query);
  return {
    turn(nowDark: boolean) {
      dark = nowDark;
      for (const heard of listeners) heard();
    }
  };
}

const shown = () => document.documentElement.getAttribute("data-theme");

describe("themeStore", () => {
  beforeEach(() => {
    system(true);
    themeStore.set("system");
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("starts in a valid state", () => {
    expect(["system", "light", "dark"]).toContain(themeStore.choice);
  });

  it("set('dark') applies data-theme attribute", () => {
    themeStore.set("dark");
    expect(themeStore.choice).toBe("dark");
    expect(shown()).toBe("dark");
  });

  // The fleet's rule (the Freally UI kit, and every kit that follows it): the
  // app writes `data-theme` on <html>, always, and an app that offers System
  // resolves it and writes the attribute. Before 2026-11-16 System removed
  // the attribute and left the choice to `prefers-color-scheme` in the app's
  // own tokens — which a kit's stylesheet cannot see: the plot kit's screens
  // (dark by default, light under `:root[data-theme='light']`) stayed dark in
  // a light app.
  it("set('system') writes the theme the system shows: the attribute is never absent", () => {
    system(false);
    themeStore.set("dark");
    themeStore.set("system");
    expect(themeStore.choice).toBe("system");
    expect(shown()).toBe("light");

    system(true);
    themeStore.set("system");
    expect(shown()).toBe("dark");
  });

  it("follows the system when it changes, while System is the choice", () => {
    const os = system(true);
    themeStore.set("system");
    expect(shown()).toBe("dark");
    os.turn(false);
    expect(shown()).toBe("light");
    os.turn(true);
    expect(shown()).toBe("dark");
  });

  it("a chosen theme is not moved by the system", () => {
    const os = system(true);
    themeStore.set("light");
    os.turn(true);
    os.turn(false);
    expect(shown()).toBe("light");
    themeStore.set("dark");
    os.turn(false);
    expect(shown()).toBe("dark");
  });

  it("shows dark where the system cannot be asked", () => {
    vi.stubGlobal("matchMedia", undefined);
    themeStore.set("system");
    expect(shown()).toBe("dark");
  });

  it("cycle() walks system → light → dark → system", () => {
    themeStore.set("system");
    themeStore.cycle();
    expect(themeStore.choice).toBe("light");
    themeStore.cycle();
    expect(themeStore.choice).toBe("dark");
    themeStore.cycle();
    expect(themeStore.choice).toBe("system");
  });
});

// ⛔⛔ THE PALETTE IS THE FREALLY UI KIT'S (Build 5.9, TASK-024; the owner, 2026-10-06: light and
// dark on Freally green in every app; 2026-11-17: "the same as Oscillates look"). The kit
// (`src/ui-kit/theme.css`, synced, never edited) and Sourcerer's own tokens on it are read as
// text and each theme resolved here: jsdom does not apply `:root[data-theme='light']` to a
// computed style, so asking a rendered document would give the dark value in both themes.

describe("the palette is the Freally UI kit's", () => {
  it("app.css takes the kit first, and Sourcerer's tokens redeclare none of it", () => {
    const imports = [...APP_CSS.matchAll(/@import\s+"([^"]+)"/g)].map(([, path]) => path);
    expect(imports[0]).toBe("./ui-kit/theme.css");
    const kit = new Set(blocks(KIT_CSS).flatMap((block) => [...block.tokens.keys()]));
    const redeclared = OWN.flatMap(blocks).flatMap((block) => [...block.tokens.keys()].filter((name) => kit.has(name)));
    expect(redeclared).toEqual([]);
  });

  it("Sourcerer's names are the kit's colours, and its accents Freally green", () => {
    const shared = blocks(OWN[0]).find((block) => block.selector === ":root")!.tokens;
    expect(Object.fromEntries(["--bg-canvas", "--bg-surface", "--bg-surface-2", "--text-primary", "--text-secondary", "--border", "--danger"].map((name) => [name, shared.get(name)]))).toEqual({
      "--bg-canvas": "var(--color-bg)",
      "--bg-surface": "var(--color-surface)",
      "--bg-surface-2": "var(--color-surface-2)",
      "--text-primary": "var(--color-text)",
      "--text-secondary": "var(--color-text-2)",
      "--border": "var(--color-border)",
      "--danger": "var(--color-error)"
    });
    for (const accent of ["--accent-cyan", "--accent-orange", "--accent-violet"])
      expect(shared.get(accent), accent).toBe("var(--color-primary-ink)");
  });

  it("exactly two themes: only the kit's selectors, and no colour-scheme media query", () => {
    const selectors = new Set(OWN.flatMap(blocks).map((block) => block.selector));
    for (const selector of selectors) expect([...DARK, LIGHT]).toContain(selector);
    for (const css of [APP_CSS, ...OWN]) expect(uncommented(css)).not.toMatch(/prefers-color-scheme|:not\(\[data-theme\]\)/);
  });

  it("every colour is in the token files: no hex value anywhere else in the app's own code", () => {
    // A colour input's value where there is no colour yet: a format the input demands, not a
    // colour shown.
    const allowed = [{ file: "components/settings/panels/FontsAndColorsPanel.svelte", text: 'return "#000000";' }];
    const found: string[] = [];
    for (const file of [...ownFiles(SRC), resolve("index.html"), resolve("splash.html")]) {
      const at = relative(SRC, file).replaceAll("\\", "/");
      const text = readFileSync(file, "utf8").replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, "");
      for (const line of text.split(/\r?\n/)) {
        const code = line.replace(/(^|\s)\/\/.*$/, "");
        if (allowed.some((allow) => allow.file === at && code.includes(allow.text))) continue;
        for (const [hex] of code.matchAll(/#[0-9a-fA-F]{3,8}\b/g)) found.push(`${at}: ${hex}`);
      }
    }
    expect(found).toEqual([]);
  });

  it("the window's first frame is the kit's dark ground", () => {
    const conf = JSON.parse(readFileSync(resolve("src-tauri", "tauri.conf.json"), "utf8"));
    const window = conf.app.windows.find((w: { label?: string }) => (w.label ?? "main") === "main");
    expect(window.backgroundColor.toLowerCase()).toBe(colour(theme("dark"), "--color-bg").toLowerCase());
  });

  it.each(["dark", "light"] as const)("every pair reads in the %s theme: words 4.5:1, marks 3:1", (which) => {
    const grounds = ["--bg-canvas", "--bg-surface", "--bg-surface-2"];
    const words = ["--text-primary", "--text-secondary", "--accent-cyan", "--success", "--warning", "--danger", "--lens-filename", "--lens-content", "--lens-similarity"];
    const pairs: [string, string, number][] = [
      ...words.flatMap((fg) => grounds.map((bg): [string, string, number] => [fg, bg, 4.5])),
      ...grounds.map((bg): [string, string, number] => ["--lens-audio", bg, 3]),
      // A fill under the ground's own ink: a main button, a chosen row, a found mark, Delete.
      ...["--accent-cyan", "--warning", "--danger"].map((fill): [string, string, number] => ["--bg-canvas", fill, 4.5])
    ];
    expect(lowPairs(which, pairs)).toEqual([]);
  });
});