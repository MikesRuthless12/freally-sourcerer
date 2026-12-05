import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { APP_DATA, expect, invoke, openOptions, restartApp, test } from "./window";

/**
 * Options › Keyboard › Global Hotkey on the real app (TASK-031C; a fixed bug,
 * Live-To-Do record 16): the chord the setting names is the one registered,
 * a chord that cannot be had is said so in the panel, and the chord, pressed
 * on the real keyboard, brings the search box forward.
 */

interface HotkeyStatus {
  chord: string;
  error: string | null;
}

const keyboardPanel = (page: Page) => openOptions(page, "Keyboard");

async function setChord(page: Page, chord: string) {
  const options = await keyboardPanel(page);
  await options.getByLabel("Global Hotkey", { exact: true }).fill(chord);
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden();
  await expect.poll(async () => (await invoke<HotkeyStatus>(page, "hotkey_status")).chord).toBe(chord);
}

test("a hotkey Windows keeps for itself is said so in the panel @hotkey-taken", async ({ window: page }) => {
  // Win+Space is Windows' own keyboard-layout switch: it can never be had.
  await setChord(page, "Super+Space");
  expect((await invoke<HotkeyStatus>(page, "hotkey_status")).error).toBeTruthy();
  const options = await keyboardPanel(page);
  await expect(options.getByTestId("hotkey-unavailable")).toContainText("Super+Space");
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
});

test("the chord the setting names is the one the keyboard fires @hotkey-chord", async ({ window: page }) => {
  await setChord(page, "Ctrl+Alt+Shift+F12");
  expect(await invoke<HotkeyStatus>(page, "hotkey_status")).toEqual({
    chord: "Ctrl+Alt+Shift+F12",
    error: null
  });
  const options = await keyboardPanel(page);
  await expect(options.getByTestId("hotkey-unavailable")).toHaveCount(0);
  await options.getByRole("button", { name: "Cancel", exact: true }).click();

  // Pressed on the real keyboard, through Windows, never through the page.
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await expect(page.getByTestId("search-input")).not.toBeFocused();
  execFileSync("powershell", [
    "-NoProfile",
    "-Command",
    "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^%+{F12}')"
  ]);
  await expect(page.getByTestId("search-input")).toBeFocused();

  // As it was.
  await setChord(page, "Super+Space");
});

/**
 * The intro first, then the app (the owner, 2026-11-18: "it should be the intro, then the app
 * opens, not open the app and the intro at the same time"; TASK-037A): the hotkey pressed while
 * the intro plays ends the intro, then shows the app, never the app behind it. The intro plays on
 * the first run only (the owner, 2026-12-04), so the leg's profile is told it has not been seen
 * before the start again (found 2026-12-05: the restart opened straight onto the app, as it should).
 */
test("pressed during the intro, the hotkey ends it and then shows the app @intro-hotkey", async ({
  window: page
}) => {
  test.setTimeout(180_000);
  await setChord(page, "Ctrl+Alt+Shift+F12");
  writeFileSync(join(APP_DATA, "splash.json"), JSON.stringify({ seen: false }));
  const again = await restartApp();
  const intro = () =>
    again
      .context()
      .browser()
      ?.contexts()
      .flatMap((context) => context.pages())
      .find((p) => /splash\.html/.test(p.url()) && !p.isClosed());
  await expect.poll(() => !!intro(), { timeout: 10_000 }).toBe(true);
  expect(await invoke<boolean>(again, "e2e_main_shown"), "the app's window waits for the intro").toBe(false);

  execFileSync("powershell", [
    "-NoProfile",
    "-Command",
    "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^%+{F12}')"
  ]);
  await expect.poll(() => invoke<boolean>(again, "e2e_main_shown"), { timeout: 5_000 }).toBe(true);
  expect(intro(), "the intro ended before the app was shown").toBeUndefined();

  await setChord(again, "Super+Space");
});
