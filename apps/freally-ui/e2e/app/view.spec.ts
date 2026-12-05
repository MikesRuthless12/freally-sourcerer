import type { Page } from "@playwright/test";

import { answerAppDialogs, expect, FIXTURES, invoke, menuItem, openedSoFar, pick, RESULTS, search, searched, test } from "./window";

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

/**
 * The pointer moved off the results, onto the title bar: a tile left under it after a pick or a
 * click would open its hover preview, over the menu bar when the tile is at the window's left.
 */
async function park(page: Page): Promise<void> {
  await page.mouse.move(8, 8);
}

/** Whether View's `item` carries its tick, read from the open menu and closed again. */
async function ticked(page: Page, item: string): Promise<string | null> {
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: "View", exact: true }).click();
  const state = await menuItem(page, item).last().getAttribute("aria-checked");
  await page.keyboard.press("Escape");
  return state;
}

test("View › Details lays the results out in rows @view-details", async ({ window: page }) => {
  await search(page, "srcfx-notes");
  await pick(page, "View", "Details");
  expect(await setting(page, "thumb_size")).toBe("details");
  expect(await setting(page, "row_density")).toBe("compact");
  // Rows under their column header, ticked in the menu (Build 10).
  const lens = page.locator('section.lens[data-lens="filename"]');
  await expect(lens.locator(".rows")).toHaveAttribute("data-view", "details");
  await expect(lens.locator(".header-row")).toBeVisible();
  await expect(lens.getByRole("option", { name: /srcfx-notes-alpha\.txt/ })).toHaveClass(/\brow\b/);
  expect(await ticked(page, "Details")).toBe("true");
});

/**
 * Build 10 (TASK-056): View › Extra Large, Large and Medium Thumbnails draw the results as tiles,
 * a picture as the system draws it (Windows' shell thumbnail, the one Explorer shows), fitted
 * inside the size; a file the system has no thumbnail for shows its type's icon. Each size kept in
 * the settings and ticked in the menu; Details brings the rows back.
 */
test("View › Extra Large, Large and Medium Thumbnails draw the results as tiles @view-thumbs", async ({
  window: page
}) => {
  const lens = page.locator('section.lens[data-lens="filename"]');
  try {
    await search(page, "srcfx-wide-photo");
    for (const [item, view, px] of [
      ["Extra Large Thumbnails", "xl", 256],
      ["Large Thumbnails", "l", 96],
      ["Medium Thumbnails", "m", 48]
    ] as const) {
      await pick(page, "View", item);
      await park(page);
      await expect(lens.locator(".rows"), item).toHaveAttribute("data-view", view);
      await expect.poll(() => setting(page, "thumb_size"), item).toBe(view);
      await expect(lens.locator(".header-row"), item).toHaveCount(0);
      const tile = lens.getByRole("option", { name: /srcfx-wide-photo\.png/ });
      await expect(tile, item).toHaveClass(/\btile\b/);
      const picture = tile.locator("img.picture");
      await expect(picture, item).toHaveAttribute("src", /^data:image\/png;base64,/, { timeout: 20_000 });
      const drawn = await picture.evaluate((img: HTMLImageElement) => [img.naturalWidth, img.naturalHeight]);
      expect(Math.min(...drawn), item).toBeGreaterThan(0);
      expect(Math.max(...drawn), item).toBeLessThanOrEqual(px);
      expect(await ticked(page, item), item).toBe("true");
      expect(await ticked(page, "Details"), item).toBe("false");
    }
    // A text file has no thumbnail of its own: its type's icon.
    await search(page, "srcfx-notes-alpha");
    const words = lens.getByRole("option", { name: /srcfx-notes-alpha\.txt/ });
    await expect(words.locator("img.icon, .glyph")).toBeVisible();
    await expect(words.locator("img.picture")).toHaveCount(0);
    // A tile is selected by a click, as a row is.
    await words.click();
    await park(page);
    await expect(words).toHaveAttribute("aria-selected", "true");
  } finally {
    await pick(page, "View", "Details");
    await expect(lens.locator(".rows")).toHaveAttribute("data-view", "details");
  }
});

test("View › Refresh runs the search again @view-refresh", async ({ window: page }) => {
  await search(page, "srcfx-notes");
  // The search runs again: a finished search is counted, and it finds the same file.
  await searched(page, () => pick(page, "View", "Refresh"));
  await expect(page.getByRole("option", { name: /srcfx-notes-alpha\.txt/ }).first()).toBeVisible();
});

/**
 * Build 10 (TASK-056): File › New Search Window opens a second window of the app, with the title
 * bar Sourcerer draws, its own search and results over the same index; closed from its own bar,
 * it goes alone, and the first window still answers.
 */
test("File › New Search Window opens a second search window over the same index @new-window", async ({
  window: page
}) => {
  const opened = page.context().waitForEvent("page", { timeout: 30_000 });
  await pick(page, "File", "New Search Window");
  const second = await opened;
  try {
    await expect(second.getByTestId("search-input")).toBeVisible({ timeout: 30_000 });
    await expect(second.getByTestId("titlebar")).toBeVisible();
    // Its own search, over the same index; the first window's stays as it was.
    await search(page, "srcfx-notes");
    await search(second, "srcfx-wide-photo");
    await expect(second.getByRole("option", { name: /srcfx-wide-photo\.png/ }).first()).toBeVisible();
    await expect(page.getByTestId("search-input")).toHaveValue("srcfx-notes");
    // Closed from its own title bar: it goes alone (File › Close and Ctrl+W close it the same way;
    // File › Exit there ends the app).
    const closed = second.waitForEvent("close", { timeout: 30_000 });
    await second.getByTestId("window-close").click();
    await closed;
  } catch (e) {
    await second.screenshot({ path: `${RESULTS}/new-window-second.png` }).catch(() => undefined);
    console.log("[new-window] second:", second.url(), (await second.content().catch(() => "")).slice(0, 600));
    throw e;
  } finally {
    // ⛔ Never closed through the protocol: every window's webview shares one browser, and closing
    // a page that way took the whole app down (2026-11-23). Its own title bar, or left open.
    if (!second.isClosed()) {
      await second.getByTestId("window-close").click({ timeout: 5_000 }).catch(() => undefined);
    }
  }
  await search(page, "srcfx-notes");
  await expect(page.getByRole("option", { name: /srcfx-notes-alpha\.txt/ }).first()).toBeVisible();
});

/**
 * Build 10 (TASK-056): View › Lenses › Filename, Content and Audio each hide their section and
 * show it again, the choice kept in the app's own settings (Similarity: `similarity.spec.ts`).
 */
test("View › Lenses: Filename, Content and Audio hide and show their sections @view-lenses", async ({
  window: page
}) => {
  await search(page, "srcfx");
  for (const [item, lens] of [
    ["Filename", "filename"],
    ["Content", "content"],
    ["Audio", "audio"]
  ] as const) {
    const section = page.locator(`section.lens[data-lens="${lens}"]`);
    await expect(section, item).toBeVisible();
    await pick(page, "View", "Lenses", item);
    await expect(section, item).toHaveCount(0);
    await expect
      .poll(async () => (await setting<Record<string, boolean>>(page, "lens_visibility"))[lens], item)
      .toBe(false);
    await pick(page, "View", "Lenses", item);
    await expect(section, item).toBeVisible();
    await expect
      .poll(async () => (await setting<Record<string, boolean>>(page, "lens_visibility"))[lens], item)
      .toBe(true);
  }
});

/**
 * Build 10 (TASK-056): every View › Sort by choice is ticked when picked (each one's order is
 * pinned by `sort.test.ts`), and Ascending and Descending turn the order round. The choices with
 * nothing to sort by left the menu; Build 11 (TASK-060) brought Run Count and Date Run back with the
 * run history they sort by (`launcher.spec.ts`).
 */
test("View › Sort by: each choice ticked, and the order turned round @view-sort", async ({ window: page }) => {
  await search(page, "srcfx");
  for (const item of ["Path", "Size", "Extension", "Type", "Date Modified", "Attributes", "Run Count", "Date Run", "Length", "Similarity Score", "Name"]) {
    await pick(page, "View", "Sort by", item);
    await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: "View", exact: true }).click();
    await menuItem(page, "Sort by").last().hover();
    await expect(menuItem(page, item).last(), item).toHaveAttribute("aria-checked", "true");
    await page.keyboard.press("Escape");
  }
  // The choices with nothing to sort by are gone, read with the submenu open.
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: "View", exact: true }).click();
  await menuItem(page, "Sort by").last().hover();
  await expect(menuItem(page, "Ascending").last()).toBeVisible();
  for (const gone of ["Date Created", "Date Accessed", "Date Recently Changed", "File List Filename", "LUFS"]) {
    await expect(menuItem(page, gone), gone).toHaveCount(0);
  }
  await page.keyboard.press("Escape");
  const names = async () =>
    (await page.locator('section.lens[data-lens="filename"]').getByRole("option").allTextContents()).map(
      (text) => /srcfx-[^\s/\\]+/.exec(text)?.[0] ?? text
    );
  await pick(page, "View", "Sort by", "Ascending");
  const up = await names();
  expect(up.length).toBeGreaterThan(2);
  await pick(page, "View", "Sort by", "Descending");
  await expect.poll(names).toEqual([...up].reverse());
  await pick(page, "View", "Sort by", "Ascending");
});

/**
 * Build 10 (TASK-056): View › Go To asks for a folder and shows it in the system's file manager
 * (the leg keeps it from opening, and reads it from its ledger); Cancel opens nothing.
 */
test("View › Go To shows the folder chosen in the file manager @view-go-to", async ({ window: page }) => {
  // What the shell kept back (a folder revealed), apart from the dialogs the door answered.
  const kept = async () =>
    (await openedSoFar(page)).filter((o) => o.cmd === "shell").map((o) => o.args.what);
  const before = (await kept()).length;
  // The folder dialog is the backend's since S-13 (4fd0d8e), so its answers go
  // to the backend's door (found 2026-12-05: the page's queue never reached it).
  await answerAppDialogs(page, null);
  await pick(page, "View", "Go To");
  await answerAppDialogs(page, FIXTURES);
  await pick(page, "View", "Go To");
  await expect.poll(async () => (await kept()).slice(before)).toEqual([`reveal ${FIXTURES}`]);
});
