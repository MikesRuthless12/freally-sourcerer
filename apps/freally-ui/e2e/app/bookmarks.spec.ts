import type { Page } from "@playwright/test";

import { expect, invoke, openOptions, pick, search, test } from "./window";

/**
 * Bookmarks, filters and history on the real app (TASK-031C): a bookmark
 * keeps the search, Organize renames and deletes it, Add to Filters… saves
 * one, and Options › History › Clear Now forgets what was searched (a fixed
 * bug, found 2026-11-17: Clear Now asked the indexer to clear a history it
 * never kept, and the one the app keeps, Recent searches, stayed).
 */

interface Bookmark {
  id: string;
  name: string;
  query: string;
}

const bookmarks = (page: Page) => invoke<Bookmark[]>(page, "bookmarks_list");
const named = async (page: Page, query: string) => (await bookmarks(page)).find((b) => b.query === query)?.name;
const recent = async (page: Page) =>
  (await invoke<{ recent_searches: string[] }>(page, "settings_get")).recent_searches;

test("Add to Bookmarks keeps the search; Organize renames it and deletes it @bookmarks", async ({ window: page }) => {
  await search(page, "srcfx-notes");
  await pick(page, "Bookmarks", "Add to Bookmarks");
  await expect.poll(() => named(page, "srcfx-notes")).toBe("srcfx-notes");

  await pick(page, "Bookmarks", "Organize Bookmarks…");
  const dialog = page.getByRole("dialog", { name: "Organize Bookmarks" });
  const row = dialog.locator(".row", { hasText: "srcfx-notes" });
  await row.getByRole("button", { name: "Rename", exact: true }).click();
  const input = row.getByRole("textbox");
  await input.fill("srcfx notes, kept");
  await input.press("Enter");
  await expect.poll(() => named(page, "srcfx-notes")).toBe("srcfx notes, kept");
  await expect(row).toContainText("srcfx notes, kept");

  await row.getByRole("button", { name: "Delete", exact: true }).click();
  await expect.poll(() => named(page, "srcfx-notes")).toBeUndefined();
  await expect(row).toHaveCount(0);
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  await expect(dialog).toBeHidden();
});

test("Search › Add to Filters… saves the search, and Organize Filters… holds it @search-add-to-filters", async ({
  window: page
}) => {
  await search(page, "srcfx-alpha");
  await pick(page, "Search", "Add to Filters…");
  await expect.poll(() => named(page, "srcfx-alpha")).toBe("Filter: srcfx-alpha");

  await pick(page, "Search", "Organize Filters…");
  const dialog = page.getByRole("dialog", { name: "Organize Bookmarks" });
  const row = dialog.locator(".row", { hasText: "Filter: srcfx-alpha" });
  await row.getByRole("button", { name: "Delete", exact: true }).click();
  await expect.poll(() => named(page, "srcfx-alpha")).toBeUndefined();
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  await expect(dialog).toBeHidden();
});

test("Options › History › Clear Now forgets the recent searches @history-clear", async ({ window: page }) => {
  await search(page, "srcfx-nested");
  await expect.poll(() => recent(page), { timeout: 10_000 }).toContain("srcfx-nested");

  const options = await openOptions(page, "History");
  await options.getByRole("button", { name: "Clear Now", exact: true }).click();
  await expect.poll(() => recent(page)).toEqual([]);
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
