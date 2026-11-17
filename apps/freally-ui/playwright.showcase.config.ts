import { defineConfig } from "@playwright/test";

/**
 * The feature videos (`npm run showcase`), filmed in the real release app over CDP (Build 5.9,
 * TASK-031): `scripts/e2e-app.mjs --showcase` builds and starts the shipped app on the app leg's
 * scratch profile and sets `SHOWCASE_CDP` and `SHOWCASE_OUT`. After Freally MIDI Master's.
 *
 * ⚠ One worker and in order: there is one app window, and every tour drives it. No web server:
 * nothing here runs against Vite.
 */
export default defineConfig({
  testDir: "./showcase",
  testMatch: "*.tour.ts",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 300_000,
  reporter: "list",
  // ⚠ A gesture aimed at nothing fails in 20 s and names its target, rather than holding a take
  // open until the five-minute test timeout.
  use: { actionTimeout: 20_000 }
});
