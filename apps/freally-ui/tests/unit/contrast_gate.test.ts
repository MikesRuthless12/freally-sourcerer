// ⛔ The contrast gate's own test (`scripts/check-contrast.mjs`, Build 5.9, TASK-030): every pair the
// app draws in, measured in both themes, holds AA; and a pair made too faint is named, with its
// theme and where it is drawn.

import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

// @ts-expect-error: a plain ES module, no types of its own
import { measure, PAIRS } from "../../scripts/check-contrast.mjs";

const SHEETS = ["src/ui-kit/theme.css", "src/theme/tokens.shared.css", "src/theme/tokens.dark.css", "src/theme/tokens.light.css"];

describe("the contrast gate", () => {
  it("measures every pair in both themes, and every one holds AA", () => {
    expect((PAIRS as unknown[]).length).toBeGreaterThan(60);
    expect(measure()).toEqual([]);
  });

  it("names a pair made too faint, with its theme and where it is drawn", () => {
    const root = mkdtempSync(join(tmpdir(), "sourcerer-contrast-"));
    try {
      for (const sheet of SHEETS) {
        mkdirSync(dirname(join(root, sheet)), { recursive: true });
        let css = readFileSync(resolve(sheet), "utf8");
        if (sheet.endsWith("tokens.dark.css")) css = css.replace("--lens-audio: #a855f7;", "--lens-audio: #3a2a4a;");
        writeFileSync(join(root, sheet), css);
      }
      const low = measure(root) as string[];
      expect(low.length).toBeGreaterThan(0);
      expect(low.every((line) => line.startsWith("dark: --lens-audio on "))).toBe(true);
      expect(low[0]).toMatch(/\(the audio lens's mark\) is \d\.\d\d:1, under 3:1$/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
});
