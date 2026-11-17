import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

import type { Page } from "@playwright/test";

import { expect, FIXTURES, pick, search, test } from "./window";

/**
 * Copying, on the real app and the real clipboard (TASK-031C): Edit ›
 * Advanced's copies of the selected result (a fixed bug, found 2026-11-17:
 * Copy Full Name copied the name alone, the same as Copy Filename, and Copy
 * Path copied the full name: Everything's three are the full name, the
 * folder and the name), and the result menu's copies: the contents, the file
 * itself, and the path list in each of its four forms. The text on the
 * clipboard before the test is put back after it.
 */

const NAME = "srcfx-notes-alpha.txt";
const FULL = join(FIXTURES, NAME);

const ps = (command: string, env: Record<string, string> = {}) =>
  execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", command], {
    encoding: "utf8",
    env: { ...process.env, ...env },
    windowsHide: true
  });
/** The clipboard's text, as Windows holds it (line ends made `\n`). */
const clipboard = () => ps("Get-Clipboard -Raw").replace(/\r\n/g, "\n").replace(/\n+$/, "");
/** The files on the clipboard, as Explorer would paste them. */
const clipboardFiles = () =>
  ps("(Get-Clipboard -Format FileDropList) | ForEach-Object { $_.FullName }")
    .split(/\r?\n/)
    .filter(Boolean);

/** Clears the clipboard, so each copy is seen arriving. */
const clear = () => ps("Set-Clipboard -Value $null");

async function selectNotes(page: Page) {
  await search(page, "srcfx-notes");
  await page.getByRole("option", { name: new RegExp(NAME.replace(/\./g, "\\.")) }).first().click();
}

let kept = "";
test.beforeAll(() => {
  kept = clipboard();
});
test.afterAll(() => {
  ps("if ($env:SRC_CLIP) { Set-Clipboard -Value $env:SRC_CLIP } else { Set-Clipboard -Value $null }", {
    SRC_CLIP: kept
  });
});

test("Edit › Advanced copies the full name, the folder, the name, JSON, metadata and a bundle reference @edit-copy", async ({
  window: page
}) => {
  await selectNotes(page);
  for (const [item, expected] of [
    ["Copy Full Name", FULL],
    ["Copy Path", dirname(FULL)],
    ["Copy Filename", NAME]
  ] as const) {
    clear();
    await pick(page, "Edit", "Advanced", item);
    await expect.poll(clipboard, { message: item }).toBe(expected);
  }

  clear();
  await pick(page, "Edit", "Advanced", "Copy as JSON");
  await expect.poll(clipboard).not.toBe("");
  const json = JSON.parse(clipboard()) as { name: string; path: string }[];
  expect(json.map((h) => h.name)).toEqual([NAME]);

  clear();
  await pick(page, "Edit", "Advanced", "Copy with metadata");
  await expect.poll(clipboard).not.toBe("");
  const fields = clipboard().split("\t");
  expect(fields[0]).toBe(FULL);
  expect(fields).toHaveLength(4);
  expect(fields.join(" ")).not.toMatch(/undefined|null|NaN/);

  clear();
  await pick(page, "Edit", "Advanced", "Copy as Freally Bundle reference");
  await expect.poll(clipboard).toMatch(/^freally:\/\/bundle\/\?path=/);
  expect(new URL(clipboard()).searchParams.get("path")).toBe(FULL);
});

test("the result menu copies the contents, the file, and the path list four ways @result-copy", async ({
  window: page
}) => {
  await selectNotes(page);
  const row = page.getByRole("option", { name: new RegExp(NAME.replace(/\./g, "\\.")) }).first();
  const menu = page.getByRole("menu", { name: "Result actions" });
  const choose = async (...labels: string[]) => {
    await row.click({ button: "right" });
    await expect(menu).toBeVisible();
    let scope = menu as ReturnType<Page["locator"]>;
    for (const label of labels.slice(0, -1)) scope = scope.getByRole("group", { name: label });
    await scope.getByRole("menuitem", { name: labels.at(-1)!, exact: true }).click();
    await expect(menu).toBeHidden();
  };

  clear();
  await choose("Copy contents");
  const text = readFileSync(FULL, "utf8").replace(/\r\n/g, "\n").replace(/\n+$/, "");
  await expect.poll(clipboard).toBe(text);

  clear();
  await choose("Copy as file");
  await expect.poll(clipboardFiles).toEqual([FULL]);

  for (const [style, expected] of [
    ["One per line", FULL],
    ["Quoted", `"${FULL}"`],
    ["Space separated", null],
    ["Shell escaped", null]
  ] as const) {
    clear();
    await choose("Copy path list", style);
    if (expected === null) await expect.poll(clipboard, { message: style }).toContain(NAME);
    else await expect.poll(clipboard, { message: style }).toBe(expected);
  }
});
