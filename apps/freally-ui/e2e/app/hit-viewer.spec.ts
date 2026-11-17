import { expect, search, test } from "./window";

/**
 * View hits in context on the real app (SRC-M01; TASK-031C): the result
 * menu's viewer reads the file through its extractor and shows its own lines,
 * the search's words marked, with Next, Previous, F3 and Esc.
 */

test("View hits in context shows the file's lines with the search's words marked @view-hits", async ({
  window: page
}) => {
  await search(page, "srcfx-quarterly report");
  const row = page.getByRole("option", { name: /srcfx-quarterly-report-2026\.md/ }).first();
  await row.click({ button: "right" });
  await page
    .getByRole("menu", { name: "Result actions" })
    .getByRole("menuitem", { name: "View hits in context", exact: true })
    .click();

  const viewer = page.getByRole("dialog", { name: /srcfx-quarterly-report-2026\.md/ });
  await expect(viewer).toBeVisible();
  await expect(viewer.locator("ol.lines")).toContainText("Written by the app leg.");
  await expect(viewer.locator("mark").first()).toHaveText(/^report$/i);
  await expect(viewer).toContainText(/Match\W*1\W*of\W*1/);
  await expect(viewer).toContainText(/Extracted by/);

  // Next and Previous, and their keys, stay on the one match there is.
  await viewer.getByRole("button", { name: "Next", exact: true }).click();
  await viewer.getByRole("button", { name: "Previous", exact: true }).click();
  await page.keyboard.press("F3");
  await page.keyboard.press("Shift+F3");
  await expect(viewer).toContainText(/Match\W*1\W*of\W*1/);

  await viewer.getByRole("button", { name: "Close", exact: true }).click();
  await expect(viewer).toBeHidden();

  // Esc closes it too.
  await row.click({ button: "right" });
  await page
    .getByRole("menu", { name: "Result actions" })
    .getByRole("menuitem", { name: "View hits in context", exact: true })
    .click();
  await expect(viewer).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(viewer).toBeHidden();
});
