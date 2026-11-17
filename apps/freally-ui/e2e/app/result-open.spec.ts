import { join } from "node:path";

import type { Page } from "@playwright/test";

import { expect, FIXTURES, openedSoFar, search, test } from "./window";

/**
 * Opening a result on the real app (TASK-031C): double-click and Enter open
 * it, Ctrl+Enter shows it in its folder, and the result menu's Open, Reveal
 * in file manager and Open with do the same. Nothing leaves the window: the
 * e2e build keeps each in its own ledger (`kept_by_the_leg`), and the leg
 * reads what the app would have opened, by the file's own path.
 */

const NAME = "srcfx-notes-alpha.txt";
const FULL = join(FIXTURES, NAME);
const row = (page: Page) => page.getByRole("option", { name: new RegExp(NAME.replace(/\./g, "\\.")) }).first();
const kept = async (page: Page) =>
  (await openedSoFar(page)).filter((o) => o.cmd === "shell").map((o) => String(o.args.what));

test("a result opens, shows in its folder, and opens with another program, kept by the leg @result-open", async ({
  window: page
}) => {
  await search(page, NAME.replace(".txt", ""));
  const before = (await kept(page)).length;
  const since = async () => (await kept(page)).slice(before);

  await row(page).dblclick();
  await expect.poll(since).toContain(`open ${FULL}`);

  await row(page).click();
  await row(page).press("Enter");
  await row(page).press("Control+Enter");
  await expect.poll(async () => (await since()).filter((w) => w === `open ${FULL}`).length).toBe(2);
  await expect.poll(since).toContain(`reveal ${FULL}`);

  const menu = page.getByRole("menu", { name: "Result actions" });
  for (const item of ["Open", "Reveal in file manager"]) {
    await row(page).click({ button: "right" });
    await menu.getByRole("menuitem", { name: item, exact: true }).click();
    await expect(menu).toBeHidden();
  }
  await expect.poll(async () => (await since()).filter((w) => w === `open ${FULL}`).length).toBe(3);
  await expect.poll(async () => (await since()).filter((w) => w === `reveal ${FULL}`).length).toBe(2);

  // Open with: the programs Windows registers for a .txt, the first of them.
  await row(page).click({ button: "right" });
  const openWith = menu.getByRole("group", { name: "Open with" });
  const first = openWith.getByRole("menuitem").first();
  await expect(first).toBeVisible({ timeout: 15_000 });
  await first.click();
  await expect.poll(async () => (await since()).some((w) => w.startsWith(`open ${FULL} with `))).toBe(true);
});
