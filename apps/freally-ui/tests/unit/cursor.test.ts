// ⛔ The fleet's cursor (Build 4, TASK-031A; the owner, 2026-10-23): a ring
// with a dot at its heart, trailing the way the pointer goes, a little bigger
// over something to press, a little smaller while pressed — and only where
// the cursor would be the arrow or the hand. It comes from
// `Freally Bugs/cursor-kit`, synced into `src/cursor-kit/`, held there by
// `scripts/check-cursor-kit.mjs`. Ported from Freally Flipcopy's
// `src/lib/cursor.test.ts`, the reference.

import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { cursorKind, follow, mountCursor, PRESS_MIN_MS, reachOf } from "../../src/cursor-kit/cursor.js";

// The tests run from the web UI's root (as `about.test.ts` reads its files).
const SRC = resolve("src");

function filesUnder(dir: string, pattern: RegExp): string[] {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) out.push(...filesUnder(path, pattern));
    else if (pattern.test(name)) out.push(path);
  }
  return out;
}

/** This app's own files: never the kits' synced copies. */
const own = (pattern: RegExp) =>
  filesUnder(SRC, pattern).filter((f) => !/[\\/](cursor-kit|plot-kit|eula-kit|intro-kit)[\\/]/.test(f));

const stripCssComments = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, "");

describe("what the ring stands in for", () => {
  it("the arrow and the hand, nothing else", () => {
    for (const arrow of ["", "none", "default", "auto"]) expect(cursorKind(arrow, false)).toBe("arrow");
    expect(cursorKind("pointer", false)).toBe("hand");
    for (const meant of ["col-resize", "not-allowed", "text", "grab", "crosshair", "ns-resize"])
      expect(cursorKind(meant, false), meant).toBe("native");
    // where typing goes, `auto` is the text cursor
    expect(cursorKind("auto", true)).toBe("native");
  });

  it("every cursor Sourcerer's own styles ask for, but the arrow and the hand, stays the system's", () => {
    const asked = new Set<string>();
    for (const file of own(/\.(css|svelte)$/))
      for (const m of stripCssComments(readFileSync(file, "utf8")).matchAll(
        /(?<![-\w])cursor\s*:\s*([^;!}"]+)/g
      ))
        asked.add(m[1].trim());
    // the results' column splitter, and what can be pressed. ⚠ A disabled control is the kit's
    // since Build 5.9 (TASK-027 to 029): dimmed, with the arrow (`cursor: default`), as Oscillate's
    // are; no style of the app's asks for `not-allowed` any more.
    for (const known of ["col-resize", "pointer", "default"]) expect(asked).toContain(known);
    for (const value of asked) {
      if (["default", "pointer", "auto", "inherit", "none"].includes(value)) continue;
      expect(cursorKind(value, false), value).toBe("native");
    }
  });
});

describe("its ink", () => {
  it("is Freally green from the Freally UI kit's tokens, in both themes", () => {
    const kit = readFileSync(join(SRC, "cursor-kit", "cursor.css"), "utf8");
    expect(kit).toMatch(/var\(\s*--color-primary-ink\b/);
    // Since Build 5.9 (TASK-024) the palette is the UI kit's (`src/ui-kit/theme.css`), and this
    // app's own tokens redeclare none of it (`theme.test.ts`).
    const theme = readFileSync(join(SRC, "ui-kit", "theme.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    const token = (selector: string) => {
      const block = theme.slice(theme.indexOf(`${selector} {`));
      return /--color-primary-ink:\s*(#[0-9a-f]{6})/i.exec(block.slice(0, block.indexOf("}")))?.[1];
    };
    // the lime on the dark ground; the icon's shadow green on the light,
    // where the lime would be too faint to see (Flipcopy's two values)
    expect(token(":root[data-theme='dark']")).toBe("#79d920");
    expect(token(":root[data-theme='light']")).toBe("#2d6a06");
  });
});

describe("where it is mounted", () => {
  it("once, at the entry, before the first render", () => {
    const main = readFileSync(join(SRC, "main.ts"), "utf8");
    const mounted = main.indexOf("mountCursor()");
    expect(mounted).toBeGreaterThan(-1);
    expect(main.indexOf("./cursor-kit/cursor.css")).toBeGreaterThan(-1);
    // before Svelte draws anything (the root is the EULA gate since the
    // fleet's one form came in; whichever component it is, it comes after)
    const firstRender = main.search(/\bmount\(\w+/);
    expect(firstRender).toBeGreaterThan(-1);
    expect(mounted).toBeLessThan(firstRender);
    const elsewhere = own(/\.(ts|svelte)$/).filter(
      // the app's entry only: the Freally intro's window takes no mouse and mounts none
      // (the owner, 2026-11-22; `splash_window.test.ts`)
      (f) => !/(^|[\\/])main\.ts$/.test(f) && readFileSync(f, "utf8").includes("mountCursor(")
    );
    expect(elsewhere).toEqual([]);
  });

  it("the arrow and the hand are never asked for inline (a frame of the system's arrow would show)", () => {
    const sets = /style\.cursor\s*=|setProperty\(\s*['"]cursor['"]|style:cursor|style="[^"]*\bcursor\s*:/;
    const inline = own(/\.(ts|svelte)$/).flatMap((file) =>
      readFileSync(file, "utf8")
        .split(/\r?\n/)
        .flatMap((line, i) => (sets.test(line) ? [`${file.slice(SRC.length + 1)}:${i + 1}`] : []))
    );
    expect(inline).toEqual([]);
  });
});

describe("the trail", () => {
  it("moving down and left, the dot sits in the ring's lower left", () => {
    const ring = follow({ x: 0, y: 0 }, { x: -100, y: 100 }, 16, reachOf(1));
    expect(ring.x).toBeGreaterThan(-100);
    expect(ring.y).toBeLessThan(100);
  });
});

describe("on the page", () => {
  let frames: FrameRequestCallback[] = [];
  let unmount = () => {};
  const raf = window.requestAnimationFrame;
  const caf = window.cancelAnimationFrame;
  const box = () => document.querySelector(".freally-cursor")!;

  function at(el: Element, x = 50, y = 50) {
    el.dispatchEvent(new MouseEvent("pointermove", { bubbles: true, clientX: x, clientY: y }));
  }

  function made(markup: string): HTMLElement {
    const host = document.createElement("div");
    host.innerHTML = markup;
    document.body.append(host);
    return host.firstElementChild as HTMLElement;
  }

  beforeEach(() => {
    vi.useFakeTimers();
    frames = [];
    window.requestAnimationFrame = (cb) => frames.push(cb);
    window.cancelAnimationFrame = () => {};
    unmount = mountCursor({ reducedMotion: () => false });
  });

  afterEach(() => {
    unmount();
    document.body.replaceChildren();
    window.requestAnimationFrame = raf;
    window.cancelAnimationFrame = caf;
    vi.useRealTimers();
  });

  it("one overlay, the arrow already gone", () => {
    expect(document.querySelectorAll(".freally-cursor")).toHaveLength(1);
    expect(document.documentElement.classList.contains("freally-cursor-on")).toBe(true);
    mountCursor();
    expect(document.querySelectorAll(".freally-cursor")).toHaveLength(1);
  });

  it("over a button it grows; over the column splitter the system's col-resize stays", () => {
    at(made("<button>Search</button>"));
    expect(box().hasAttribute("data-hover")).toBe(true);
    at(made('<div class="splitter" style="cursor: col-resize"></div>'));
    expect(box().hasAttribute("data-native")).toBe(true);
    expect(box().hasAttribute("data-hover")).toBe(false);
    at(made("<input type=\"text\" />"));
    expect(box().hasAttribute("data-native")).toBe(true);
  });

  it("a click: a little smaller for at least PRESS_MIN_MS, then back", () => {
    const button = made("<button>Open</button>");
    at(button);
    button.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
    button.dispatchEvent(new MouseEvent("pointerup", { bubbles: true }));
    expect(box().hasAttribute("data-pressed")).toBe(true);
    vi.advanceTimersByTime(PRESS_MIN_MS);
    expect(box().hasAttribute("data-pressed")).toBe(false);
  });
});
