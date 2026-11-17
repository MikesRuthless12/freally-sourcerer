import { expect, found, pick, search, searched, test } from "./window";

/**
 * The regular expression builder on the real app (SRC-M20; TASK-031C): a
 * pattern tried against the names on screen by the search engine itself (the
 * count, the matched runs, the engine's own error for a broken one, the cheat
 * sheet), then used: the search becomes that pattern, Enable Regex comes on,
 * and the results are what it finds.
 */

test("the regex builder tries a pattern on the names shown, says why a broken one fails, and uses it @regex-builder", async ({
  window: page
}) => {
  await search(page, "srcfx");
  await page.getByTestId("regex-builder-open").click();
  const builder = page.getByRole("dialog", { name: "Regular expression builder" });
  await expect(builder).toBeVisible();
  const pattern = builder.getByTestId("regex-pattern");

  // Two of the names shown are the tones; each match is drawn as a run.
  await pattern.fill("srcfx-tone-\\w+");
  await expect(builder.getByRole("status")).toHaveText(/^\W*2\W*of\W*\d+\W*shown names match$/);
  await expect(builder.locator(".hit")).toHaveCount(2);

  // A broken pattern: the engine's own words, and nothing to use.
  await pattern.fill("srcfx-(tone");
  await expect(builder.getByRole("status")).toContainText(/unclosed|group/i);
  await expect(builder.getByTestId("regex-use")).toBeDisabled();

  // The cheat sheet opens and closes.
  const cheat = builder.locator("details.cheat");
  await cheat.locator("summary").click();
  await expect(cheat).toHaveAttribute("open", "");
  await cheat.locator("summary").click();
  await expect(cheat).not.toHaveAttribute("open", "");

  // Used: the search is the pattern, and Enable Regex is on.
  await pattern.fill("srcfx-tone-\\d+s");
  await expect(builder.getByRole("status")).toHaveText(/^\W*1\W*of/);
  await searched(page, () => builder.getByTestId("regex-use").click());
  await expect(builder).toBeHidden();
  await expect(page.getByTestId("search-input")).toHaveValue("regex:srcfx-tone-\\d+s");
  expect(await found(page, "regex:srcfx-tone-\\d+s")).toEqual(["srcfx-tone-3s.wav"]);

  // As it was: Enable Regex off.
  await searched(page, () => pick(page, "Search", "Enable Regex"));
});
