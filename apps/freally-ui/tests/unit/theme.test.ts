import { describe, it, expect, beforeEach, afterEach, vi } from "vitest";
import { themeStore } from "../../src/lib/stores/theme.svelte";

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
