// Build 5, TASK-020: the app calls itself Freally Sourcerer wherever a
// person reads it: every message in all 18 languages, the menus, and the
// installer's description. "Freally" alone is the company's name, not the
// app's. Two names stay as they are: the `.srcb` format, the Freally Bundle,
// is a format's name; and the `freally` command, the `freally://` scheme and
// the crate names are not words a person reads as the app's name (Open
// decision 15).

import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const ROOT = resolve("../..");
const FORMAT_NAMES = new Set(["settings-flists-format-srcb", "menu-edit-copy-as-bundle-ref"]);
// "Freally" not followed by "Sourcerer" (German joins compounds with a
// hyphen: Freally-Sourcerer-Hilfe; Dutch: Freally Sourcerer-website).
const BARE = /Freally(?![ -]Sourcerer)/;

function messages(code: string): [string, string][] {
  const text = readFileSync(resolve(ROOT, "locales", code, "freally.ftl"), "utf8");
  const out: [string, string][] = [];
  let key = "";
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith("#") || !line.trim()) continue;
    const m = /^([a-z][\w-]*)\s*=\s?(.*)$/.exec(line);
    if (m) {
      key = m[1];
      out.push([key, m[2]]);
    } else if (key) {
      out.push([key, line.trim()]);
    }
  }
  return out;
}

describe("one name: Freally Sourcerer", () => {
  const codes = readdirSync(resolve(ROOT, "locales"));

  it("every message in every language names the app in full", () => {
    expect(codes.length).toBe(18);
    const bare = codes.flatMap((code) =>
      messages(code)
        .filter(([key, value]) => !FORMAT_NAMES.has(key) && BARE.test(value))
        .map(([key, value]) => `${code}/${key}: ${value}`)
    );
    expect(bare).toEqual([]);
  });

  it("the menus name it in full", () => {
    const spec = readFileSync(resolve("src/lib/commands/menu_spec.ts"), "utf8");
    const strings = [...spec.matchAll(/(?:label|hint): "([^"]*)"/g)].map((m) => m[1]);
    expect(strings.filter((s) => BARE.test(s) && !s.includes("Freally Bundle"))).toEqual([]);
  });

  it("the installer's description names it in full", () => {
    const conf = JSON.parse(readFileSync(resolve("src-tauri/tauri.conf.json"), "utf8")) as {
      productName: string;
      bundle: { longDescription: string };
    };
    expect(conf.productName).toBe("Freally Sourcerer");
    expect(BARE.test(conf.bundle.longDescription)).toBe(false);
  });
});
