import type { Page } from "@playwright/test";

import { expect, invoke, pick, search, searched, test } from "./window";

/**
 * The View menu on the real app (TASK-031C): each item does what it says on
 * the page, and what it sets reaches the app's own settings, read back from
 * the backend (`settings_get`).
 */

async function setting<T>(page: Page, key: string): Promise<T> {
  const state = await invoke<Record<string, unknown>>(page, "settings_get");
  return state[key] as T;
}

test("View › Sidebar, Status Bar and Preview hide and show their panes @view-panes", async ({ window: page }) => {
  // Each pane both ways, from however it starts (the sidebar starts hidden),
  // and each change kept in the app's own settings.
  for (const [item, key, pane] of [
    ["Sidebar", "show_sidebar", page.getByTestId("sidebar")],
    ["Status Bar", "show_status_bar", page.getByTestId("result-count")],
    ["Preview", "show_preview", null]
  ] as const) {
    const shown = await setting<boolean>(page, key);
    for (const now of [!shown, shown]) {
      await pick(page, "View", item);
      if (pane) await (now ? expect(pane, item).toBeVisible() : expect(pane, item).toBeHidden());
      await expect.poll(() => setting(page, key), key).toBe(now);
    }
  }
});

test("View › Theme: light, dark and system, on the page and in the settings @view-theme", async ({ window: page }) => {
  const html = page.locator("html");
  await pick(page, "View", "Theme", "Light");
  await expect(html).toHaveAttribute("data-theme", "light");
  await expect.poll(() => setting(page, "theme")).toBe("light");
  await pick(page, "View", "Theme", "System");
  // System says which it shows: the system's own.
  await expect(html).toHaveAttribute("data-theme", /^(light|dark)$/);
  await expect.poll(() => setting(page, "theme")).toBe("system");
  await pick(page, "View", "Theme", "Dark");
  await expect(html).toHaveAttribute("data-theme", "dark");
  await expect.poll(() => setting(page, "theme")).toBe("dark");
});

test("View › Zoom in, out and reset scale the whole page @view-zoom", async ({ window: page }) => {
  const zoom = () => page.evaluate(() => Number(getComputedStyle(document.documentElement).zoom || 1));
  expect(await zoom()).toBeCloseTo(1, 2);
  await pick(page, "View", "Zoom", "Zoom In");
  await expect.poll(zoom).toBeCloseTo(1.1, 2);
  // ⛔ The owner, 2026-11-18: the title bar lost after resizing, for good. Zoomed, the page is never
  // taller than the window, so focus moving through it never scrolls the bar out of reach.
  for (let i = 0; i < 15; i += 1) await page.keyboard.press("Tab");
  const reach = await page.evaluate(() => {
    const over = (el: Element) => el.scrollHeight - el.clientHeight;
    return {
      over: Math.max(over(document.documentElement), over(document.body)),
      scrolled: document.documentElement.scrollTop + document.body.scrollTop,
      barTop: Math.round(document.querySelector('[data-testid="titlebar"]')!.getBoundingClientRect().top)
    };
  });
  expect(reach).toEqual({ over: 0, scrolled: 0, barTop: 0 });
  await page.keyboard.press("Escape");
  await pick(page, "View", "Zoom", "Zoom Out");
  await pick(page, "View", "Zoom", "Zoom Out");
  await expect.poll(zoom).toBeCloseTo(0.9, 2);
  await pick(page, "View", "Zoom", "Reset");
  await expect.poll(zoom).toBeCloseTo(1, 2);
});

test("View › Window Size resizes the window and keeps the size @view-window-size", async ({ window: page }) => {
  const size = () => page.evaluate(() => ({ w: innerWidth, h: innerHeight }));
  for (const [item, w, h] of [
    ["Small", 900, 600],
    ["Large", 1500, 960],
    ["Auto Fit", 1200, 800],
    ["Medium", 1100, 720]
  ] as const) {
    await pick(page, "View", "Window Size", item);
    // The inner size is the outer one less the frame and the title bar. ⚠ Polled as a whole:
    // the last item's size can pass "over w - 40" before this one lands (found 2026-11-17,
    // Auto Fit's 1200 read as Medium's).
    await expect
      .poll(async () => {
        const now = await size();
        return now.w > w - 40 && now.w <= w && now.h <= h;
      }, item)
      .toBe(true);
    await expect.poll(() => setting(page, "window_size"), item).toEqual({ w, h });
  }
});

test("View › On Top: never, always, while searching @view-on-top", async ({ window: page }) => {
  for (const [item, value] of [
    ["Always", "always"],
    ["While Searching", "while_searching"],
    ["Never", "never"]
  ] as const) {
    await pick(page, "View", "On Top", item);
    await expect.poll(() => setting(page, "on_top"), item).toBe(value);
  }
});

test("View › Details lays the results out in rows @view-details", async ({ window: page }) => {
  await pick(page, "View", "Details");
  expect(await setting(page, "thumb_size")).toBe("details");
  expect(await setting(page, "row_density")).toBe("compact");
});

test("View › Refresh runs the search again @view-refresh", async ({ window: page }) => {
  await search(page, "srcfx-notes");
  // The search runs again: a finished search is counted, and it finds the same file.
  await searched(page, () => pick(page, "View", "Refresh"));
  await expect(page.getByRole("option", { name: /srcfx-notes-alpha\.txt/ }).first()).toBeVisible();
});
