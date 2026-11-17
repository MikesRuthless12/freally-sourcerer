import type { Page } from "@playwright/test";

import { expect, found, openOptions, restartApp, test } from "./window";

/**
 * A setting the indexer acts on survives a restart (Build 4, TASK-010; a
 * fixed bug: settings were not told to the indexer again at startup, so a
 * property group switched off came back on after a restart).
 */

/** Options › Properties: the image property group switched to `on`, then OK. */
async function imageGroup(page: Page, on: boolean): Promise<void> {
  const options = await openOptions(page, "Properties");
  // the hardware set's on/off switch since Build 5.9 (TASK-029)
  const image = options.getByRole("switch", { name: /^image \(\d+\)$/ });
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
