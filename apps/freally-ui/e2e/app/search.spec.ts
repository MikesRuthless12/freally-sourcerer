import type { Page } from "@playwright/test";

import { expect, search, test } from "./window";

/**
 * The search bar over the leg's own folder: what a query finds, by name, by
 * modifier, and through each lens — on the real indexer, the real query
 * engine, the real extractors. Every query here names `srcfx-` so it answers
 * only from the leg's files.
 */

/** The names a query shows, once the results settle. */
async function found(page: Page, query: string): Promise<string[]> {
  await search(page, query);
  const rows = page.getByRole("option");
  // Each lens has its own list, and a file can be in more than one: each name once.
  const names = (await rows.allTextContents()).map((text) => /srcfx-[\w.-]+/.exec(text)?.[0] ?? text);
  return [...new Set(names)].sort();
}

test("a file is found by part of its name @search-name", async ({ window: page }) => {
  expect(await found(page, "srcfx-notes")).toEqual(["srcfx-notes-alpha.txt"]);
  // and the count in the status bar says so
  await expect(page.getByTestId("result-count")).toContainText("1");
});

test("a modifier narrows by extension @search-modifier", async ({ window: page }) => {
  expect(await found(page, "srcfx ext:png")).toEqual(["srcfx-tall-photo.png", "srcfx-wide-photo.png"]);
});

test("the audio lens answers length: from the sound itself @audio-lens", async ({ window: page }) => {
  expect(await found(page, "srcfx length:>3:00")).toEqual(["srcfx-tone-long.wav"]);
  expect(await found(page, "srcfx length:<0:10")).toEqual(["srcfx-tone-3s.wav"]);
});

test("the property lens answers width: and orientation: from the picture's header @property-lens", async ({
  window: page
}) => {
  expect(await found(page, "srcfx width:>1500")).toEqual(["srcfx-wide-photo.png"]);
  expect(await found(page, "srcfx orientation:portrait")).toEqual(["srcfx-tall-photo.png"]);
});

test("a video's duration answers property:duration @video-duration", async ({ window: page }) => {
  // twelve seconds: under a minute, and not over one
  expect(await found(page, "srcfx ext:mp4 property:duration<60")).toEqual(["srcfx-clip.mp4"]);
  expect(await found(page, "srcfx ext:mp4 property:duration>60")).toEqual([]);
});
