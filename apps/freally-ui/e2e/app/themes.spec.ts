import { readFileSync } from "node:fs";
import type { Locator, Page, TestInfo } from "@playwright/test";

import { expect, openOptions, pick, test } from "./window";

/**
 * ⛔ Every screen in the dark theme, the light, and right to left (Build 5.9, TASK-030; the Freally
 * UI kit's two themes, and Arabic's mirror). Photographed on the release app, each picture attached
 * to the run for the owner's before and after (TASK-025), and each theme proven on the page itself.
 * The contrast of every pair is the `ui: contrast AA` gate's; this is what it looks like.
 *
 * ⚠ The theme is the status bar's pip, the person's own way, and is put back as it was. Right to
 * left is Arabic, chosen in Options › Locale and put back to English; in Arabic the menus speak
 * Arabic, so that pass reaches its screens by keyboard and by their ids.
 */

const AR_LOCALE_ROW = /^settings-node-locale = (.+)$/m.exec(readFileSync("../../locales/ar/freally.ftl", "utf8"))![1]!.trim();

const html = (page: Page) => page.locator("html");

/** The status bar's pip pressed until the window shows `want`. */
async function themeTo(page: Page, want: "dark" | "light"): Promise<void> {
  const pip = page.locator(".theme-pip");
  for (let i = 0; i < 3 && (await html(page).getAttribute("data-theme")) !== want; i += 1) await pip.click();
  await expect(html(page)).toHaveAttribute("data-theme", want);
}

async function shot(page: Page, info: TestInfo, name: string): Promise<void> {
  await info.attach(name, { body: await page.screenshot(), contentType: "image/png" });
}

/** Options, opened from the search box by its shortcut, whatever language it speaks. */
async function options(page: Page): Promise<Locator> {
  await page.getByTestId("search-input").focus();
  await page.keyboard.press("Control+Comma");
  const dialog = page.getByRole("dialog").filter({ has: page.locator("div.bar") });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** Options › Locale set to `code`, then OK (the bar's one key, whatever its words). */
async function localeTo(page: Page, code: string, row: string): Promise<void> {
  const dialog = await options(page);
  const picker = dialog.locator("#lc-locale");
  if (!(await picker.isVisible())) await dialog.getByRole("navigation").getByRole("button", { name: row, exact: true }).click();
  await picker.selectOption(code);
  await dialog.locator(".freally-hard-button").click();
  await expect(dialog).toBeHidden();
  await expect(html(page)).toHaveAttribute("dir", code === "ar" ? "rtl" : "ltr");
}

test("every screen in the dark theme, the light, and right to left @themes", async ({ window: page }, info) => {
  const original = (await html(page).getAttribute("data-theme")) as "dark" | "light";
  try {
    for (const theme of ["dark", "light"] as const) {
      await themeTo(page, theme);
      await shot(page, info, `${theme}: the window`);
      const settings = await openOptions(page, "UI");
      await shot(page, info, `${theme}: Options`);
      await page.keyboard.press("Escape");
      await expect(settings).toBeHidden();
      await pick(page, "Help", "About Freally Sourcerer…");
      const about = page.getByRole("dialog", { name: "About Freally Sourcerer…" });
      await expect(about).toBeVisible();
      await shot(page, info, `${theme}: About`);
      await page.keyboard.press("Escape");
      await pick(page, "Tools", "Index maintenance", "Index Health…");
      const health = page.getByRole("dialog", { name: /Index health/i });
      await expect(health).toBeVisible();
      await shot(page, info, `${theme}: Index Health`);
      await page.keyboard.press("Escape");
      await page.getByTestId("regex-builder-open").click();
      await shot(page, info, `${theme}: the regex builder`);
      await page.getByTestId("regex-builder-open").click();
    }

    // Right to left: Arabic, the dark theme.
    await themeTo(page, "dark");
    await localeTo(page, "ar", "Locale");
    await shot(page, info, "rtl: the window");
    const settings = await options(page);
    await shot(page, info, "rtl: Options");
    await page.keyboard.press("Escape");
    await expect(settings).toBeHidden();
    await page.getByTestId("regex-builder-open").click();
    await shot(page, info, "rtl: the regex builder");
    await page.getByTestId("regex-builder-open").click();
  } finally {
    if ((await html(page).getAttribute("dir")) === "rtl") await localeTo(page, "en", AR_LOCALE_ROW);
    await themeTo(page, original === "light" ? "light" : "dark");
  }
});
