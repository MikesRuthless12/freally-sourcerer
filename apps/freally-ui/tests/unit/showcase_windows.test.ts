// ⛔ The owner, 2026-11-17: *"don't open up console windows with the app"*. The real-app recorder
// (`showcase/director.ts`) runs beside the app on his screen and starts console programs (ffmpeg,
// to probe it and to encode each take); a console program started without `windowsHide` opens a
// black window of its own on Windows, and closing it ends the take. Every process it starts hides
// its window (Build 5.9's review, slice E: the encode did not).

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { describe, expect, it } from "vitest";

const UI = resolve(__dirname, "..", "..");

/** Each `spawn(…)` / `spawnSync(…)` call in `source`, from its name to its closing parenthesis. */
function spawnCalls(source: string): string[] {
  const calls: string[] = [];
  const at = /\bspawn(?:Sync)?\(/g;
  for (let m = at.exec(source); m; m = at.exec(source)) {
    let depth = 0;
    let end = m.index + m[0].length - 1;
    for (; end < source.length; end += 1) {
      if (source[end] === "(") depth += 1;
      else if (source[end] === ")" && --depth === 0) break;
    }
    calls.push(source.slice(m.index, end + 1));
  }
  return calls;
}

describe("the real-app recorder", () => {
  it("starts every process with its window hidden", () => {
    const source = readFileSync(join(UI, "showcase", "director.ts"), "utf8");
    const calls = spawnCalls(source);
    expect(calls.length).toBeGreaterThan(0);
    for (const call of calls)
      expect(call, call.split("\n")[0]).toMatch(/windowsHide:\s*true/);
  });
});
