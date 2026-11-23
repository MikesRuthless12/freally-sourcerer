import { allowErrors, expect, found, pick, test } from "./window";

/**
 * Build 9 (TASK-050): macros on the release app. Search › Organize Macros
 * names one; `name:` in a search stands for its query, read by the indexer;
 * `$1$` takes a value; a name the syntax already has is refused with the
 * reason, and nothing is kept. Each macro is deleted again from the dialog,
 * so the specs after this one stand on the same ground.
 */
test("a macro from Search › Organize Macros stands for its search, and takes a value @macros", async ({
  window: page
}, info) => {
  // The name the syntax already has is refused in the dialog, as an alert: meant here.
  allowErrors(info, /is already part of the search syntax/);
  await pick(page, "Search", "Organize Macros…");
  const dialog = page.getByRole("dialog", { name: "Macros" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByText("No macros yet.")).toBeVisible();
  const add = async (name: string, query: string) => {
    await dialog.getByTestId("macro-name").fill(name);
    await dialog.getByTestId("macro-query").fill(query);
    await dialog.getByRole("button", { name: "Add", exact: true }).click();
  };

  await add("srcfxnotes", "srcfx-notes-alpha");
  await expect(dialog.getByText("srcfxnotes:", { exact: true })).toBeVisible();
  await add("srcfxkind", "srcfx ext:$1$");
  await expect(dialog.getByText("srcfxkind:", { exact: true })).toBeVisible();

  // A name the syntax already has: refused, with the reason, and not kept.
  await add("ext", "srcfx");
  await expect(dialog.getByRole("alert")).toContainText("already part of the search syntax");
  await expect(dialog.getByText("ext:", { exact: true })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  expect(await found(page, "srcfxnotes:")).toEqual(["srcfx-notes-alpha.txt"]);
  const pictures = await found(page, "srcfxkind:png");
  expect(pictures).toContain("srcfx-wide-photo.png");
  expect(pictures.every((name) => name.endsWith(".png")), pictures.join(", ")).toBe(true);

  // Deleted from the dialog: `srcfxnotes:` is a word again, and finds nothing.
  await pick(page, "Search", "Organize Macros…");
  for (let left = 2; left > 0; left--) {
    await dialog.getByRole("button", { name: "Delete", exact: true }).first().click();
    await expect(dialog.getByRole("button", { name: "Delete", exact: true })).toHaveCount(left - 1);
  }
  await expect(dialog.getByText("No macros yet.")).toBeVisible();
  await page.keyboard.press("Escape");
  expect(await found(page, "srcfxnotes:")).toEqual([]);
});
