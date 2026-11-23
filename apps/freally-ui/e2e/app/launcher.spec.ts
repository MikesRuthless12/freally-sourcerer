import { join } from "node:path";

import type { Page } from "@playwright/test";

import { expect, FIXTURES, invoke, menuItem, openOptions, pick, search, switchTo, test } from "./window";

/**
 * Build 11 (TASK-060): the launcher. A result opened from the app is a run (the e2e build keeps
 * the open itself in its ledger, `kept_by_the_leg`, and the run is recorded all the same); View ›
 * Sort by › Run Count and Date Run sort by those runs; nothing is recorded in Privacy Mode; and
 * Options › History › Clear Now forgets every run.
 */

const X64 = "srcfx-x64-tool.exe";
const ARM = "srcfx-arm-tool.exe";
const runs = (page: Page) => invoke<Record<string, { count: number; last_ms: number }>>(page, "run_history_get");
const count = async (page: Page, name: string) => (await runs(page))[join(FIXTURES, name)]?.count ?? 0;
const row = (page: Page, name: string) =>
  page
    .locator('section.lens[data-lens="filename"]')
    .getByRole("option", { name: new RegExp(name.replace(/\./g, "\\.")) })
    .first();
const order = async (page: Page) =>
  (await page.locator('section.lens[data-lens="filename"]').getByRole("option").allTextContents()).map(
    (text) => /srcfx-[^\s/\\]+/.exec(text)?.[0] ?? text
  );

async function privacyMode(page: Page, on: boolean): Promise<void> {
  const options = await openOptions(page, "History");
  await switchTo(options.getByRole("switch", { name: "Privacy mode" }), on);
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden({ timeout: 30_000 });
}

async function ticked(page: Page, item: string): Promise<void> {
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: "View", exact: true }).click();
  await menuItem(page, "Sort by").last().hover();
  await expect(menuItem(page, item).last(), item).toHaveAttribute("aria-checked", "true");
  await page.keyboard.press("Escape");
}

test("a program opened from the results counts its runs, and Sort by › Run Count and Date Run read them @launcher-runs", async ({
  window: page
}) => {
  await search(page, "srcfx- ext:exe");
  const x64 = await count(page, X64);
  const arm = await count(page, ARM);

  // Three runs of one program (a double click, Enter, the result menu's Open), one of the other.
  await row(page, X64).dblclick();
  await expect.poll(() => count(page, X64)).toBe(x64 + 1);
  await row(page, X64).click();
  await row(page, X64).press("Enter");
  await expect.poll(() => count(page, X64)).toBe(x64 + 2);
  await row(page, X64).click({ button: "right" });
  const menu = page.getByRole("menu", { name: "Result actions" });
  await menu.getByRole("menuitem", { name: "Open", exact: true }).click();
  await expect.poll(() => count(page, X64)).toBe(x64 + 3);
  await row(page, ARM).dblclick();
  await expect.poll(() => count(page, ARM)).toBe(arm + 1);

  await pick(page, "View", "Sort by", "Run Count");
  await ticked(page, "Run Count");
  await pick(page, "View", "Sort by", "Descending");
  const most = (x64 + 3 >= arm + 1 ? X64 : ARM);
  await expect.poll(async () => (await order(page))[0]).toBe(most);

  // The program run last comes first by Date Run, newest first.
  await row(page, ARM).dblclick();
  await expect.poll(() => count(page, ARM)).toBe(arm + 2);
  await pick(page, "View", "Sort by", "Date Run");
  await ticked(page, "Date Run");
  await expect.poll(async () => (await order(page))[0]).toBe(ARM);

  await pick(page, "View", "Sort by", "Ascending");
  await pick(page, "View", "Sort by", "Name");
});

test("nothing is recorded in Privacy Mode, and Clear Now forgets every run @launcher-privacy", async ({ window: page }) => {
  await search(page, "srcfx- ext:exe");
  await row(page, X64).dblclick();
  await expect.poll(() => count(page, X64)).toBeGreaterThan(0);
  const before = await count(page, X64);
  const arm = await count(page, ARM);

  await privacyMode(page, true);
  try {
    await row(page, X64).dblclick();
  } finally {
    await privacyMode(page, false);
  }
  // A run once Privacy Mode is off again is recorded; by the time it is, the one in Privacy Mode
  // has long been answered, and was not.
  await row(page, ARM).dblclick();
  await expect.poll(() => count(page, ARM)).toBe(arm + 1);
  expect(await count(page, X64)).toBe(before);

  const options = await openOptions(page, "History");
  await options.getByRole("button", { name: "Clear Now", exact: true }).click();
  await expect.poll(() => runs(page)).toEqual({});
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
