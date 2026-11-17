import { answerDialogs, expect, found, invoke, openOptions, pick, test } from "./window";

/**
 * What changes everything the other specs stand on, run after all of them
 * (the `last` project, TASK-031C): Options › Backup › Reset all settings to
 * defaults, asked first (declined, nothing changes; accepted, every setting
 * is back to its default), and Options › Indexes › Force Rebuild, after
 * which search still answers.
 */

interface Settings {
  search_opts: { match_case: boolean };
}
const matchCase = async (page: Parameters<typeof invoke>[0]) =>
  (await invoke<Settings>(page, "settings_get")).search_opts.match_case;

test("Reset all settings to defaults asks first, then puts every setting back @settings-reset", async ({
  window: page
}) => {
  await pick(page, "Search", "Match Case");
  await expect.poll(() => matchCase(page)).toBe(true);

  const options = await openOptions(page, "Backup, Export, Reset");
  const reset = options.getByRole("button", { name: "Reset all settings to defaults", exact: true });

  // Declined: nothing changes.
  // `ask()` is a message dialog answered by its button: "Yes" or "No".
  await answerDialogs(page, "No");
  await reset.click();
  await page.waitForTimeout(500);
  expect(await matchCase(page)).toBe(true);

  // Accepted: back to the default.
  await answerDialogs(page, "Yes");
  await reset.click();
  await expect.poll(() => matchCase(page)).toBe(false);
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});

test("Force Rebuild scans the index again, and search still answers @index-rebuild", async ({ window: page }) => {
  const options = await openOptions(page, "(top-level)");
  await options.getByRole("button", { name: "Force Rebuild", exact: true }).click();
  await expect(options.getByText("Index rebuild succeeded")).toBeVisible({ timeout: 60_000 });
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
  await expect.poll(() => found(page, "srcfx-notes"), { timeout: 60_000 }).toEqual(["srcfx-notes-alpha.txt"]);
});
