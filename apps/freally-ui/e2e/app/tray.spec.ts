import type { Page } from "@playwright/test";

import { expect, invoke, openOptions, switchTo, test } from "./window";

/**
 * Build 11 (TASK-061A): the tray / menu-bar icon, as Options › UI › Tray / Menu Bar sets it. A
 * tray icon is the system's, out of a page's reach: the e2e build reads the icon the app holds
 * (`e2e_tray`: its menu's words while it is shown, none while not) and presses it through the
 * very handlers the system's events reach (`e2e_tray_press`). That it shows in the notification
 * area, and its menu, are a Live-To-Do row by eye.
 */

interface Labels {
  show: string;
  new_window: string;
  options: string;
  exit: string;
}

const tray = (page: Page) => invoke<Labels | null>(page, "e2e_tray");
const press = (page: Page, what: string) => invoke<void>(page, "e2e_tray_press", { what });
const minimized = (page: Page) => invoke<boolean>(page, "plugin:window|is_minimized", { label: "main" });
const minimize = async (page: Page) => {
  await invoke<void>(page, "plugin:window|minimize", { label: "main" });
  await expect.poll(() => minimized(page)).toBe(true);
};
const restore = (page: Page) => invoke<void>(page, "plugin:window|unminimize", { label: "main" });

/** Options › UI's switch `label` turned to `on` and kept with OK. */
async function uiSwitch(page: Page, label: string, on: boolean): Promise<void> {
  const options = await openOptions(page, "UI");
  await switchTo(options.getByRole("switch", { name: label }), on);
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden({ timeout: 30_000 });
}

/** The search window a tray press opens: it loads, then is closed from its own title bar. */
async function newWindowFrom(page: Page, act: () => Promise<void>): Promise<void> {
  const opened = page.context().waitForEvent("page", { timeout: 30_000 });
  await act();
  const second = await opened;
  try {
    await expect(second.getByTestId("search-input")).toBeVisible({ timeout: 30_000 });
  } finally {
    // ⛔ Never closed through the protocol (`@new-window`): its own title bar.
    if (!second.isClosed()) await second.getByTestId("window-close").click({ timeout: 5_000 }).catch(() => undefined);
  }
}

test("the tray icon shows with its menu in the app's language, and goes when switched off @tray-icon", async ({
  window: page
}) => {
  await expect
    .poll(() => tray(page))
    .toEqual({ show: "Show Freally Sourcerer", new_window: "New Search Window", options: "Options…", exit: "Exit" });
  await uiSwitch(page, "Show tray / menu-bar icon", false);
  try {
    await expect.poll(() => tray(page)).toBeNull();
  } finally {
    await uiSwitch(page, "Show tray / menu-bar icon", true);
  }
  await expect.poll(() => tray(page)).not.toBeNull();
});

test("a press on the tray icon brings the window forward, or opens a new one, as Options › UI sets it @tray-press", async ({
  window: page
}) => {
  try {
    // On Windows a double click, by default; a single click does nothing.
    await minimize(page);
    await press(page, "click");
    expect(await minimized(page)).toBe(true);
    await press(page, "double_click");
    await expect.poll(() => minimized(page)).toBe(false);

    // Single click tray / menu bar: one click is enough.
    await uiSwitch(page, "Single click tray / menu bar", true);
    await minimize(page);
    await press(page, "click");
    await expect.poll(() => minimized(page)).toBe(false);
  } finally {
    await restore(page);
    await uiSwitch(page, "Single click tray / menu bar", false);
  }

  // Open new window from tray icon: the press opens a search window.
  await uiSwitch(page, "Open new window from tray icon", true);
  try {
    await newWindowFrom(page, () => press(page, "double_click"));
  } finally {
    await uiSwitch(page, "Open new window from tray icon", false);
  }
});

test("the tray icon's menu: Show, New Search Window and Options… @tray-menu", async ({ window: page }) => {
  const options = page.getByRole("dialog", { name: "Options" });
  await press(page, "tray.options");
  await expect(options).toBeVisible();
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();

  await newWindowFrom(page, () => press(page, "tray.new_window"));

  try {
    await minimize(page);
    await press(page, "tray.show");
    await expect.poll(() => minimized(page)).toBe(false);
  } finally {
    await restore(page);
  }
});

test("Run in background: ticked, closing the window leaves the app in the tray, and the icon brings it back @tray-background", async ({
  window: page
}) => {
  // Record 101 (the owner, 2026-12-05): real, and off by default.
  const visible = () => invoke<boolean>(page, "plugin:window|is_visible", { label: "main" });
  const options = await openOptions(page, "UI");
  await expect(options.getByRole("switch", { name: "Run in background" })).toHaveAttribute("aria-checked", "false");
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
  await uiSwitch(page, "Run in background", true);
  try {
    // ⛔ Closed from its own title bar, as a person closes it.
    await page.getByTestId("window-close").click();
    await expect.poll(visible).toBe(false);
    await press(page, "double_click");
    await expect.poll(visible).toBe(true);
  } finally {
    await uiSwitch(page, "Run in background", false);
  }
});
