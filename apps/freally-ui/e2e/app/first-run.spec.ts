import { expect, FIXTURES, invoke, test } from "./window";

/**
 * The first run, answered once, first: the wizard is given the leg's own
 * folder (`scripts/lib/e2e-fixtures.mjs`) to index — the one folder this app
 * ever walks in the leg — then English and the dark theme. When it closes,
 * the folder is indexed and its files are found by name.
 */
test("the first run: the leg's own folder, English, dark; then its files are found @first-run", async ({
  window: page
}) => {
  const wizard = page.getByRole("dialog", { name: "First-run wizard" });
  await expect(wizard).toBeVisible({ timeout: 60_000 });

  // Step 1: the folder to index, typed as a person pastes one.
  await wizard.getByPlaceholder("…or paste a path").fill(FIXTURES);
  await wizard.getByRole("button", { name: "Add", exact: true }).click();
  await expect(wizard.getByText(FIXTURES, { exact: true })).toBeVisible();
  await wizard.getByRole("button", { name: "Next" }).click();

  // Step 2: the language.
  await wizard.getByRole("combobox").selectOption("en");
  await wizard.getByRole("button", { name: "Next" }).click();

  // Step 3: the theme.
  await wizard.getByRole("button", { name: "Dark", exact: true }).click();
  await wizard.getByRole("button", { name: "Finish" }).click();
  await expect(wizard).toBeHidden();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  // ⛔ Kept, not only shown (found 2026-11-17: the wizard's answers, its own
  // "done" among them, lasted until the app closed, so it came back at every
  // start): the app's own settings, read back from the backend.
  await expect
    .poll(async () => {
      const kept = await invoke<Record<string, unknown>>(page, "settings_get");
      return { done: kept.first_run_complete, theme: kept.theme, locale: kept.locale };
    })
    .toEqual({ done: true, theme: "dark", locale: "en" });

  // The folder is indexed: a file two folders down is found by its name. The
  // results are a snapshot of the search as typed, and the scan runs on as the
  // wizard closes: searched again (F5) until it has landed, as a person would.
  const search = page.getByTestId("search-input");
  await search.fill("srcfx-nested-file");
  const nested = page.getByRole("option", { name: /srcfx-nested-file\.txt/ }).first();
  await expect
    .poll(
      async () => {
        if (await nested.isVisible()) return true;
        await search.press("F5");
        return nested.isVisible();
      },
      { timeout: 60_000, intervals: [500] }
    )
    .toBe(true);
});
