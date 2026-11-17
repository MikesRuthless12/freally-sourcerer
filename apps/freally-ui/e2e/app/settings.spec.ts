import type { Page } from "@playwright/test";

import { expect, restartApp, search, test } from "./window";

/**
 * A setting the indexer acts on survives a restart (Build 4, TASK-010; a
 * fixed bug: settings were not told to the indexer again at startup, so a
 * property group switched off came back on after a restart).
 */

/** The fixture names a query shows, once the results settle. */
async function found(page: Page, query: string): Promise<string[]> {
  await search(page, query);
  const rows = page.getByRole("option");
  // Each lens has its own list, and a file can be in more than one: each name once.
  const names = (await rows.allTextContents()).map((text) => /srcfx-[\w.-]+/.exec(text)?.[0] ?? text);
  return [...new Set(names)].sort();
}

/** Options › Properties: the image property group switched to `on`, then OK. */
async function imageGroup(page: Page, on: boolean): Promise<void> {
  await page.getByTestId("search-input").focus();
  await page.keyboard.press("Control+Comma");
  const options = page.getByRole("dialog", { name: "Options" });
  await expect(options).toBeVisible();
  await options.getByRole("navigation").getByRole("button", { name: "Properties", exact: true }).click();
  const image = options.getByRole("checkbox", { name: /^image \(\d+\)$/ });
  await image.setChecked(on);
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden();
}

test("a property group switched off stays off after a restart @settings-survive-restart", async ({
  window: page
}) => {
  test.setTimeout(240_000);
  expect(await found(page, "srcfx width:>1500")).toEqual(["srcfx-wide-photo.png"]);
  await imageGroup(page, false);
  // The image group stops answering.
  expect(await found(page, "srcfx width:>1500")).toEqual([]);

  const again = await restartApp();
  // ⛔ Told to the indexer again at startup: still off.
  expect(await found(again, "srcfx width:>1500")).toEqual([]);

  await imageGroup(again, true);
  expect(await found(again, "srcfx width:>1500")).toEqual(["srcfx-wide-photo.png"]);
});
