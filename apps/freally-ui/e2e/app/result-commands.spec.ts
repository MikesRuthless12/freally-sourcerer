import { join } from "node:path";

import type { Page } from "@playwright/test";

import { answerAppDialogs, expect, FIXTURES, openedSoFar, openOptions, search, test } from "./window";

/**
 * Programs a result can be handed to, on the real app (SRC-M06; TASK-031C):
 * Open terminal here, and a custom command made in Options › Custom
 * Commands, which asks once before it ever runs a program: declined, nothing
 * runs; approved, it runs, and is not asked again. Nothing leaves the
 * window: the e2e build answers the question from the leg's queue and keeps
 * the launch in its ledger.
 */

const NAME = "srcfx-notes-alpha.txt";
const FULL = join(FIXTURES, NAME);
const COMMAND = "srcfx open in Notepad";
const row = (page: Page) => page.getByRole("option", { name: new RegExp(NAME.replace(/\./g, "\\.")) }).first();
const kept = async (page: Page) =>
  (await openedSoFar(page)).filter((o) => o.cmd === "shell").map((o) => String(o.args.what));

async function choose(page: Page, item: string) {
  const menu = page.getByRole("menu", { name: "Result actions" });
  await row(page).click({ button: "right" });
  await menu.getByRole("menuitem", { name: item, exact: true }).click();
  await expect(menu).toBeHidden();
}

test("Open terminal here, and a custom command asked once before it runs, kept by the leg @result-commands", async ({
  window: page
}) => {
  let options = await openOptions(page, "Custom Commands");
  await options.getByRole("button", { name: "Add command", exact: true }).click();
  const made = options.locator("fieldset").last();
  await made.getByRole("textbox", { name: "Name" }).fill(COMMAND);
  await made.getByRole("textbox", { name: "Program" }).fill("notepad.exe");
  await made.getByRole("textbox", { name: "Arguments" }).fill("{path}");
  await made.getByRole("textbox", { name: "Only for extensions" }).fill("txt");
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden();

  try {
    await search(page, NAME.replace(".txt", ""));
    const before = (await kept(page)).length;
    const since = async () => (await kept(page)).slice(before);
    const ran = `run notepad.exe for ${FULL}`;

    await choose(page, "Open terminal here");
    await expect.poll(since).toContain(`terminal at ${FULL}`);

    // Asked, and declined: nothing runs.
    await answerAppDialogs(page, false);
    await choose(page, COMMAND);
    await page.waitForTimeout(500);
    expect(await since()).not.toContain(ran);

    // Asked, and approved: it runs.
    await answerAppDialogs(page, true);
    await choose(page, COMMAND);
    await expect.poll(since).toContain(ran);

    // Approved once: it runs again without asking (nothing is queued).
    await choose(page, COMMAND);
    await expect.poll(async () => (await since()).filter((w) => w === ran).length).toBe(2);
  } finally {
    options = await openOptions(page, "Custom Commands");
    await options.locator("fieldset", { hasText: COMMAND }).getByRole("button", { name: "Remove", exact: true }).click();
    await options.getByRole("button", { name: "OK", exact: true }).click();
    await expect(options).toBeHidden();
  }
});
