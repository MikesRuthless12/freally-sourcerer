// ⛔ The title bar Sourcerer draws for itself (the owner, 2026-11-17): *"ensure that the mouse with
// the circle and the dot in the middle works on the title bar … too"*, and *"the titlebar color
// needs to change with the light and dark … like my other apps do"*. The system's bar can't show
// the fleet ring and was fixed to dark, so the window is borderless and the page draws the bar:
// the icon, the name, and − □ ✕, after Freally Wavelyne's `Titlebar.tsx` and `WindowControls.tsx`.
//
// Pinned here, each a way it goes wrong unseen:
//   * the window has no system bar, and may do what the drawn one asks (the permissions);
//   * the bar drags the window, and its buttons don't (the classic custom-titlebar bug: a drag
//     region over the close button, which then never closes);
//   * each button does what it says, and Maximize says Restore Down once the window fills the screen;
//   * its colours are the theme's tokens, so it follows light and dark, and it asks for no cursor
//     but the ring's;
//   * it is above the EULA and the app both, so the window can be moved and closed from the first
//     frame.

import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";

const win = vi.hoisted(() => ({
  minimize: vi.fn(async () => {}),
  toggleMaximize: vi.fn(async () => {}),
  close: vi.fn(async () => {}),
  isMaximized: vi.fn(async () => false)
}));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => win }));

import TitleBar from "../../src/components/titlebar/TitleBar.svelte";

const ROOT = resolve(".");
const read = (...p: string[]) => readFileSync(join(ROOT, ...p), "utf8");
const flush = () => new Promise((r) => setTimeout(r, 0));

describe("the window", () => {
  it("has no system title bar", () => {
    const conf = JSON.parse(read("src-tauri", "tauri.conf.json"));
    expect(conf.app.windows[0].decorations).toBe(false);
  });

  it("lets the drawn bar minimise, maximise, close and move it", () => {
    const caps = JSON.parse(read("src-tauri", "capabilities", "default.json")).permissions as string[];
    for (const p of [
      "core:window:allow-minimize",
      // the app leg brings the window back after pressing − (`e2e/app/titlebar.spec.ts`)
      "core:window:allow-unminimize",
      "core:window:allow-toggle-maximize",
      "core:window:allow-is-maximized",
      "core:window:allow-close",
      "core:window:allow-start-dragging",
      "core:window:allow-internal-toggle-maximize"
    ])
      expect(caps, p).toContain(p);
  });

  it("draws the bar above the EULA and the app both", () => {
    const root = read("src", "Root.svelte");
    const bar = root.indexOf("<TitleBar");
    expect(bar).toBeGreaterThan(-1);
    expect(bar).toBeLessThan(root.indexOf("<App"));
    expect(bar).toBeLessThan(root.indexOf("<EulaGate"));
  });

  // ⛔ The owner, 2026-11-18: *"if i resized the app enough that it lost it's titlebar and i couldn't
  // get it back"*. Under View › Zoom, `100vh` stays the window's height while the page it sits in
  // shrinks by the zoom, so what is below the bar overflowed `body` (at 110 % and 900 × 600, by
  // 55 px); `body` cannot be scrolled by hand (`overflow: hidden`) but focus scrolls it, and the
  // bar went up and out for good. Sized from its parent, it zooms with everything else.
  it("sizes what is below the bar from the page, never the window, so a zoom never pushes the bar out", () => {
    const root = read("src", "Root.svelte").replace(/\/\*[\s\S]*?\*\//g, "");
    const below = root.match(/\.below-title\s*\{([^}]*)\}/)?.[1] ?? "";
    expect(below).toMatch(/height:\s*calc\(100%\s*-\s*var\(--titlebar-height\)\)/);
    expect(root).not.toMatch(/\d+(vh|dvh|svh|lvh)\b/);
  });
});

describe("the bar", () => {
  beforeEach(() => {
    for (const fn of Object.values(win)) fn.mockClear();
    win.isMaximized.mockResolvedValue(false);
  });
  afterEach(() => cleanup());

  it("drags the window from its ground and its name, never from its buttons", () => {
    render(TitleBar);
    const bar = screen.getByTestId("titlebar");
    expect(bar.hasAttribute("data-tauri-drag-region")).toBe(true);
    expect(screen.getByText("Freally Sourcerer").hasAttribute("data-tauri-drag-region")).toBe(true);
    // the icon moves the window too, and never starts a drag of its own picture
    const icon = bar.querySelector("img")!;
    expect(icon.hasAttribute("data-tauri-drag-region")).toBe(true);
    expect(icon.getAttribute("draggable")).toBe("false");
    // ⚠ Tauri starts the drag only from the element that carries the mark itself, so a button
    // inside the bar is clickable as long as it has none of its own.
    const buttons = [...bar.querySelectorAll("button")];
    expect(buttons).toHaveLength(3);
    for (const button of buttons) expect(button.hasAttribute("data-tauri-drag-region")).toBe(false);
  });

  it("minimises, maximises and closes, each by its own button", async () => {
    render(TitleBar);
    await fireEvent.click(screen.getByRole("button", { name: "Minimize" }));
    expect(win.minimize).toHaveBeenCalledTimes(1);
    await fireEvent.click(screen.getByRole("button", { name: "Maximize" }));
    expect(win.toggleMaximize).toHaveBeenCalledTimes(1);
    await fireEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(win.close).toHaveBeenCalledTimes(1);
  });

  it("says Restore Down once the window fills the screen", async () => {
    win.isMaximized.mockResolvedValue(true);
    render(TitleBar);
    await flush();
    expect(screen.getByRole("button", { name: "Restore Down" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Maximize" })).toBeNull();
  });

  it("each button says its name on hover, as every icon-only control does", () => {
    render(TitleBar);
    for (const name of ["Minimize", "Maximize", "Close"])
      expect(screen.getByRole("button", { name }).getAttribute("data-tip")).toBe(name);
  });
});

describe("its look", () => {
  const style = () => {
    const src = read("src", "components", "titlebar", "TitleBar.svelte");
    return src.slice(src.indexOf("<style>")).replace(/\/\*[\s\S]*?\*\//g, "");
  };

  it("is painted from the theme's tokens, so it follows light and dark", () => {
    const css = style();
    expect(css).toMatch(/\.titlebar\s*\{[^}]*background:\s*var\(--bg-canvas\)/);
    expect(css).toMatch(/color:\s*var\(--text-secondary\)/);
    // no colour of its own: even the ✕'s red under the pointer is a token (`tokens.shared.css`)
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(css).toMatch(/\.close:hover\s*\{[^}]*var\(--color-window-close\)/);
  });

  it("asks for no cursor of its own, so the ring shows on it", () => {
    expect(style()).not.toMatch(/cursor\s*:/);
  });
});

// ⛔⛔ THE NAME IN THE TITLE BAR (the owner, 2026-12-04, a fleet rule): the bar
// carries the app's name as plain text in the theme's colours, like any
// desktop app ("Plain text"), and no wordmark anywhere in the window.
describe("the name in the title bar", () => {
  const read = (p: string) => readFileSync(join(__dirname, "..", "..", p), "utf8");
  it("is plain text: no gradient, no clipped fill, no transparent letters", () => {
    const css = /\.name\s*\{([^}]*)\}/.exec(read("src/components/titlebar/TitleBar.svelte"))?.[1] ?? "";
    expect(css).not.toMatch(/gradient|background-clip|transparent/);
  });
  it("has no wordmark anywhere in the window", () => {
    const walk = (dir: string): string[] =>
      readdirSync(join(__dirname, "..", "..", dir), { withFileTypes: true }).flatMap((e) =>
        e.isDirectory() ? walk(`${dir}/${e.name}`) : /\.(svelte|ts|css)$/.test(e.name) ? [`${dir}/${e.name}`] : [],
      );
    // the synced UI kit (src/ui-kit) still names the old tokens until the kit drops them
    expect(walk("src").filter((f) => !f.startsWith("src/ui-kit/") && /wordmark/i.test(read(f)))).toEqual([]);
  });
});
