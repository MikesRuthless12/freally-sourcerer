import type { Page } from "@playwright/test";

import { expect, found, test } from "./window";

/**
 * ⛔ The hover preview (the owner, 2026-11-17): *"when hovering over a file's name for more than 3
 * seconds, can you open a square prevoiewer to the right of the mouse that previews the text,
 * image, video, whatever it is if it is previewable"*. On the release app, with the leg's own
 * files: a text file's words and a picture, each in a square to the right of the pointer, opened
 * at three seconds and not before, and gone once the pointer has left.
 */

const square = (page: Page) => page.getByTestId("hover-peek");

/** The pointer rests on a result's name; the square opens. Answers where the pointer rests, and when it opened. */
async function restOnName(page: Page, file: RegExp): Promise<{ x: number; y: number; afterMs: number }> {
  const name = page.getByRole("option", { name: file }).first().locator(".cell.name");
  const box = (await name.boundingBox())!;
  const at = { x: box.x + Math.min(40, box.width / 2), y: box.y + box.height / 2 };
  await page.mouse.move(at.x, at.y, { steps: 4 });
  const began = Date.now();
  await expect(square(page)).toBeVisible({ timeout: 6_000 });
  return { ...at, afterMs: Date.now() - began };
}

test("a file's name rested on for 3 seconds opens a square preview beside the pointer @hover-preview", async ({ window: page }, info) => {
  test.setTimeout(60_000);

  expect(await found(page, "srcfx-notes")).toEqual(["srcfx-notes-alpha.txt"]);
  const text = await restOnName(page, /srcfx-notes-alpha/);
  expect(text.afterMs, "not before three seconds").toBeGreaterThanOrEqual(2_900);
  await expect(square(page)).toContainText("alpha bravo charlie");
  const box = (await square(page).boundingBox())!;
  expect(Math.abs(box.width - box.height), "square").toBeLessThanOrEqual(1);
  // Twice the first square (the owner, 2026-11-18), as much of it as the window holds.
  const view = await page.evaluate(() => ({ w: innerWidth, h: innerHeight }));
  expect(box.width, "640 px, or the window's most").toBeGreaterThanOrEqual(Math.min(640, view.w - 16, view.h - 16) - 1);
  expect(box.x, "to the right of the pointer").toBeGreaterThan(text.x);
  // Below the title bar the app draws, never under it (found 2026-11-18 in this leg's photograph).
  const bar = (await page.getByTestId("titlebar").boundingBox())!;
  expect(box.y, "below the title bar").toBeGreaterThanOrEqual(bar.y + bar.height);
  await info.attach("hover-preview-text", { body: await page.screenshot(), contentType: "image/png" });

  // The pointer away from the name and the square: gone.
  const search = (await page.getByTestId("search-input").boundingBox())!;
  await page.mouse.move(search.x + 40, search.y + search.height / 2, { steps: 4 });
  await expect(square(page)).toHaveCount(0);

  // A picture, shown as a picture.
  expect(await found(page, "srcfx-wide-photo")).toEqual(["srcfx-wide-photo.png"]);
  await restOnName(page, /srcfx-wide-photo/);
  await expect(square(page).locator("img")).toBeVisible();
  // Drawn, not the browser's broken picture (found by the owner, 2026-11-18).
  expect(
    await square(page)
      .locator("img")
      .evaluate((img: HTMLImageElement) => img.complete && img.naturalWidth > 0),
    "the picture drew"
  ).toBe(true);
  await info.attach("hover-preview-picture", { body: await page.screenshot(), contentType: "image/png" });

  // A key closes it at once.
  await page.keyboard.press("Shift");
  await expect(square(page)).toHaveCount(0);
  await page.mouse.move(search.x + 40, search.y + search.height / 2, { steps: 2 });
});
