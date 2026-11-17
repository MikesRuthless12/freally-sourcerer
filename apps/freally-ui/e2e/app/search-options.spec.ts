import type { Page } from "@playwright/test";

import { expect, pick, search, searched, test } from "./window";

/**
 * The Search menu's match options on the real app (TASK-031C): each one,
 * switched on from the menu, changes what the real query engine finds, and
 * switched off again, changes it back. Every query names `srcfx` so it
 * answers only from the leg's own files.
 */

async function found(page: Page, query: string): Promise<string[]> {
  await search(page, query);
  const rows = page.getByRole("option");
  const names = (await rows.allTextContents()).map((text) => /srcfx-[^\s/\\]+/.exec(text)?.[0] ?? text);
  return [...new Set(names)].sort();
}

/** The option switched from the menu, and the search it starts finished. */
async function flip(page: Page, item: string) {
  await searched(page, () => pick(page, "Search", item));
}

/**
 * An option, off then on then off: `query` finds `off` without it and `on`
 * with it. ⛔ Off again whatever happens: an option left on changes every
 * search after this test (found 2026-11-17: Enable Regex, left on by a
 * failure, emptied the audio lens's test).
 */
async function option(page: Page, item: string, query: string, off: string[], on: string[]) {
  expect(await found(page, query), `${item} off`).toEqual(off);
  await flip(page, item);
  try {
    expect(await found(page, query), `${item} on`).toEqual(on);
  } finally {
    await flip(page, item);
  }
  expect(await found(page, query), `${item} off again`).toEqual(off);
}

const NOTES = ["srcfx-notes-alpha.txt"];

test("Match Case tells capitals apart @search-match-case", async ({ window: page }) => {
  await option(page, "Match Case", "SRCFX-NOTES", NOTES, []);
});

test("Match Whole Word finds only whole words @search-whole-word", async ({ window: page }) => {
  await option(page, "Match Whole Word", "srcfx-not", NOTES, []);
});

test("Match Path searches the folders a file is in too @search-match-path", async ({ window: page }) => {
  // `e2e-app` is in the path of every fixture, and in no name.
  expect(await found(page, "srcfx e2e-app")).toEqual([]);
  await flip(page, "Match Path");
  try {
    expect((await found(page, "srcfx e2e-app")).length).toBeGreaterThan(5);
  } finally {
    await flip(page, "Match Path");
  }
  expect(await found(page, "srcfx e2e-app")).toEqual([]);
});

test("Match Diacritics tells ö from o @search-diacritics", async ({ window: page }) => {
  await option(page, "Match Diacritics", "srcfx-nötes", NOTES, []);
});

test("Match CJK Phonetics finds a Han name by its pinyin @search-phonetic", async ({ window: page }) => {
  await option(page, "Match CJK Phonetics", "srcfx wenjian", [], ["srcfx-文件.txt"]);
});

test("Ignore Punctuation looks past the dashes @search-ignore-punctuation", async ({ window: page }) => {
  await option(page, "Ignore Punctuation", "srcfxnotesalpha", [], NOTES);
});

test("Ignore Whitespace looks past a space inside a phrase @search-ignore-whitespace", async ({
  window: page
}) => {
  await option(page, "Ignore Whitespace", '"srcfx-no tes"', [], NOTES);
});

test("Enable Regex reads the query as a pattern @search-regex", async ({ window: page }) => {
  await option(page, "Enable Regex", "srcfx-no.es-alpha", [], NOTES);
});
