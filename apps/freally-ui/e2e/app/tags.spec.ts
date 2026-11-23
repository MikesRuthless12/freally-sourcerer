import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import {
  answerAppDialogs,
  answerDialogs,
  expect,
  FIXTURES,
  found,
  invoke,
  openOptions,
  pick,
  RESULTS,
  restartApp,
  search,
  test
} from "./window";

/**
 * Build 8 (TASK-044 to TASK-047): tags, notes and collections on the release
 * app, given through the result menu and the sidebar, found again with
 * `tag:`, `note:` and `collection:`, and kept through a settings export and
 * import and a restart. Kept by the indexer beside its index, never in the
 * files: the leg's fixtures are untouched. Each test takes away what it gave,
 * so the specs after it stand on the same ground.
 */

const fixture = (name: string) => join(FIXTURES, name);
const row = (page: Page, name: string) =>
  page.getByTestId("results").getByRole("option").filter({ hasText: name }).first();

/** The result menu opened on `name`'s row, after searching for it. */
async function menuOn(page: Page, name: string) {
  await search(page, name);
  await row(page, name).click({ button: "right" });
  return page.getByRole("menu");
}

async function press(page: Page, name: string, item: string) {
  const menu = await menuOn(page, name);
  await menu.getByRole("menuitem", { name: item, exact: true }).click();
}

test("Tags… gives files tags, tag: finds them, and a tag taken away is gone @tags", async ({ window: page }) => {
  await press(page, "srcfx-notes-alpha", "Tags…");
  const dialog = page.getByTestId("tags-dialog");
  await dialog.getByTestId("tags-input").fill("srcfx-work, srcfx-urgent");
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();
  expect(await found(page, "tag:srcfx-work")).toEqual(["srcfx-notes-alpha.txt"]);
  expect(await found(page, "tag:SRCFX-URGENT ext:txt")).toEqual(["srcfx-notes-alpha.txt"]);

  // Opened again it shows what the file carries; one taken away is gone.
  await press(page, "srcfx-notes-alpha", "Tags…");
  await expect(dialog.getByTestId("tags-carried")).toContainText("srcfx-urgent");
  await dialog.getByRole("button", { name: /^Take ⁨?srcfx-urgent⁩? away$/ }).click();
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();
  expect(await found(page, "tag:srcfx-urgent")).toEqual([]);
  expect(await found(page, "tag:srcfx-work")).toEqual(["srcfx-notes-alpha.txt"]);

  // Read back from the indexer, then taken away for the specs after this one.
  const got = await invoke<{ files: { tags: string[] }[] }>(page, "annotations_get", {
    paths: [fixture("srcfx-notes-alpha.txt")]
  });
  expect(got.files[0].tags).toEqual(["srcfx-work"]);
  await invoke(page, "annotations_tags", { paths: [fixture("srcfx-notes-alpha.txt")], add: [], remove: ["srcfx-work"] });
});

test("Note… keeps a note, note: finds a word in it, an empty one takes it away @notes", async ({ window: page }) => {
  await press(page, "srcfx-wide-photo", "Note…");
  const dialog = page.getByTestId("note-dialog");
  await dialog.getByTestId("note-input").fill("Taken at the srcfx lake in June.");
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();
  expect(await found(page, "note:lake")).toEqual(["srcfx-wide-photo.png"]);

  await press(page, "srcfx-wide-photo", "Note…");
  await expect(dialog.getByTestId("note-input")).toHaveValue("Taken at the srcfx lake in June.");
  await dialog.getByTestId("note-input").fill("");
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();
  expect(await found(page, "note:lake")).toEqual([]);
});

test("a collection: made from the result menu, opened from the sidebar, renamed, a file taken out, deleted @collections", async ({
  window: page
}) => {
  await press(page, "srcfx-tall-photo", "New collection…");
  const dialog = page.getByTestId("collection-dialog");
  await dialog.getByTestId("collection-name").fill("srcfx-holiday");
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();

  // A second file, from the collection's own entry in the menu.
  let menu = await menuOn(page, "srcfx-wide-photo");
  await menu
    .getByRole("group", { name: "Add to collection" })
    .getByRole("menuitem", { name: "srcfx-holiday", exact: true })
    .click();

  // The sidebar opens it by searching for its files. It starts hidden: shown from View › Sidebar,
  // and hidden again at the end, as the specs after this one expect it.
  const hidden = !(await page.getByTestId("sidebar").isVisible());
  if (hidden) await pick(page, "View", "Sidebar");
  const side = page.getByTestId("sidebar-collections");
  await side.locator("button.open", { hasText: "srcfx-holiday" }).click();
  await expect(page.getByTestId("search-input")).toHaveValue('collection:"srcfx-holiday"');
  expect(await found(page, 'collection:"srcfx-holiday"')).toEqual(["srcfx-tall-photo.png", "srcfx-wide-photo.png"]);

  // Renamed from the sidebar.
  await side.getByRole("button", { name: /^Rename ⁨?srcfx-holiday⁩?$/ }).click();
  await dialog.getByTestId("collection-name").fill("srcfx-trip");
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();
  expect(await found(page, "collection:srcfx-trip")).toEqual(["srcfx-tall-photo.png", "srcfx-wide-photo.png"]);

  // One file taken out, from the menu's Remove from collection.
  menu = await menuOn(page, "srcfx-wide-photo");
  await menu
    .getByRole("group", { name: "Remove from collection" })
    .getByRole("menuitem", { name: "srcfx-trip", exact: true })
    .click();
  expect(await found(page, "collection:srcfx-trip")).toEqual(["srcfx-tall-photo.png"]);

  // Deleted, asked first; its files stay where they are.
  await answerDialogs(page, "Yes");
  await side.getByRole("button", { name: /^Delete ⁨?srcfx-trip⁩?$/ }).click();
  await expect(side.locator("button.open", { hasText: "srcfx-trip" })).toHaveCount(0);
  expect(await found(page, "collection:srcfx-trip")).toEqual([]);
  expect(await found(page, "srcfx-tall-photo")).toEqual(["srcfx-tall-photo.png"]);
  if (hidden) await pick(page, "View", "Sidebar");
});

test("tags, notes and collections are kept through a settings export and import, and a restart @annotations-survive", async ({
  window: page
}) => {
  test.setTimeout(180_000);
  const notes = fixture("srcfx-notes-alpha.txt");
  await invoke(page, "annotations_tags", { paths: [notes], add: ["srcfx-kept"], remove: [] });
  await invoke(page, "annotations_note", { path: notes, note: "srcfx kept through everything" });
  await invoke(page, "collections_add", { name: "srcfx-kept-set", paths: [notes] });
  const all = async (p: Page) => [
    await found(p, "tag:srcfx-kept"),
    await found(p, "note:everything"),
    await found(p, "collection:srcfx-kept-set")
  ];
  const kept = [["srcfx-notes-alpha.txt"], ["srcfx-notes-alpha.txt"], ["srcfx-notes-alpha.txt"]];
  expect(await all(page)).toEqual(kept);

  // Settings › Backup: an export and an import of the settings leave them be.
  // Whole: the app resolves a path from its own folder, not the leg's.
  const exported = resolve(RESULTS, "srcfx-settings-backup.json");
  const options = await openOptions(page, "Backup, Export, Reset");
  // The shell opens these file dialogs itself (`text_files.rs`): answered from the app's queue.
  await answerAppDialogs(page, exported);
  await options.getByRole("button", { name: "Export settings", exact: true }).click();
  await expect(options).toContainText("Exported settings");
  const backup = JSON.parse(readFileSync(exported, "utf8")) as { custom_commands?: unknown[] };
  await answerAppDialogs(page, exported);
  // Settings that carry custom commands ask before importing them; nothing is queued otherwise,
  // so no answer is left over for a later test's question.
  if ((backup.custom_commands ?? []).length > 0) await answerDialogs(page, "Yes");
  await options.getByRole("button", { name: "Import settings", exact: true }).click();
  await expect(options).toContainText("Imported settings");
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
  expect(await all(page)).toEqual(kept);

  // A restart of the real app and its indexer.
  const again = await restartApp();
  expect(await all(again)).toEqual(kept);

  await invoke(again, "annotations_tags", { paths: [notes], add: [], remove: ["srcfx-kept"] });
  await invoke(again, "annotations_note", { path: notes, note: "" });
  await invoke(again, "collections_delete", { name: "srcfx-kept-set" });
});
