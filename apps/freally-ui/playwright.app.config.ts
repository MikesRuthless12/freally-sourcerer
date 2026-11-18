import { defineConfig } from "@playwright/test";

/**
 * ⛔ **The app leg** (`npm run test:e2e:app` at the repo root; *THE RELEASE
 * APP, END TO END*; Build 4, TASK-005): the REAL app — the release
 * `freally-sourcerer.exe` and the `freally-indexd.exe` it starts, its WebView2 window,
 * its bridge — driven over the Chrome DevTools Protocol. `scripts/e2e-app.mjs`
 * builds it with the test doors (`src-tauri/src/e2e.rs`), starts a portable
 * copy with a DevTools port, and points these specs at it (`SRC_CDP`).
 * Freally MIDI Master's leg, ported.
 *
 * One window, one state: the specs run in order, one at a time, each building
 * on the last. The first run (the wizard: the leg's own folder to index) is
 * answered once, first; `last` (what changes everything the others stand on:
 * every setting reset, the index rebuilt) after them; `coverage` after every
 * other.
 */
const RESULTS = process.env.SRC_APP_LEG_RESULTS ?? "test-results-app";

export default defineConfig({
  testDir: "e2e/app",
  fullyParallel: false,
  workers: 1,
  // ⛔ A spec that passes only on a retry is a failure.
  retries: 0,
  timeout: 120_000,
  expect: { timeout: 20_000 },
  reporter: [["list"], ["json", { outputFile: `${RESULTS}/report.json` }]],
  outputDir: `${RESULTS}/output`,
  projects: [
    { name: "first-run", testMatch: /first-run\.spec\.ts$/ },
    {
      name: "window",
      testIgnore: /(first-run|last|sweep|coverage)\.spec\.ts$/,
      dependencies: ["first-run"]
    },
    { name: "last", testMatch: /(last|sweep)\.spec\.ts$/, dependencies: ["window"] },
    { name: "coverage", testMatch: /coverage\.spec\.ts$/, dependencies: ["last"] }
  ]
});
