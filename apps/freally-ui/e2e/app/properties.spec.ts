import type { Page } from "@playwright/test";

import { expect, search, searched, test } from "./window";

/** A column header's sort button: Fluent isolates the name it is given (U+2068 … U+2069). */
const sortBy = (name: string) => new RegExp(`^Sort by \u2068?${name}\u2069?$`);

/**
 * Property columns and result statistics on the real app (SRC-N06, SRC-N07;
 * Build 4, TASK-010), over the leg's own folder.
 */

/** The fixture names the results show, in order, once they settle. */
async function shown(page: Page): Promise<string[]> {
  // The filename lens's own list: its order is the sort's.
  const rows = page.getByRole("listbox", { name: "Filename" }).getByRole("option");
  let last = "";
  await expect
    .poll(
      async () => {
        const now = (await rows.allTextContents()).join("|");
        const same = now === last && now !== "";
        last = now;
        return same;
      },
      { timeout: 30_000 }
    )
    .toBe(true);
  return (await rows.allTextContents()).map((text) => /srcfx-[\w.-]+/.exec(text)?.[0] ?? text);
}

/** The Filters toolbar's kinds, as it labels them in English. */
const ALL_KINDS = ["Audio", "Video", "Image", "Document", "Executable", "Archive", "Folder"];
const PICTURES = "Image";

/** The filename lens's own section: each lens has its own header, its own + and its own columns. */
const filenameLens = (page: Page) =>
  page.locator("section").filter({ has: page.getByRole("heading", { name: "Filename", exact: true }) });

test("a property column added from the header's + menu, which opens on screen @column-add", async ({
  window: page
}) => {
  await search(page, "srcfx");
  await filenameLens(page).getByRole("button", { name: "Add column" }).click();
  const menu = page.getByRole("menu", { name: "Add column" });
  await expect(menu).toBeVisible();
  // ⛔ A fixed bug: the menu opened past the window's right edge.
  const box = (await menu.boundingBox())!;
  const view = page.viewportSize() ?? (await page.evaluate(() => ({ width: innerWidth, height: innerHeight })));
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(view.width);
  await menu.getByRole("menuitemcheckbox", { name: "Width", exact: true }).click();
  await expect(filenameLens(page).getByRole("button", { name: sortBy("Width") })).toBeVisible();
  // ⛔ Filled at once, no keystroke needed (found 2026-11-17: the new
  // column stayed blank until the next search).
  await expect(filenameLens(page).getByRole("option", { name: /srcfx-wide-photo\.png/ })).toContainText(/1,?920/);
});

test("sorted by a property both ways, the rows without it last @column-sort", async ({ window: page }) => {
  await search(page, "srcfx");
  const lens = filenameLens(page);
  const header = lens.getByRole("button", { name: sortBy("Width") });
  // `has` is matched inside each header: the button by itself, not through the lens.
  const column = lens
    .getByRole("columnheader")
    .filter({ has: page.getByRole("button", { name: sortBy("Width") }) });
  await header.click();
  await expect(column).toHaveAttribute("aria-sort", "ascending");
  await expect.poll(async () => (await shown(page)).slice(0, 2)).toEqual(["srcfx-tall-photo.png", "srcfx-wide-photo.png"]);
  expect((await shown(page)).length).toBeGreaterThan(2);
  await header.click();
  await expect(column).toHaveAttribute("aria-sort", "descending");
  // descending, and the rows with no width still last
  await expect.poll(async () => (await shown(page)).slice(0, 2)).toEqual(["srcfx-wide-photo.png", "srcfx-tall-photo.png"]);
});

test("narrowed to Pictures, the columns are a picture's @auto-layout", async ({ window: page }) => {
  await search(page, "srcfx");
  // The Filters toolbar above the results (the sidebar is hidden unless View › Sidebar shows it).
  const kinds = page.getByRole("toolbar", { name: "Filters" });
  try {
    // Every kind but pictures off, one by one, as a person clicks them; each
    // press runs the search again.
    for (const kind of ALL_KINDS.filter((k) => k !== PICTURES)) {
      const chip = kinds.getByRole("button", { name: kind, exact: true });
      await searched(page, () => chip.click());
      await expect(chip).toHaveAttribute("aria-pressed", "false");
    }
    for (const column of ["Dimensions", "Megapixels", "Camera model"])
      await expect(filenameLens(page).getByRole("button", { name: sortBy(column) })).toBeVisible();
    expect((await shown(page)).sort()).toEqual(["srcfx-tall-photo.png", "srcfx-wide-photo.png"]);
  } finally {
    // ⛔ Back to every kind, whatever happened: a filter left on narrows every
    // search after this test (found 2026-11-17).
    for (const kind of ALL_KINDS) {
      const chip = kinds.getByRole("button", { name: kind, exact: true });
      if ((await chip.getAttribute("aria-pressed")) !== "true") await searched(page, () => chip.click());
    }
  }
  await expect(kinds.getByRole("button", { name: "Audio", exact: true })).toHaveAttribute("aria-pressed", "true");
});

test("narrowed to Audio, the columns are a song's tags, and they sort @auto-layout-audio", async ({
  window: page
}) => {
  // Build 6, TASK-035: as Pictures shows dimensions, Audio shows the tags.
  await search(page, "srcfx");
  const kinds = page.getByRole("toolbar", { name: "Filters" });
  try {
    for (const kind of ALL_KINDS.filter((k) => k !== "Audio")) {
      const chip = kinds.getByRole("button", { name: kind, exact: true });
      await searched(page, () => chip.click());
      await expect(chip).toHaveAttribute("aria-pressed", "false");
    }
    for (const column of ["Artist", "Title", "Album", "Duration"])
      await expect(filenameLens(page).getByRole("button", { name: sortBy(column) })).toBeVisible();
    const song = filenameLens(page).getByRole("option", { name: /srcfx-note-g\.mp3/ });
    await expect(song).toContainText("Ada Lovelace");
    await expect(song).toContainText("Note G");
    // Sorted by artist, the tagged song first and the untagged tones after.
    await filenameLens(page).getByRole("button", { name: sortBy("Artist") }).click();
    await expect.poll(async () => (await shown(page))[0]).toBe("srcfx-note-g.mp3");
    expect((await shown(page)).sort()).toEqual([
      "srcfx-kick-hit.aiff",
      "srcfx-note-g.mp3",
      "srcfx-pad-loop.wav",
      "srcfx-tone-3s.wav",
      "srcfx-tone-long.wav"
    ]);
  } finally {
    // Back to every kind, whatever happened (see @auto-layout).
    for (const kind of ALL_KINDS) {
      const chip = kinds.getByRole("button", { name: kind, exact: true });
      if ((await chip.getAttribute("aria-pressed")) !== "true") await searched(page, () => chip.click());
    }
  }
});

test("result statistics open from the status bar's count @statistics", async ({ window: page }) => {
  await search(page, "srcfx ext:png");
  await expect.poll(async () => (await shown(page)).length).toBe(2);
  await page.getByTestId("result-count").click();
  const stats = page.getByRole("dialog", { name: "Result statistics" });
  await expect(stats).toBeVisible();
  await expect(stats.getByText("Files", { exact: true }).locator("..")).toContainText("2");
  // THE FLEET DISPLAY (TASK-011A): each breakdown drawn as lit bars on the plot kit's glass screen.
  await expect(stats.locator(".plot-screen").first()).toBeVisible();
  expect(await stats.locator("rect.plot-run").count()).toBeGreaterThan(0);
  await stats.getByRole("button", { name: "Close" }).click();
  await expect(stats).toBeHidden();
});
