import { expect, pick, search, test } from "./window";

/**
 * The similarity lens connected (Build 7, TASK-040) on the real app. A typo the filename lens finds
 * nothing for: the correction is still offered (its strip), and "You might mean" lists the name it
 * is like, with how alike they are. View › Lenses › Similarity hides the section (and the app asks
 * the indexer for nothing); shown again, the search is asked again and the section is back.
 */
test("a typo: the correction, and You might mean with its score; View › Lenses › Similarity hides and shows it @similarity-lens", async ({
  window: page
}) => {
  const section = page.locator('section[data-lens="similarity"]');
  await search(page, "srcfx-notes-alpah");
  await expect(page.locator('section[data-lens="filename"] [role="option"]')).toHaveCount(0);
  await expect(page.locator(".dym")).toContainText("srcfx-notes-alpha");
  await expect(section.getByRole("heading", { name: "You might mean" })).toBeVisible();
  const near = section.getByRole("option").filter({ hasText: "srcfx-notes-alpha.txt" });
  await expect(near).toHaveCount(1);
  await expect(near.getByTestId("similarity-score")).toHaveText(/^similarity \u2068?0\.\d\d\u2069?$/);

  await pick(page, "View", "Lenses", "Similarity");
  await expect(section).toHaveCount(0);
  await pick(page, "View", "Lenses", "Similarity");
  await expect(section.getByRole("option").filter({ hasText: "srcfx-notes-alpha.txt" })).toHaveCount(1);
});
