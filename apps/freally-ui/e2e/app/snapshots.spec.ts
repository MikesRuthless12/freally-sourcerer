import { expect, found, pick, search, test } from "./window";

/**
 * Build 9 (TASK-051): snapshots on the release app. Search › Snapshots…
 * saves the search on screen under a name, read by the indexer in full;
 * Compare with Now says nothing has changed when nothing has (added, gone
 * and changed are the indexer's own test, `build_09_snapshots.rs`);
 * `snapshot:"name"` finds the files it holds; Delete takes it away, so the
 * specs after this one stand on the same ground.
 */
test("a snapshot of the search on screen, compared with now, searched and deleted @snapshots", async ({
  window: page
}) => {
  await search(page, "srcfx-notes");
  const before = await found(page, "srcfx-notes");
  expect(before.length).toBeGreaterThan(0);

  await pick(page, "Search", "Snapshots…");
  const dialog = page.getByRole("dialog", { name: "Snapshots" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("snapshot-search")).toHaveText("srcfx-notes");
  await dialog.getByTestId("snapshot-name").fill("srcfx-before");
  await dialog.getByRole("button", { name: "Save Snapshot", exact: true }).click();
  const row = dialog.getByTestId("snapshots-list").locator(".row", { hasText: "srcfx-before" });
  await expect(row).toBeVisible();
  // Fluent isolates the count with invisible marks: matched round them.
  await expect(row).toContainText(new RegExp(`Files: ⁨?${before.length}⁩?`));

  await row.getByRole("button", { name: "Compare with Now", exact: true }).click();
  await expect(dialog.getByTestId("snapshot-compared")).toContainText("Nothing has changed since.");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  expect(await found(page, 'snapshot:"srcfx-before"')).toEqual(before);

  await pick(page, "File", "Save Snapshot…");
  await expect(dialog).toBeVisible();
  await row.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(dialog.getByText("No snapshots yet.")).toBeVisible();
  await page.keyboard.press("Escape");
  expect(await found(page, 'snapshot:"srcfx-before"')).toEqual([]);
});
