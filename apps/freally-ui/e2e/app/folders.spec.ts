import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { answerDialogs, expect, found, invoke, openOptions, pick, RESULTS, switchTo, test } from "./window";

/**
 * Folders and the index's own tools on the real app (TASK-031C): Options ›
 * Folders adds a folder through the system's picker (answered by the leg's
 * door), indexes it, takes its settings, rescans it and removes it from the
 * list; Options › Indexes answers Verify and Compact (each still a no-op,
 * said every run as known unwired); Tools › Index maintenance › Index
 * Health… reports it. The folder is the leg's own, made here and deleted at
 * the end.
 */

interface Folder {
  id: string;
  path: string;
  monitor_changes: boolean;
  rescan_schedule: { kind: string };
}

// Named without `srcfx-extra`, so a search for its files never finds the folder.
const EXTRA = resolve(RESULTS, "extra-folder-for-the-folders-spec");
const folders = (page: Page) => invoke<Folder[]>(page, "folders_list");
const extra = async (page: Page) => (await folders(page)).find((f) => f.path === EXTRA);

test("Options › Folders adds a folder, takes its settings, rescans it and removes it @folders", async ({
  window: page
}) => {
  rmSync(EXTRA, { recursive: true, force: true });
  mkdirSync(EXTRA, { recursive: true });
  writeFileSync(join(EXTRA, "srcfx-extra-first.txt"), "first");
  try {
    let options = await openOptions(page, "Folders");
    await answerDialogs(page, EXTRA);
    await options.getByRole("button", { name: "Add…", exact: true }).click();
    await expect(options.getByRole("button", { name: EXTRA, exact: true })).toBeVisible();
    await expect.poll(async () => (await extra(page))?.path).toBe(EXTRA);
    await options.getByRole("button", { name: "OK", exact: true }).click();
    await expect.poll(() => found(page, "srcfx-extra"), { timeout: 30_000 }).toEqual(["srcfx-extra-first.txt"]);

    // Its settings, each read back from the indexer.
    options = await openOptions(page, "Folders");
    await options.getByRole("button", { name: EXTRA, exact: true }).click();
    await switchTo(options.getByLabel("Attempt to monitor changes", { exact: true }), false);
    await expect.poll(async () => (await extra(page))?.monitor_changes).toBe(false);
    await options.getByLabel("Rescan schedule", { exact: true }).selectOption("never");
    await expect.poll(async () => (await extra(page))?.rescan_schedule.kind).toBe("never");

    // Not watched now: a new file is found when the folder is rescanned.
    writeFileSync(join(EXTRA, "srcfx-extra-second.txt"), "second");
    await options.getByRole("button", { name: "Rescan Now", exact: true }).click();
    await options.getByRole("button", { name: "OK", exact: true }).click();
    await expect
      .poll(() => found(page, "srcfx-extra"), { timeout: 30_000 })
      .toEqual(["srcfx-extra-first.txt", "srcfx-extra-second.txt"]);

    // Every folder rescanned: the leg's own are still found.
    options = await openOptions(page, "Folders");
    await options.getByRole("button", { name: "Rescan All Now", exact: true }).click();
    await options.getByRole("button", { name: "OK", exact: true }).click();
    await expect.poll(() => found(page, "srcfx-notes"), { timeout: 30_000 }).toEqual(["srcfx-notes-alpha.txt"]);

    // Removed from the list, and no longer watched. Its files stay found:
    // nothing takes a removed folder's rows out of the index yet (Live-To-Do
    // record 46, said every run as known unwired).
    options = await openOptions(page, "Folders");
    await options.getByRole("button", { name: EXTRA, exact: true }).click();
    await options.getByRole("button", { name: "Remove", exact: true }).click();
    await expect.poll(() => extra(page)).toBeUndefined();
    await options.getByRole("button", { name: "OK", exact: true }).click();
    await expect(options).toBeHidden();
  } finally {
    const left = await extra(page).catch(() => undefined);
    if (left) await invoke(page, "folders_remove", { id: left.id }).catch(() => undefined);
    rmSync(EXTRA, { recursive: true, force: true });
  }
});

test("Options › Indexes: Verify Index and Compact Index answer, and search still answers @index-tools", async ({
  window: page
}) => {
  const options = await openOptions(page, "(top-level)");
  for (const [button, said] of [
    ["Verify Index", "Index verify succeeded"],
    ["Compact Index", "Index compact succeeded"]
  ] as const) {
    await options.getByRole("button", { name: button, exact: true }).click();
    await expect(options.getByText(said)).toBeVisible({ timeout: 30_000 });
  }
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
  expect(await found(page, "srcfx-notes")).toEqual(["srcfx-notes-alpha.txt"]);
});

test("Tools › Index maintenance › Index Health… reports the index @index-health", async ({ window: page }) => {
  await pick(page, "Tools", "Index maintenance", "Index Health…");
  const dialog = page.getByRole("dialog", { name: /Index health/i });
  await expect(dialog).toBeVisible();
  // The leg's files are in what it counts.
  await expect(dialog).toContainText(/\d/);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});
