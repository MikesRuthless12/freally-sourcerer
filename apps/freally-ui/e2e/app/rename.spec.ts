import { existsSync, renameSync } from "node:fs";
import { join } from "node:path";

import type { Locator } from "@playwright/test";

import { expect, FIXTURES, found, pick, search, test } from "./window";

/**
 * Rename and its undo on the real app (SRC-M15; TASK-031C): Edit › Rename…
 * over the selected file, every control of the rule read back from the
 * preview the indexer computes, the file renamed on disk, Edit › Undo putting
 * it back and Edit › Redo renaming it again. The leg's own report file, which
 * no other spec names; put back whatever happens.
 */

const BEFORE = "srcfx-quarterly-report-2026.md";
const AFTER = "srcfx-yearly-report-2026.md";
const at = (name: string) => join(FIXTURES, name);

/** The preview table as the dialog shows it. */
const preview = (dialog: Locator) => dialog.locator("table").innerText();

test("Edit › Rename… previews every rule, renames the file, and Undo and Redo move it @bulk-rename", async ({
  window: page
}) => {
  try {
    await search(page, "srcfx-quarterly");
    await page.getByRole("option", { name: new RegExp(BEFORE.replace(/\./g, "\\.")) }).first().click();
    await pick(page, "Edit", "Rename…");
    // Fluent isolates the count with invisible marks: matched round them.
    const dialog = page.getByRole("dialog", { name: /^Rename\W*1\W*selected$/ });
    await expect(dialog).toBeVisible();
    const find = dialog.getByLabel("Find", { exact: true });
    const replace = dialog.getByLabel("Replace with", { exact: true });

    // Ignore case: off, `QUARTERLY` matches nothing; on, it matches.
    await find.fill("QUARTERLY");
    await replace.fill("yearly");
    await expect.poll(() => preview(dialog)).toContain("Unchanged");
    const ignoreCase = dialog.getByLabel("Ignore case", { exact: true });
    await ignoreCase.check();
    await expect.poll(() => preview(dialog)).toContain(AFTER);
    await ignoreCase.uncheck();
    await expect.poll(() => preview(dialog)).toContain("Unchanged");

    // Regular expression: `quar.erly` is a pattern only when it is on.
    await find.fill("quar.erly");
    await expect.poll(() => preview(dialog)).toContain("Unchanged");
    const regex = dialog.getByLabel("Regular expression", { exact: true });
    await regex.check();
    await expect.poll(() => preview(dialog)).toContain(AFTER);
    await regex.uncheck();
    await find.fill("quarterly");
    await expect.poll(() => preview(dialog)).toContain(AFTER);

    // Case and Apply to: each changes the planned name, and back.
    const plain = await preview(dialog);
    // A select inside its label is named by both: matched by how it starts.
    const caseBox = dialog.getByLabel(/^Case/);
    await caseBox.selectOption("upper");
    await expect.poll(() => preview(dialog)).not.toBe(plain);
    const upperStem = await preview(dialog);
    const part = dialog.getByLabel(/^Apply to/);
    await part.selectOption("full");
    await expect.poll(() => preview(dialog)).not.toBe(upperStem);
    await part.selectOption("stem");
    await caseBox.selectOption("none");
    await expect.poll(() => preview(dialog)).toBe(plain);

    // The counter, from where it is told to start.
    await replace.fill("yearly-{n}");
    await dialog.getByRole("spinbutton").fill("7");
    await expect.poll(() => preview(dialog)).toContain("srcfx-yearly-7-report-2026.md");
    await dialog.getByRole("spinbutton").fill("0");
    await replace.fill("yearly");
    await expect.poll(() => preview(dialog)).toBe(plain);

    // Nothing is renamed until Rename.
    expect(existsSync(at(BEFORE))).toBe(true);
    await dialog.getByRole("button", { name: "Rename", exact: true }).click();
    await expect(dialog).toBeHidden();
    await expect.poll(() => existsSync(at(AFTER))).toBe(true);
    expect(existsSync(at(BEFORE))).toBe(false);
    await expect.poll(() => found(page, "srcfx-yearly")).toEqual([AFTER]);

    await pick(page, "Edit", "Undo");
    await expect.poll(() => existsSync(at(BEFORE))).toBe(true);
    expect(existsSync(at(AFTER))).toBe(false);
    await expect.poll(() => found(page, "srcfx-quarterly")).toEqual([BEFORE]);

    await pick(page, "Edit", "Redo");
    await expect.poll(() => existsSync(at(AFTER))).toBe(true);
    await pick(page, "Edit", "Undo");
    await expect.poll(() => existsSync(at(BEFORE))).toBe(true);
  } finally {
    // As it was, whatever happened above: the file is the leg's, not this test's.
    if (existsSync(at(AFTER)) && !existsSync(at(BEFORE))) renameSync(at(AFTER), at(BEFORE));
  }
});
