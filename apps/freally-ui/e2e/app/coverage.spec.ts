import { readFileSync } from "node:fs";

import { expect, handledSoFar, test } from "./window";

/**
 * ⛔ **The command check** (*THE RC MARK*, *The sweep and the guard*: nothing
 * unwired passes). Run last, after every other spec: every command the app
 * registers with Tauri (`src-tauri/src/lib.rs`'s `generate_handler!`) was
 * handled during the run — driven by a spec through the real interface — or is
 * listed in `coverage.json`'s `commandsNotDriven`, each with why.
 */

const coverage = JSON.parse(readFileSync("e2e/app/coverage.json", "utf8")) as {
  commandsNotDriven?: Record<string, string>;
};

/** Every command the app registers, read from its source: the last segment of each path. */
function registered(): string[] {
  const lib = readFileSync("src-tauri/src/lib.rs", "utf8");
  const start = lib.indexOf("tauri::generate_handler![");
  const end = lib.indexOf("]))", start);
  return lib
    .slice(start + "tauri::generate_handler![".length, end)
    .split("\n")
    .map((line) => line.replace(/\/\/.*$/, "").trim())
    .filter((line) => /^[\w:]+,?$/.test(line))
    .map((line) => line.replace(/,$/, "").split("::").pop()!)
    .sort();
}

test("every bridge command was driven by a spec, or is listed with why not @commands", () => {
  test.skip(process.env.SRC_APP_LEG_WHOLE !== "1", "a focused run drives only its own commands");
  const commands = registered();
  expect(commands.length, "the command list was read").toBeGreaterThan(50);
  const driven = new Set(handledSoFar());
  const excused = coverage.commandsNotDriven ?? {};
  const missing = commands.filter((c) => !driven.has(c) && !(c in excused));
  expect(missing, "commands no spec drove, and coverage.json gives no reason").toEqual([]);
  // A command listed as not driven that a spec now drives: the list is stale.
  const stale = Object.keys(excused).filter((c) => driven.has(c));
  expect(stale, "listed in commandsNotDriven, but a spec drove it").toEqual([]);
  // And every one listed is a real command.
  const unknown = Object.keys(excused).filter((c) => !commands.includes(c));
  expect(unknown, "commandsNotDriven names a command the app does not register").toEqual([]);
});
