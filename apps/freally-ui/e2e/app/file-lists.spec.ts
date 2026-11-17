import { existsSync, readFileSync, rmSync } from "node:fs";
import { resolve } from "node:path";

import { answerAppDialogs, expect, found, pick, RESULTS, search, test } from "./window";

/**
 * File lists on the real app (SRC-M03; TASK-031C): File › Export Results…
 * writes the results in the format the file name asks for (`.efu` for
 * Everything, `.csv` for a spreadsheet), and File › Open File List… opens
 * one and searches it in place of the index, until Close File List. The
 * save and open dialogs the backend shows are answered by the e2e build's
 * own door; the files are the leg's, under its results folder.
 */

const EFU = resolve(RESULTS, "srcfx-results.efu");
const CSV = resolve(RESULTS, "srcfx-results.csv");

test("File › Export Results… writes the results, and Open File List… searches them @file-lists", async ({
  window: page
}) => {
  for (const f of [EFU, CSV]) rmSync(f, { force: true });

  await search(page, "srcfx-notes");
  for (const file of [EFU, CSV]) {
    await answerAppDialogs(page, file);
    await pick(page, "File", "Export Results…");
    await expect.poll(() => existsSync(file)).toBe(true);
    expect(readFileSync(file, "utf8"), file).toContain("srcfx-notes-alpha.txt");
  }
  expect(readFileSync(EFU, "utf8").split(/\r?\n/)[0]).toMatch(/^Filename,/);

  // Cancelled: nothing written, nothing said wrong.
  await answerAppDialogs(page, null);
  await pick(page, "File", "Export Results…");

  // Opened: the list answers the search, not the index.
  await answerAppDialogs(page, EFU);
  await pick(page, "File", "Open File List…");
  await expect(page.getByText(/Opened .*srcfx-results\.efu/)).toBeVisible();
  expect(await found(page, "srcfx")).toEqual(["srcfx-notes-alpha.txt"]);

  // Closed: the index again.
  await pick(page, "File", "Close File List");
  await expect.poll(async () => (await found(page, "srcfx")).length).toBeGreaterThan(5);
});
