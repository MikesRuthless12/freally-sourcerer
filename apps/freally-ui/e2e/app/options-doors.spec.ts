import type { Page } from "@playwright/test";

import { expect, pick, test } from "./window";

/**
 * The menu items that open Options land on their own panel (TASK-031C; a
 * fixed bug, found 2026-11-16: File List Editor… and Advanced Search… opened
 * Options at whatever panel was shown last). Each is opened from a different
 * panel than its own, so landing there is the item's doing.
 */

async function landsOn(page: Page, panel: string, ...path: string[]) {
  // Start somewhere else: Options › History, then Cancel.
  await page.getByTestId("search-input").focus();
  await page.keyboard.press("Control+Comma");
  const options = page.getByRole("dialog", { name: "Options" });
  await expect(options).toBeVisible();
  await options.getByRole("navigation").getByRole("button", { name: "History", exact: true }).click();
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();

  await pick(page, path[0]!, ...path.slice(1));
  await expect(options).toBeVisible();
  await expect(
    options.getByRole("navigation").getByRole("button", { name: panel, exact: true })
  ).toHaveAttribute("aria-current", "page");
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
}

test("Tools › File List Editor… opens Options at File Lists @tools-file-list-editor", async ({
  window: page
}) => {
  await landsOn(page, "File Lists", "Tools", "File List Editor…");
});

test("Search › Advanced Search… opens Options at Search @search-advanced", async ({ window: page }) => {
  await landsOn(page, "Search", "Search", "Advanced Search…");
});

test("View › Filters opens Options at Exclude @view-filters", async ({ window: page }) => {
  await landsOn(page, "Exclude", "View", "Filters");
});
