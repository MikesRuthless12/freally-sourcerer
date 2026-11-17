// ⛔⛔ OSCILLATE'S KIT, NUMBER FOR NUMBER (Build 5.9, TASK-027; the owner, 2026-11-17: "it should be
// the same as Oscillates look ... the kit"). `src/styles/kit.css` is Freally Oscillate's
// `src/styles/kit.css` whole, and `src/styles/controls.css` the sections of its `controls.css` this
// app draws (the command key, the slider, the text button), each with only the class prefix
// changed. Every rule is held here to Oscillate's, declaration for declaration, wherever its
// checkout is on the machine (`FREALLY_OSCILLATE_DIR`, else beside this repository); where it is
// not (the Linux leg's container), the rules are held to themselves.

import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const OURS = (file: string) => readFileSync(resolve("src", "styles", file), "utf8");
const OSCILLATE = resolve(process.env.FREALLY_OSCILLATE_DIR ?? join("..", "..", "..", "Freally Oscillate"), "src", "styles");
const here = existsSync(join(OSCILLATE, "kit.css"));
const THEIRS = (file: string) => readFileSync(join(OSCILLATE, file), "utf8");

/** Every rule of a stylesheet in order: its selector and its declarations, spaces made one way. */
function rules(css: string): string[] {
  return [...css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selector, body]) => {
    const decls = body
      .split(";")
      .map((d) => d.replace(/\s+/g, " ").trim())
      .filter(Boolean);
    return `${selector.replace(/\s+/g, " ").trim()} { ${decls.join("; ")} }`;
  });
}

const mapped = (css: string, from: string, to: string) => css.replaceAll(from, to);

describe("Oscillate's kit, number for number", () => {
  it("names no Oscillate class: every class is the app's own", () => {
    for (const file of ["kit.css", "controls.css"]) expect(rules(OURS(file)).filter((r) => /\.oscillate-/.test(r)), file).toEqual([]);
  });

  it("the on/off switch, the command key, the slider and the text button are all there", () => {
    const ours = rules(OURS("controls.css")).join("\n");
    for (const cls of [".freally-toggle", ".freally-toggle-knob", ".freally-hard-button", ".freally-hard-button-label", ".freally-hard-range", ".freally-textbutton"]) expect(ours).toContain(cls);
    expect(ours).not.toMatch(/freally-(knob|fader|meter|hard-toggle)\b/);
  });

  it.skipIf(!here)("kit.css is Oscillate's, rule for rule, in its order", () => {
    expect(rules(OURS("kit.css"))).toEqual(rules(mapped(THEIRS("kit.css"), "oscillate-kit-", "freally-kit-")));
  });

  it.skipIf(!here)("every rule of controls.css is one of Oscillate's, declaration for declaration", () => {
    const theirs = new Set(rules(mapped(THEIRS("controls.css"), "oscillate-", "freally-")));
    expect(rules(OURS("controls.css")).filter((rule) => !theirs.has(rule))).toEqual([]);
  });
});
