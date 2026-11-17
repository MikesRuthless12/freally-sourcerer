import { execFileSync } from "node:child_process";

import type { Page } from "@playwright/test";

import { expect, invoke, test } from "./window";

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

async function keyboardPanel(page: Page) {
  await page.getByTestId("search-input").focus();
  await page.keyboard.press("Control+Comma");
  const options = page.getByRole("dialog", { name: "Options" });
  await expect(options).toBeVisible();
  await options.getByRole("navigation").getByRole("button", { name: "Keyboard", exact: true }).click();
  return options;
}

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
