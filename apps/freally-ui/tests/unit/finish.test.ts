// ⛔⛔ THE FINISH (Build 5.9, TASK-025): Freally Oscillate's direction C, "Hardware Modern"
// (`design-system/freally-oscillate/MASTER.md`; the owner, 2026-11-17: "it should be the same as
// Oscillates look"), on the Freally UI kit's two themes. Same layout and behaviour; new surfaces:
// panels on the chassis, inputs in recessed wells with a lit lower edge, dialogs on glass, menus
// raised, engraved group labels, one focus ring, mechanical motion that reduced motion stills.
// The one bold move is the kit's: the search band carries the chassis's seam of Freally green.

import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";

import { APP_CSS, blocks, DARK, LIGHT, lowPairs, OWN, ownFiles, SRC, uncommented } from "./tokens.parse";

const read = (path: string) => readFileSync(join(SRC, path), "utf8");
const ANIMATIONS = read("theme/animations.css");

/** Oscillate's direction C tokens (its `src/styles/tokens.css`), same names and values. */
const DIRECTION_C = [
  "--color-ctl-line",
  "--color-ctl-line-hover",
  "--color-well",
  "--color-cap-top",
  "--color-cap-bot",
  "--color-cap-latched",
  "--color-display-bg",
  "--color-display-ink",
  "--color-display-label",
  "--color-led-off",
  "--color-led-ring",
  "--color-menu-bg",
  "--color-menu-hover",
  "--kit-lit-edge",
  "--kit-well-shadow",
  "--kit-cap-hi",
  "--kit-raise",
  "--kit-display-glow",
  "--kit-led-glow",
  "--kit-chassis",
  "--kit-chassis-2",
  "--kit-brush"
];

const declaredIn = (css: string, selectors: string[]) =>
  new Set(blocks(css).filter((block) => selectors.includes(block.selector)).flatMap((block) => [...block.tokens.keys()]));

describe("the finish: Oscillate's direction C on the kit", () => {
  it("every direction C token is set for both themes, at Oscillate's values", () => {
    const dark = declaredIn(OWN[1], DARK);
    const light = declaredIn(OWN[2], [LIGHT]);
    expect(DIRECTION_C.filter((name) => !dark.has(name))).toEqual([]);
    // what is a `var()` of a kit colour in dark follows the theme on its own; the rest is set again
    const followsTheme = new Set(["--color-tip-bg", "--color-tip-ink"]);
    expect(DIRECTION_C.filter((name) => !light.has(name) && !followsTheme.has(name))).toEqual([]);
    const darkBlock = blocks(OWN[1]).find((block) => DARK.includes(block.selector))!.tokens;
    expect([darkBlock.get("--color-ctl-line"), darkBlock.get("--color-well"), darkBlock.get("--color-menu-bg")]).toEqual(["#636e66", "#0b0f0b", "#161c16"]);
  });

  it.each(["dark", "light"] as const)("every pair it draws reads in the %s theme", (which) => {
    const pairs: [string, string, number][] = [
      // a control's edge, 3:1 on everything it sits on
      ...["--bg-canvas", "--bg-surface", "--bg-surface-2", "--color-well", "--color-menu-bg"].map(
        (bg): [string, string, number] => ["--color-ctl-line", bg, 3]
      ),
      // words in a well, on a menu, on a cap
      ...["--color-well", "--color-menu-bg", "--color-menu-hover", "--color-cap-bot"].flatMap((bg): [string, string, number][] => [
        ["--text-primary", bg, 4.5],
        ["--text-secondary", bg, 4.5]
      ]),
      // the search field's syntax, in its well
      ...["--accent-cyan", "--success", "--warning", "--lens-content", "--lens-similarity"].map(
        (fg): [string, string, number] => [fg, "--color-well", 4.5]
      ),
      ["--color-display-ink", "--color-display-bg", 7],
      ["--color-display-label", "--color-display-bg", 4.5]
    ];
    expect(lowPairs(which, pairs)).toEqual([]);
  });

  it("every token the app's own code asks for without a fallback is defined somewhere", () => {
    const sources = [
      ...ownFiles(SRC),
      ...["ui-kit/theme.css", "plot-kit/css/plot.css", "cursor-kit/cursor.css", "eula-kit/css/eula.css"].map((p) => join(SRC, p)),
      ...["tokens.shared.css", "tokens.dark.css", "tokens.light.css", "animations.css"].map((f) => join(SRC, "theme", f))
    ];
    const defined = new Set<string>();
    for (const file of sources) {
      const text = readFileSync(file, "utf8");
      for (const [, name] of text.matchAll(/(--[\w-]+)\s*:(?!:)/g)) defined.add(name);
      for (const [, name] of text.matchAll(/style:(--[\w-]+)/g)) defined.add(name);
      for (const [, name] of text.matchAll(/setProperty\(\s*["'`](--[\w-]+)/g)) defined.add(name);
    }
    const missing: string[] = [];
    for (const file of ownFiles(SRC)) {
      const at = relative(SRC, file).replaceAll("\\", "/");
      for (const [, name] of readFileSync(file, "utf8").matchAll(/var\(\s*(--[\w-]+)\s*\)/g))
        if (!defined.has(name)) missing.push(`${at}: ${name}`);
    }
    expect([...new Set(missing)]).toEqual([]);
  });

  it("dialogs stand on glass over the scrim, and open with the kit's motion", () => {
    for (const file of ["components/common/Modal.svelte", "components/preview/QuickLook.svelte", "components/preview/HitViewer.svelte"]) {
      const css = read(file);
      for (const want of ["var(--glass-bg)", "var(--glass-blur)", "var(--glass-edge)", "var(--kit-raise)", "var(--scrim)", "kit-open var(--kit-t-open) var(--kit-ease)"])
        expect(css, `${file} ${want}`).toContain(want);
    }
  });

  it("menus and popovers are raised on the menu ground, and open with the kit's motion", () => {
    for (const file of [
      "components/menu/MenuBar.svelte",
      "components/results/ResultContextMenu.svelte",
      "components/bookmarks/BookmarksDropdown.svelte",
      "components/results/ColumnHeaderRow.svelte",
      "components/statusbar/StatsPopover.svelte",
      "components/search-bar/RegexBuilder.svelte",
      "components/ToastHost.svelte"
    ]) {
      const css = read(file);
      for (const want of ["var(--color-menu-bg)", "var(--color-ctl-line)", "var(--kit-raise)", "kit-open var(--kit-t-open) var(--kit-ease)"])
        expect(css, `${file} ${want}`).toContain(want);
    }
  });

  it("every field sits in a recessed well with its lit lower edge", () => {
    for (const file of [
      "components/settings/controls/TextInput.svelte",
      "components/settings/controls/NumberInput.svelte",
      "components/settings/controls/Dropdown.svelte",
      "components/settings/SettingsTreeNav.svelte",
      "components/search-bar/SearchBar.svelte",
      "components/search-bar/RefineBar.svelte",
      "components/search-bar/RegexBuilder.svelte"
    ]) {
      const css = read(file);
      for (const want of ["var(--color-well)", "var(--kit-well-shadow)", "0 1px 0 var(--kit-lit-edge)"]) expect(css, `${file} ${want}`).toContain(want);
    }
  });

  it("panels are the chassis; the search band carries the kit's seam of Freally green", () => {
    for (const [file, want] of [
      ["components/menu/MenuBar.svelte", "var(--kit-chassis-2)"],
      ["components/sidebar/Sidebar.svelte", "var(--kit-brush), var(--kit-chassis)"],
      ["components/statusbar/StatusBar.svelte", "var(--kit-chassis-2)"],
      ["components/results/ColumnHeaderRow.svelte", "var(--kit-chassis-2)"],
      ["components/preview/PreviewPane.svelte", "var(--kit-brush), var(--kit-chassis)"],
      ["components/settings/SettingsTreeNav.svelte", "var(--kit-brush), var(--kit-chassis)"],
      ["components/settings/SettingsButtonBar.svelte", "var(--kit-chassis-2)"],
      ["components/search-bar/SearchBar.svelte", "var(--chassis-fill)"]
    ] as const)
      expect(read(file), `${file} ${want}`).toContain(want);
  });

  it("group labels are engraved and groups split by rules, not boxes", () => {
    const section = read("components/settings/controls/Section.svelte");
    expect(section).toMatch(/letter-spacing:\s*0\.12em/);
    expect(section).toContain("text-shadow: 0 1px 0 var(--kit-lit-edge)");
    expect(section).not.toMatch(/border-left:\s*2px/);
  });

  it("one focus ring: 2 px of the focus green, 2 px off the control", () => {
    expect(uncommented(APP_CSS)).toMatch(/:focus-visible\s*\{\s*outline:\s*2px solid var\(--color-focus\);\s*outline-offset:\s*2px;/);
  });

  it("motion is the kit's, and reduced motion makes every change instant", () => {
    const shared = blocks(OWN[0]).find((block) => block.selector === ":root")!.tokens;
    expect(Object.fromEntries(["--kit-t-press", "--kit-t-hover", "--kit-t-open", "--kit-t-close", "--kit-ease"].map((n) => [n, shared.get(n)]))).toEqual({
      "--kit-t-press": "90ms",
      "--kit-t-hover": "120ms",
      "--kit-t-open": "160ms",
      "--kit-t-close": "100ms",
      "--kit-ease": "cubic-bezier(0.2, 0.7, 0.2, 1)"
    });
    const reduced = /@media \(prefers-reduced-motion: reduce\)\s*\{([\s\S]*)\}\s*$/.exec(uncommented(ANIMATIONS).trim())?.[1] ?? "";
    for (const name of ["--kit-t-press", "--kit-t-hover", "--kit-t-open", "--kit-t-close"]) expect(reduced).toMatch(new RegExp(`${name}:\\s*0ms`));
    expect(uncommented(APP_CSS)).toMatch(/@keyframes kit-open\s*\{\s*from\s*\{\s*opacity:\s*0;\s*transform:\s*translateY\(-4px\);/);
  });
});
