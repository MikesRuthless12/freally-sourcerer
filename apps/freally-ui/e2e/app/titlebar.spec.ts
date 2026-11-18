import type { Page } from "@playwright/test";

import { expect, invoke, test, themeTo } from "./window";

/**
 * ⛔ The title bar Sourcerer draws for itself (the owner, 2026-11-17): the fleet ring on it and
 * *"right below the title bar"*, the I-beam over the search box only and the ring again *"only
 * when it leaves that area"*, and its colour *"with the light and dark … like my other apps do"*.
 * On the release app: the bar in both themes (photographed), the pointer's path down the window,
 * and − □ ✕ each doing what it says (✕ is the exit gate's: the leg closes the app as a person does).
 *
 * ⚠ What CDP can prove is the page's half: the cursor each place asks for and where the ring is
 * shown. Whether Windows' own arrow lingers a moment where the system's bar used to end is seen
 * only by eye: a Live-To-Do row.
 */

const bar = (page: Page) => page.getByTestId("titlebar");

/** Whether the ring is drawn now (shown, and not standing aside for a cursor that means something). */
const ringShown = (page: Page) =>
  page.evaluate(() => document.querySelector(".freally-cursor")?.matches("[data-shown]:not([data-native])") ?? false);

/** The cursor the page asks for at a point. */
const cursorAt = (page: Page, x: number, y: number) =>
  page.evaluate(([x, y]) => {
    const el = document.elementFromPoint(x, y);
    return el ? getComputedStyle(el).cursor : "";
  }, [x, y] as const);

/** A colour token of the theme on show, as the page computes a background from it. */
const tokenColour = (page: Page, token: string) =>
  page.evaluate((token) => {
    const probe = document.createElement("div");
    probe.style.background = `var(${token})`;
    document.body.append(probe);
    const colour = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return colour;
  }, token);

test("the title bar the app draws follows light and dark, and the ring shows on it @titlebar", async ({ window: page }, info) => {
  await expect(bar(page)).toBeVisible();
  await expect(bar(page)).toContainText("Freally Sourcerer");

  // Its colour is the theme's ground, in both themes, and the two differ.
  const original = (await page.locator("html").getAttribute("data-theme")) as "dark" | "light";
  const seen: Record<string, string> = {};
  for (const want of ["dark", "light"] as const) {
    await themeTo(page, want);
    const colour = await bar(page).evaluate((el) => getComputedStyle(el).backgroundColor);
    expect(colour, want).toBe(await tokenColour(page, "--bg-canvas"));
    seen[want] = colour;
    const box = (await bar(page).boundingBox())!;
    await info.attach(`titlebar-${want}`, {
      body: await page.screenshot({ clip: { x: 0, y: 0, width: box.width, height: box.height + 120 } }),
      contentType: "image/png"
    });
  }
  expect(seen.dark).not.toBe(seen.light);
  await themeTo(page, original);

  // The pointer's path: the bar, the menus right below it, the search box, just under it.
  const titleBox = (await bar(page).getByText("Freally Sourcerer").boundingBox())!;
  const menuBox = (await page.getByRole("navigation", { name: "Main menu" }).boundingBox())!;
  const inputBox = (await page.getByTestId("search-input").boundingBox())!;
  const stops = [
    { where: "the title bar", x: titleBox.x + titleBox.width + 60, y: titleBox.y + titleBox.height / 2, ring: true },
    { where: "right below it, the menu bar", x: menuBox.x + menuBox.width - 260, y: menuBox.y + menuBox.height / 2, ring: true },
    { where: "the search box", x: inputBox.x + inputBox.width / 3, y: inputBox.y + inputBox.height / 2, ring: false },
    { where: "just under the search box", x: inputBox.x + inputBox.width / 3, y: inputBox.y + inputBox.height + 4, ring: true },
    { where: "the title bar again", x: titleBox.x + titleBox.width + 60, y: titleBox.y + titleBox.height / 2, ring: true }
  ];
  for (const stop of stops) {
    await page.mouse.move(stop.x, stop.y, { steps: 6 });
    await expect.poll(() => ringShown(page), { message: stop.where }).toBe(stop.ring);
    const asked = await cursorAt(page, stop.x, stop.y);
    if (stop.ring) expect(asked, stop.where).toBe("none");
    else expect(asked, stop.where).toMatch(/^(auto|text)$/);
  }

  // □: fills the screen and says Restore Down, then back as it was.
  const max = page.getByTestId("window-maximize");
  const before = await invoke<boolean>(page, "plugin:window|is_maximized", { label: "main" });
  await max.click();
  await expect.poll(() => invoke<boolean>(page, "plugin:window|is_maximized", { label: "main" })).toBe(!before);
  await expect(max).toHaveAttribute("aria-label", before ? "Maximize" : "Restore Down");
  await max.click();
  await expect.poll(() => invoke<boolean>(page, "plugin:window|is_maximized", { label: "main" })).toBe(before);
  await expect(max).toHaveAttribute("aria-label", before ? "Restore Down" : "Maximize");

  // −: down to the taskbar, then brought back as the taskbar would.
  await page.getByTestId("window-minimize").click();
  await expect.poll(() => invoke<boolean>(page, "plugin:window|is_minimized", { label: "main" })).toBe(true);
  await invoke(page, "plugin:window|unminimize", { label: "main" });
  await expect.poll(() => invoke<boolean>(page, "plugin:window|is_minimized", { label: "main" })).toBe(false);
});
