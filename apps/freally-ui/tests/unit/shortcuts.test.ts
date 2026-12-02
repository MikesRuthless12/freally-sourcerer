import { describe, it, expect } from "vitest";
import { BINDINGS, bindingRuns, claimsKey, formatShortcut, shortcutMatches } from "../../src/lib/commands/shortcuts";

describe("BINDINGS", () => {
  it("has no duplicate (key + modifiers) shapes", () => {
    const seen = new Set<string>();
    for (const b of BINDINGS) {
      const sig = JSON.stringify(b.shortcut);
      expect(seen.has(sig), `duplicate binding signature: ${sig}`).toBe(false);
      seen.add(sig);
    }
  });
  it("every binding targets a real command id", () => {
    // The CommandId type is enforced at compile time; runtime check just
    // asserts the table is non-empty and well-shaped.
    for (const b of BINDINGS) {
      expect(b.command).toMatch(/^[a-z_]+(\.[a-z_]+)+$/);
    }
  });
});

describe("shortcutMatches", () => {
  it("matches a Ctrl+S keydown to file.export_results binding", () => {
    const ev = new KeyboardEvent("keydown", { key: "s", ctrlKey: true });
    Object.defineProperty(ev, "code", { value: "KeyS" });
    const b = BINDINGS.find((b) => b.command === "file.export_results");
    expect(b).toBeDefined();
    // On non-Mac, mod === ctrl. shortcutMatches reads navigator.platform.
    // jsdom defaults to a Linux-ish UA, so ctrl matches mod.
    expect(shortcutMatches(ev, b!.shortcut)).toBe(true);
  });
  it("rejects a key without the required modifier", () => {
    const ev = new KeyboardEvent("keydown", { key: "s" });
    Object.defineProperty(ev, "code", { value: "KeyS" });
    const b = BINDINGS.find((b) => b.command === "file.export_results");
    expect(shortcutMatches(ev, b!.shortcut)).toBe(false);
  });
});

describe("formatShortcut", () => {
  it("renders mod-prefixed shortcuts", () => {
    const s = formatShortcut({ key: "s", mod: true });
    expect(s).toMatch(/Ctrl|⌘/);
    expect(s).toMatch(/S/);
  });
});

// Build 10 (TASK-056): a held Ctrl+N would open a search window at every repeat of the key.
describe("a key held down", () => {
  const key = (k: string, repeat: boolean, extra: KeyboardEventInit = {}) =>
    new KeyboardEvent("keydown", { key: k, ctrlKey: true, repeat, ...extra });

  it("opens one new search window, never one per repeat", () => {
    const newWindow = BINDINGS.find((b) => b.command === "file.new_window")!;
    expect(newWindow.once).toBe(true);
    expect(bindingRuns(key("n", false), newWindow)).toBe(true);
    expect(bindingRuns(key("n", true), newWindow)).toBe(false);
  });

  it("still repeats what is meant to repeat (Zoom In)", () => {
    const zoomIn = BINDINGS.find((b) => b.command === "view.zoom.in")!;
    expect(bindingRuns(key(zoomIn.shortcut.key, true, { shiftKey: zoomIn.shortcut.shift === true }), zoomIn)).toBe(true);
  });
});

// Gemini's review, B-39 (2026-12-01).
describe("keys in a text field, and digits with Shift", () => {
  const key = (init: KeyboardEventInit & { code: string }) => {
    const ev = new KeyboardEvent("keydown", init);
    Object.defineProperty(ev, "code", { value: init.code });
    return ev;
  };
  const binding = (command: string) => BINDINGS.find((b) => b.command === command)!;

  it("leaves a field its own undo, redo, cut, copy, paste and select all", () => {
    // Ctrl+Z in the search box undid the last delete or rename on disk.
    const ctrlZ = key({ key: "z", ctrlKey: true, code: "KeyZ" });
    expect(claimsKey(ctrlZ, binding("edit.undo"), true)).toBe(false);
    expect(claimsKey(ctrlZ, binding("edit.undo"), false)).toBe(true);
    for (const [k, command] of [
      ["x", "edit.cut"],
      ["c", "edit.copy"],
      ["v", "edit.paste"],
      ["a", "edit.select_all"],
    ] as const) {
      const ev = key({ key: k, ctrlKey: true, code: `Key${k.toUpperCase()}` });
      expect(claimsKey(ev, binding(command), true), command).toBe(false);
    }
    // Every other shortcut still works from a field.
    const ctrlS = key({ key: "s", ctrlKey: true, code: "KeyS" });
    expect(claimsKey(ctrlS, binding("file.export_results"), true)).toBe(true);
  });

  it("matches Ctrl+Shift+digit, which types a symbol", () => {
    // With Shift the key is "!" and the code "Digit1": neither was "1".
    const ev = key({ key: "!", ctrlKey: true, shiftKey: true, code: "Digit1" });
    expect(shortcutMatches(ev, binding("view.thumbs.xl").shortcut)).toBe(true);
    const six = key({ key: "^", ctrlKey: true, shiftKey: true, code: "Digit6" });
    expect(shortcutMatches(six, binding("view.details").shortcut)).toBe(true);
  });
});
