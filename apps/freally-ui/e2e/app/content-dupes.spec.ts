import { existsSync, mkdirSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { answerDialogs, expect, invoke, pick, RESULTS, search, test } from "./window";

/**
 * Duplicates by content (SRC-N22, Build 7, TASK-039) and the clean-up (TASK-041A) on the real app.
 * Two copies of a picture under different names, in different folders, group under one header
 * saying their contents are the same; a third file the same size, apart only past its first 64 KiB,
 * does not join them. Edit › Select Duplicates keeps one and selects the rest; Delete sends them to
 * the Recycle Bin after asking, and Edit › Undo brings them back. The tree is the spec's own (no
 * `srcfx` in any name, so no other spec finds it), out of the index again before each test ends, as
 * the benchmark's is.
 */

const TREE = resolve(RESULTS, "content-twins");
const ID = "content-twins-of-the-app-leg";
const HOLIDAY = join(TREE, "photos", "twinpic-holiday.jpg");
const COPY = join(TREE, "backup", "twinpic-IMG_0042 (copy).jpg");
const EDITED = join(TREE, "photos", "twinpic-edited.jpg");

async function countNow(page: Page): Promise<number> {
  const text = (await page.getByTestId("result-count").textContent()) ?? "";
  return Number((/\d[\d,]*/.exec(text)?.[0] ?? "NaN").replace(/,/g, ""));
}

async function untilCounted(page: Page, query: string, want: number): Promise<void> {
  await expect
    .poll(
      async () => {
        await search(page, query);
        return countNow(page);
      },
      { timeout: 30_000, intervals: [250] }
    )
    .toBe(want);
}

/** The twins indexed for `body`, and out of the index again after it, whatever happens. */
async function withTwins(page: Page, body: () => Promise<void>): Promise<void> {
  const photo = Buffer.from(Array.from({ length: 150_000 }, (_, i) => i % 241));
  const apart = Buffer.from(photo);
  apart[apart.length - 1] ^= 1;
  rmSync(TREE, { recursive: true, force: true });
  mkdirSync(join(TREE, "photos"), { recursive: true });
  mkdirSync(join(TREE, "backup"), { recursive: true });
  writeFileSync(HOLIDAY, photo);
  writeFileSync(COPY, photo);
  writeFileSync(EDITED, apart);
  // The copy in the backup is the older of the two.
  utimesSync(COPY, new Date("2024-01-01"), new Date("2024-01-01"));
  try {
    await invoke(page, "folders_add", {
      folder: {
        id: ID,
        path: TREE,
        monitor_changes: true,
        buffer_kb: 0,
        rescan_on_full_buffer: true,
        rescan_schedule: { kind: "never" }
      }
    });
    await untilCounted(page, "twinpic", 3);
    await body();
  } finally {
    rmSync(join(TREE, "photos"), { recursive: true, force: true });
    rmSync(join(TREE, "backup"), { recursive: true, force: true });
    const listed = await invoke<{ id: string }[]>(page, "folders_list").catch(() => []);
    if (listed.some((f) => f.id === ID)) {
      await invoke(page, "folders_rescan", { id: ID }).catch(() => undefined);
      await untilCounted(page, "twinpic", 0).catch(() => undefined);
      await invoke(page, "folders_remove", { id: ID }).catch(() => undefined);
    }
    rmSync(TREE, { recursive: true, force: true });
  }
  await search(page, "twinpic");
  expect(await countNow(page)).toBe(0);
}

test("two copies under other names group by their bytes; one apart past 64 KiB does not @dupe-content", async ({
  window: page
}) => {
  test.setTimeout(120_000);
  await withTwins(page, async () => {
    await search(page, "twinpic dupe:content");
    const results = page.getByTestId("results");
    await expect(results.locator(".group-header")).toHaveCount(1);
    // Fluent isolates each value with invisible marks: matched round them.
    await expect(results.locator(".group-label")).toHaveText(/Same contents · \u2068?146(\.\d)? KB\u2069?/);
    await expect(results.locator(".group-meta")).toContainText(/\u2068?2\u2069? copies/);
    await expect(results.locator(".cell.name", { hasText: "twinpic-holiday.jpg" })).toBeVisible();
    await expect(results.locator(".cell.name", { hasText: "twinpic-IMG_0042 (copy).jpg" })).toBeVisible();
    await expect(results.locator(".cell.name", { hasText: "twinpic-edited.jpg" })).toHaveCount(0);
    // Every file compared in one pass: nothing left to say.
    await expect(page.getByTestId("comparing")).toHaveCount(0);
  });
});

test("keep the oldest, select the rest, delete them to the Recycle Bin after asking, Undo brings them back, and the result menu's Delete asks the same @clean-up-select", async ({
  window: page
}) => {
  test.setTimeout(120_000);
  await withTwins(page, async () => {
    await search(page, "twinpic dupe:content");
    const rows = page.getByTestId("results").getByRole("option");
    await expect(rows).toHaveCount(2);

    await pick(page, "Edit", "Select Duplicates", "Keep the Oldest");
    await expect(page.getByTestId("result-count")).toContainText(/\u2068?1\u2069? selected/);
    await expect(rows.filter({ hasText: "twinpic-holiday.jpg" })).toHaveAttribute("aria-selected", "true");
    await expect(rows.filter({ hasText: "twinpic-IMG_0042 (copy).jpg" })).toHaveAttribute("aria-selected", "false");

    // Asked first; "No" deletes nothing.
    await answerDialogs(page, "No");
    await pick(page, "Edit", "Delete…");
    await page.waitForTimeout(500);
    expect(existsSync(HOLIDAY), "declined: still on disk").toBe(true);

    await answerDialogs(page, "Yes");
    await pick(page, "Edit", "Delete…");
    await expect.poll(() => existsSync(HOLIDAY), { timeout: 15_000 }).toBe(false);
    await untilCounted(page, "twinpic-holiday", 0);
    expect(existsSync(COPY), "the kept copy stays").toBe(true);

    await pick(page, "Edit", "Undo");
    await expect.poll(() => existsSync(HOLIDAY), { timeout: 15_000 }).toBe(true);
    await untilCounted(page, "twinpic-holiday", 1);

    // The result menu's Delete… asks the same question (declined here: nothing goes).
    await answerDialogs(page, "No");
    await page.getByTestId("results").getByRole("option").filter({ hasText: "twinpic-holiday.jpg" }).click({ button: "right" });
    await page.getByRole("menuitem", { name: "Delete…", exact: true }).click();
    await page.waitForTimeout(500);
    expect(existsSync(HOLIDAY), "declined from the result menu: still on disk").toBe(true);
  });
});

test("a duplicate search's statistics say its groups and what keeping one of each frees @clean-up-frees", async ({
  window: page
}) => {
  test.setTimeout(120_000);
  await withTwins(page, async () => {
    await search(page, "twinpic dupe:content");
    await page.getByTestId("result-count").click();
    const popover = page.getByRole("dialog");
    await expect(popover.getByTestId("stats-dupe-groups").locator("dd")).toHaveText("1");
    await expect(popover.getByTestId("stats-dupe-freed").locator("dd")).toHaveText(/^146(\.\d)? KB$/);
    await page.keyboard.press("Escape");
    // Any other search says neither.
    await search(page, "twinpic");
    await page.getByTestId("result-count").click();
    await expect(page.getByRole("dialog").locator(".totals")).toBeVisible();
    await expect(page.getByRole("dialog").getByTestId("stats-dupe-groups")).toHaveCount(0);
    await page.keyboard.press("Escape");
  });
});
