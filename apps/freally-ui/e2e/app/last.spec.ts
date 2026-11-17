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

interface Volume {
  id: string;
  monitor_changes: boolean;
  load_recent_changes: boolean;
  journal_buffer_kb: number;
}
const volume = async (page: Parameters<typeof invoke>[0], id: string) =>
  (await invoke<Volume[]>(page, "volumes_list")).find((v) => v.id === id)!;

test("Options › Volumes takes a volume's settings, and Remove puts them back @volumes", async ({ window: page }) => {
  const [first] = await invoke<Volume[]>(page, "volumes_list");
  expect(first, "a volume is detected").toBeTruthy();
  const options = await openOptions(page, "Volumes");
  // A detected volume: its button names the label, the file system, the space.
  await options.locator("button:has(.fs)").first().click();

  // Not Include in index: switching a fixed drive on would scan all of it.
  const monitor = options.getByLabel("Monitor changes", { exact: true });
  await (first.monitor_changes ? monitor.uncheck() : monitor.check());
  await expect.poll(async () => (await volume(page, first.id)).monitor_changes).toBe(!first.monitor_changes);
  const recent = options.getByLabel("Load recent changes from journal on startup", { exact: true });
  await (first.load_recent_changes ? recent.uncheck() : recent.check());
  await expect.poll(async () => (await volume(page, first.id)).load_recent_changes).toBe(!first.load_recent_changes);
  const buffer = options.getByLabel("Journal buffer size (KB)", { exact: true });
  await buffer.fill(String(first.journal_buffer_kb + 64));
  await buffer.press("Tab");
  await expect.poll(async () => (await volume(page, first.id)).journal_buffer_kb).toBe(first.journal_buffer_kb + 64);

  // Remove: the volume's own settings go, and its defaults are back.
  await options.getByRole("button", { name: "Remove", exact: true }).click();
  await expect.poll(async () => (await volume(page, first.id)).monitor_changes).toBe(first.monitor_changes);
  expect((await volume(page, first.id)).journal_buffer_kb).toBe(first.journal_buffer_kb);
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
