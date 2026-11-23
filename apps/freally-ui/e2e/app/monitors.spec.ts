import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { expect, found, invoke, pick, RESULTS, search, test } from "./window";

/**
 * Build 9 (TASK-052): a monitor on the release app. A folder of the spec's
 * own, watched live as a person's is; Search › Monitor This Search… watches
 * the search on screen; a file that appears there later is new, its count
 * shown in the dialog and the sidebar as the index state is asked for;
 * Open lists it and marks it seen; Delete takes the monitor away. The folder
 * leaves the index again after, whatever happens.
 */
const TREE = resolve(RESULTS, "monwatch");
const ID = "e2e-monitors";

test("a monitor counts a file that appears later, and Open lists it and marks it seen @monitors", async ({
  window: page
}) => {
  test.setTimeout(120_000);
  rmSync(TREE, { recursive: true, force: true });
  mkdirSync(TREE, { recursive: true });
  writeFileSync(join(TREE, "monwatch-first.txt"), "first");
  try {
    await invoke(page, "folders_add", {
      folder: {
        id: ID,
        path: TREE,
        monitor_changes: true,
        buffer_kb: 0,
        rescan_on_full_buffer: true,
        rescan_schedule: { kind: "never" }
      }
    });
    await expect.poll(() => found(page, "monwatch"), { timeout: 30_000 }).toEqual(["monwatch-first.txt"]);

    await search(page, "monwatch");
    await pick(page, "Search", "Monitor This Search…");
    const dialog = page.getByRole("dialog", { name: "Monitors" });
    await expect(dialog).toBeVisible();
    await dialog.getByTestId("monitor-name").fill("monwatch-new");
    await dialog.getByRole("button", { name: "Monitor", exact: true }).click();
    const row = dialog.getByTestId("monitors-list").locator(".row", { hasText: "monwatch-new" });
    await expect(row).toContainText("New: 0");

    // A file that appears later: counted, as the index state is asked for.
    writeFileSync(join(TREE, "monwatch-second.txt"), "second");
    await expect(row).toContainText("New: 1", { timeout: 30_000 });
    await row.getByRole("button", { name: "Open", exact: true }).click();
    const opened = dialog.getByTestId("monitor-opened");
    await expect(opened).toContainText("monwatch-second.txt");
    await expect(opened).not.toContainText("monwatch-first.txt");
    await expect(row).toContainText("New: 0");

    await row.getByRole("button", { name: "Delete", exact: true }).click();
    await expect(dialog.getByText("No monitors yet.")).toBeVisible();
    await page.keyboard.press("Escape");
  } finally {
    const listed = await invoke<{ id: string }[]>(page, "folders_list").catch(() => []);
    if (listed.some((f) => f.id === ID)) await invoke(page, "folders_remove", { id: ID }).catch(() => undefined);
    rmSync(TREE, { recursive: true, force: true });
  }
});
