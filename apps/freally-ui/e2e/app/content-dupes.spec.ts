import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { expect, invoke, RESULTS, search, test } from "./window";

/**
 * Duplicates by content (SRC-N22, Build 7, TASK-039) on the real app: two copies of a picture
 * under different names, in different folders, group under one header that says their contents
 * are the same; a third file the same size, apart only past its first 64 KiB, does not join them.
 * The tree is the spec's own (no `srcfx` in any name, so no other spec finds it), out of the index
 * again before it ends, as the benchmark's is.
 */

const TREE = resolve(RESULTS, "content-twins");
const ID = "content-twins-of-the-app-leg";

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

test("two copies under other names group by their bytes; one apart past 64 KiB does not @dupe-content", async ({
  window: page
}) => {
  test.setTimeout(120_000);
  const photo = Buffer.from(Array.from({ length: 150_000 }, (_, i) => i % 241));
  const apart = Buffer.from(photo);
  apart[apart.length - 1] ^= 1;
  rmSync(TREE, { recursive: true, force: true });
  mkdirSync(join(TREE, "photos"), { recursive: true });
  mkdirSync(join(TREE, "backup"), { recursive: true });
  writeFileSync(join(TREE, "photos", "twinpic-holiday.jpg"), photo);
  writeFileSync(join(TREE, "backup", "twinpic-IMG_0042 (copy).jpg"), photo);
  writeFileSync(join(TREE, "photos", "twinpic-edited.jpg"), apart);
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

    await search(page, "twinpic dupe:content");
    const results = page.getByTestId("results");
    await expect(results.locator(".group-header")).toHaveCount(1);
    await expect(results.locator(".group-label")).toHaveText(/Same contents · 146(\.\d)? KB/);
    await expect(results.locator(".group-meta")).toContainText("2 copies");
    await expect(results.getByText("twinpic-holiday.jpg")).toBeVisible();
    await expect(results.getByText("twinpic-IMG_0042 (copy).jpg")).toBeVisible();
    await expect(results.getByText("twinpic-edited.jpg")).toHaveCount(0);
    // Every file compared in one pass: nothing left to say.
    await expect(page.getByTestId("comparing")).toHaveCount(0);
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
});
