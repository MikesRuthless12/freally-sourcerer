import { spawnSync } from "node:child_process";

import { allowErrors, appProcessId, expect, found, test } from "./window";

/**
 * The indexer ended under the app (a crash, Task Manager's End task) is started again by the app
 * itself, and the app goes on answering (TASK-031C; found 2026-11-17: the app never started it
 * again, so every search failed until the app was closed and opened). The leg ends the app's own
 * indexer by its pid, never another copy's: the child of this app's process.
 */

/** The pid of the indexer this app started, or 0. */
function indexerOf(app: number): number {
  const run = spawnSync(
    "powershell",
    [
      "-NoProfile",
      "-Command",
      `(Get-CimInstance Win32_Process -Filter "ParentProcessId=${app} AND Name='freally-indexd.exe'" | Select-Object -First 1).ProcessId`
    ],
    { encoding: "utf8", windowsHide: true }
  );
  return Number(run.stdout.trim()) || 0;
}

test("the indexer, ended, is started again by the app and answers @indexer-restart", async ({ window: page }, info) => {
  test.setTimeout(120_000);
  // The calls that were in flight when it went fail, and are kept as the app's faults: meant here.
  allowErrors(info, /transport closed|the indexer|connection/i);
  expect(await found(page, "srcfx-notes")).toEqual(["srcfx-notes-alpha.txt"]);
  const before = indexerOf(appProcessId());
  expect(before, "the app's own indexer").toBeGreaterThan(0);

  // The error a person sees meanwhile asks whether it was the app's own fault (Report this):
  // the statistics, opened the moment the indexer is gone, fail with its words, and the page
  // asks `report_find` (this build has no report key: it answers none, and draws no button).
  // ⚠ The app starts its indexer again within a fraction of a second, so the statistics may
  // answer instead: ended again, up to three times.
  const count = page.getByTestId("result-count");
  await test.step("the statistics fail while the indexer is gone", async () => {
    let failed = false;
    for (let attempt = 0; attempt < 3 && !failed; attempt++) {
      const pid = indexerOf(appProcessId());
      if (pid > 0) spawnSync("taskkill", ["/PID", String(pid), "/F"], { stdio: "ignore", windowsHide: true });
      await count.click();
      failed = await page
        .locator("p.error")
        .filter({ hasText: /transport closed|connection/i })
        .waitFor({ timeout: 3_000 })
        .then(() => true, () => false);
      // Closed as a person closes it: Esc (the popover's scrim covers the count, as it should).
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog", { name: "Result statistics" })).toHaveCount(0);
      if (!failed) await expect.poll(() => indexerOf(appProcessId()), { timeout: 30_000 }).toBeGreaterThan(0);
    }
    expect(failed, "the statistics failed while the indexer was gone").toBe(true);
    await expect(page.getByRole("button", { name: /report/i })).toHaveCount(0);
  });

  // Started again, a new process, and answering: no restart of the app, no rescan asked.
  await test.step("a new indexer", async () => {
    await expect.poll(() => indexerOf(appProcessId()), { timeout: 30_000 }).not.toBe(before);
  });
  await test.step("search answers again", async () => {
    await expect
      .poll(() => found(page, "srcfx-notes").catch(() => [] as string[]), { timeout: 30_000 })
      .toEqual(["srcfx-notes-alpha.txt"]);
  });
  // …and told the saved settings again (the indexer keeps none across its own start): the
  // property lens still answers as Options says.
  await test.step("the saved settings told again", async () => {
    expect(await found(page, "srcfx width:>1500")).toEqual(["srcfx-wide-photo.png"]);
  });
});
