import type { Page } from "@playwright/test";

import { expect, found, test } from "./window";

/**
 * ⛔ The hover preview (the owner, 2026-11-17): *"when hovering over a file's name for more than 3
 * seconds, can you open a square prevoiewer to the right of the mouse that previews the text,
 * image, video, whatever it is if it is previewable"*; and 2026-11-18: a second's rest on a file's
 * entry (Options › View: 0.25 to 1.5 s, or no preview), a sound or a video waiting for Play (until 2027-09-29) then playing from the start
 * with its sound, its waveform and the time out of the total, nothing to press. On the release
 * app, with the leg's own files: a text file's words, a picture and a sound, each in a square to
 * the right of the pointer, opened at a second and not before, and gone once the pointer has left.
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

test("a file's entry rested on for a second opens a square preview beside the pointer @hover-preview", async ({ window: page }, info) => {
  test.setTimeout(60_000);

  expect(await found(page, "srcfx-notes")).toEqual(["srcfx-notes-alpha.txt"]);
  const text = await restOnName(page, /srcfx-notes-alpha/);
  expect(text.afterMs, "not before a second").toBeGreaterThanOrEqual(950);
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

  // A picture, drawn still (Apple's US 8,117,548 until 2027-09-29: nothing in the square moves
  // because the pointer rests; the owner's word, 2026-12-05).
  expect(await found(page, "srcfx-wide-photo")).toEqual(["srcfx-wide-photo.png"]);
  await restOnName(page, /srcfx-wide-photo/);
  const still = square(page).getByTestId("peek-still");
  await expect(still).toBeVisible();
  await expect(square(page).locator("img")).toHaveCount(0);
  // Drawn, not the browser's broken picture (found by the owner, 2026-11-18).
  expect(
    await still.evaluate((c: HTMLCanvasElement) => c.width > 1 && c.height > 1),
    "the picture drew"
  ).toBe(true);
  await info.attach("hover-preview-picture", { body: await page.screenshot(), contentType: "image/png" });

  // A key closes it at once.
  await page.keyboard.press("Shift");
  await expect(square(page)).toHaveCount(0);

  // A sound waits for Play while the pointer rests (Apple's US 8,117,548 until 2027-09-29), then
  // plays from the start, with its waveform and the time out of the total, Play the one thing to
  // press (the owner, 2026-11-18 and 2026-12-05). The leg's page is muted (`--mute-audio`), so
  // "with its sound" is the element's own: not muted.
  expect(await found(page, "srcfx-tone-3s")).toEqual(["srcfx-tone-3s.wav"]);
  await restOnName(page, /srcfx-tone-3s/);
  const audio = square(page).locator("audio");
  await expect(audio).toHaveCount(1);
  await page.waitForTimeout(1_000);
  expect(await audio.evaluate((a: HTMLAudioElement) => a.paused && a.currentTime === 0), "still while the pointer rests").toBe(true);
  await expect(square(page).locator("button")).toHaveCount(1);
  await square(page).getByTestId("peek-play").click();
  await expect
    .poll(() => audio.evaluate((a: HTMLAudioElement) => !a.paused && !a.muted && a.currentTime > 0), {
      message: "playing, with its sound, from the start"
    })
    .toBe(true);
  await expect(square(page).locator(".plot-wave-peak").first(), "its waveform").toBeVisible();
  await expect(square(page).getByTestId("peek-time")).toHaveText(/^0:0\d \/ 0:03$/);
  await expect(square(page).locator("button, input, [role=slider], [role=button]")).toHaveCount(0);
  await info.attach("hover-preview-sound", { body: await page.screenshot(), contentType: "image/png" });
  await page.keyboard.press("Shift");
  await expect(square(page)).toHaveCount(0);

  // A sampler's AIFF, which the webview cannot play from its own bytes: handed over as a WAV,
  // it plays the same way (the owner, 2026-11-18: "any sound file").
  expect(await found(page, "srcfx-kick-hit")).toEqual(["srcfx-kick-hit.aiff"]);
  await restOnName(page, /srcfx-kick-hit/);
  const kick = square(page).locator("audio");
  await square(page).getByTestId("peek-play").click();
  await expect
    .poll(() => kick.evaluate((a: HTMLAudioElement) => !a.paused && a.currentTime > 0 && a.error === null), {
      message: "the AIFF playing"
    })
    .toBe(true);
  await expect(square(page).locator(".plot-wave-peak").first(), "its waveform").toBeVisible();
  await expect(square(page).getByTestId("peek-time")).toHaveText(/^0:0\d \/ 0:02$/);
  await page.keyboard.press("Shift");
  await expect(square(page)).toHaveCount(0);
  await page.mouse.move(search.x + 40, search.y + search.height / 2, { steps: 2 });
});
