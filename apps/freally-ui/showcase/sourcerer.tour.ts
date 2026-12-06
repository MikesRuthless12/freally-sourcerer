import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { expect, test } from '@playwright/test';

import { Camera, openApp } from './director';
import { bridge, dismiss, options, pick, row, search, withInbox, withTwins } from './steps';

/**
 * ⛔⛔ THE FEATURE VIDEOS: ONE SILENT ENGLISH CLIP PER DOCUMENTATION SECTION, FILMED IN THE REAL
 * APP (Build 5.9, TASK-031; MIDI Master's way, the owner's word: "the "Real app" for features that
 * are in my documentation for where to click"). Each test is one section of
 * `docs/documentation.html`, named by its id, its clip `docs/demos/<id>.webm` with a poster beside
 * it. The release app, the shipped build without test doors, on the app leg's scratch profile and
 * its own fixture files (`srcfx-*`, made by the leg: never a person's files).
 *
 * ⚠ One app for the whole run, the tours in order: the first run is answered once, off camera, and
 * each tour leaves the window as it found it. ⚠ No clip for the sections that are words, not
 * clicks: Portable mode, the command line, Privacy, Questions.
 */

test.describe.configure({ mode: 'serial' });

/** A tour: the app, the camera rolling, the steps, the clip cut under the section's id. */
function tour(id: string, title: string, steps: Parameters<typeof film>[1]) {
  test(`${id}: ${title}`, async () => {
    await film(id, steps);
  });
}

async function film(
  id: string,
  steps: (ctx: Awaited<ReturnType<typeof openApp>> & { camera: Camera }) => Promise<void>,
): Promise<void> {
  const app = await openApp();
  const camera = new Camera(app.page);
  try {
    await camera.roll();
    await app.director.hold(600);
    await steps({ ...app, camera });
    await app.director.hold(800);
    await camera.cut(id);
  } finally {
    await app.browser.close();
  }
}

tour('start', 'the first search', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx');
  await expect(row(page, /srcfx/)).toBeVisible({ timeout: 30_000 });
  camera.poster();
  await director.point(row(page, /srcfx/), 1200);
});

tour('search', 'names, wildcards and a fresh look', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx-notes');
  await director.hold(800);
  await search(page, director, 'srcfx*.txt');
  camera.poster();
  await director.press('F5');
  await director.hold(900);
});

tour('lenses', 'each lens its own section, and You might mean', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx');
  const sections = page.locator('section[aria-label], [role="listbox"]');
  await director.point(sections.first(), 1100);
  await director.hold(600);
  // Build 7: a typo, and the names it is like under You might mean, each with how alike it is.
  await search(page, director, 'srcfx-notes-alpah');
  const near = page.locator('section[data-lens="similarity"]').getByRole('option').first();
  await expect(near).toBeVisible({ timeout: 30_000 });
  await director.point(near, 1100);
  camera.poster();
  await director.hold(900);
});

tour('syntax', 'modifiers, and the regex builder', async ({ page, director, camera }) => {
  await search(page, director, 'ext:txt srcfx');
  await director.hold(900);
  // Build 6: a song's tags and a sample's loop answer modifiers too (the table's music and
  // sample-pack rows), read from each file's header.
  await search(page, director, 'srcfx artist:lovelace');
  await expect(row(page, /srcfx-note-g\.mp3/)).toBeVisible({ timeout: 30_000 });
  await director.point(row(page, /srcfx-note-g\.mp3/), 900);
  await search(page, director, 'srcfx loop:yes');
  await expect(row(page, /srcfx-pad-loop\.wav/)).toBeVisible({ timeout: 30_000 });
  await director.point(row(page, /srcfx-pad-loop\.wav/), 900);

  // Build 9: a macro names a search for any other to use (deleted again after), and a checksum
  // finds a file from its first digits, with the rest of the search. ⚠ The loop's hover preview,
  // opened by the rest on its row, covers the menu bar: Escape closes it (and clears the search),
  // as a person would; the rows after are not rested on, so it does not open again.
  await dismiss(director);
  await pick(page, director, 'Search', 'Organize Macros…');
  const macros = page.getByRole('dialog', { name: 'Macros' });
  await director.click(macros.getByTestId('macro-name'));
  await director.type('notes');
  await director.click(macros.getByTestId('macro-query'));
  await director.type('srcfx-notes ext:txt');
  await director.click(macros.getByRole('button', { name: 'Add', exact: true }));
  await expect(macros.getByText('notes:', { exact: true })).toBeVisible();
  await director.hold(700);
  await dismiss(director);
  await search(page, director, 'notes: alpha');
  const notes = row(page, /srcfx-notes-alpha/);
  await expect(notes).toBeVisible({ timeout: 30_000 });
  // Its checksum, read now: the search on screen leans on the macro deleted next.
  const shown = (await notes.locator('.cell.path').textContent())?.trim() ?? '';
  const file = shown.endsWith('srcfx-notes-alpha.txt') ? shown : join(shown, 'srcfx-notes-alpha.txt');
  const sum = createHash('sha256').update(readFileSync(file)).digest('hex');
  await director.hold(900);
  await pick(page, director, 'Search', 'Organize Macros…');
  await director.click(macros.getByRole('button', { name: 'Delete', exact: true }));
  await expect(macros.getByText('No macros yet.')).toBeVisible();
  await dismiss(director);
  await search(page, director, `srcfx sha256:${sum.slice(0, 12)}`);
  await expect(row(page, /srcfx-notes-alpha/)).toBeVisible({ timeout: 30_000 });
  await director.point(row(page, /srcfx-notes-alpha/), 1100);

  await director.click(page.getByTestId('regex-builder-open'));
  await director.hold(800);
  camera.poster();
  await director.click(page.getByTestId('regex-builder-open'));
  await director.hold(500);
});

tour('filters', 'a quick filter on and off', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx');
  const chip = page.locator('.chip').first();
  await director.click(chip);
  await director.hold(1000);
  camera.poster();
  await director.click(chip);
  await director.hold(700);
});

tour('bookmarks', 'a search kept as a bookmark', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx-notes');
  await pick(page, director, 'Bookmarks', 'Organize Bookmarks…');
  await director.hold(900);
  camera.poster();
  await dismiss(director);

  // Build 8: a tag and a collection, kept beside the index, never in the file; the sidebar
  // opens the collection by searching for its files. Taken away again after.
  const notes = row(page, /srcfx-notes-alpha/);
  await expect(notes).toBeVisible({ timeout: 30_000 });
  await director.moveTo(notes);
  await notes.click({ button: 'right' });
  await director.hold(500);
  await director.click(page.getByRole('menuitem', { name: 'Tags…', exact: true }));
  await director.click(page.getByTestId('tags-input'));
  await director.type('work');
  await director.click(page.getByTestId('tags-dialog').getByRole('button', { name: 'OK', exact: true }));
  await search(page, director, 'tag:work');
  await expect(row(page, /srcfx-notes-alpha/)).toBeVisible({ timeout: 30_000 });
  await director.hold(700);
  await director.moveTo(row(page, /srcfx-notes-alpha/));
  await row(page, /srcfx-notes-alpha/).click({ button: 'right' });
  await director.hold(500);
  await director.click(page.getByRole('menuitem', { name: 'New collection…', exact: true }));
  await director.click(page.getByTestId('collection-name'));
  await director.type('Taxes 2026');
  await director.click(page.getByTestId('collection-dialog').getByRole('button', { name: 'OK', exact: true }));
  await pick(page, director, 'View', 'Sidebar');
  const opened = page.getByTestId('sidebar-collections').locator('button.open', { hasText: 'Taxes 2026' });
  await director.click(opened);
  await expect(page.getByTestId('search-input')).toHaveValue('collection:"Taxes 2026"');
  await director.hold(1200);
  // The poster: the collection open from the sidebar, its file found (Build 8's feature).
  camera.poster();
  await pick(page, director, 'View', 'Sidebar');
  const path = (await row(page, /srcfx-notes-alpha/).locator('.cell.path').textContent())?.trim();
  if (path) await bridge(page, 'annotations_tags', { paths: [path], add: [], remove: ['work'] });
  await bridge(page, 'collections_delete', { name: 'Taxes 2026' });

  // Build 9: a snapshot keeps what a search finds now, and a monitor keeps watching it. An invoice
  // that arrives later is counted in the sidebar, listed when the monitor is opened, and shown as
  // added when the snapshot is compared with now. Both taken away again after.
  await withInbox(page, async (arrive) => {
    await search(page, director, 'invoice');
    await expect(row(page, /invoice-2026-03/)).toBeVisible({ timeout: 30_000 });
    await pick(page, director, 'File', 'Save Snapshot…');
    const snapshots = page.getByRole('dialog', { name: 'Snapshots' });
    await director.click(snapshots.getByTestId('snapshot-name'));
    await director.type('March');
    await director.click(snapshots.getByRole('button', { name: 'Save Snapshot', exact: true }));
    const march = snapshots.getByTestId('snapshots-list').locator('.row', { hasText: 'March' });
    await expect(march).toBeVisible();
    await director.hold(700);
    await dismiss(director);
    await pick(page, director, 'Search', 'Monitor This Search…');
    const monitors = page.getByRole('dialog', { name: 'Monitors' });
    await director.click(monitors.getByTestId('monitor-name'));
    await director.type('Invoices');
    await director.click(monitors.getByRole('button', { name: 'Monitor', exact: true }));
    await expect(monitors.getByTestId('monitors-list').locator('.row', { hasText: 'Invoices' })).toBeVisible();
    await director.hold(600);
    await dismiss(director);
    await pick(page, director, 'View', 'Sidebar');
    const watched = page.getByTestId('sidebar-monitors').locator('button.open', { hasText: 'Invoices' });
    // The hand waits on the monitor, where its count appears: never on a result's row, whose
    // hover preview would open over the sidebar.
    await director.moveTo(watched);
    await arrive('invoice-2026-04.pdf');
    await expect(watched.locator('.count')).toHaveText('1', { timeout: 30_000 });
    await director.hold(900);
    await director.click(watched);
    await expect(monitors.getByTestId('monitor-opened')).toContainText('invoice-2026-04.pdf', { timeout: 30_000 });
    await director.hold(1200);
    await dismiss(director);
    await pick(page, director, 'View', 'Sidebar');
    await pick(page, director, 'Search', 'Snapshots…');
    await director.click(march.getByRole('button', { name: 'Compare with Now', exact: true }));
    await expect(snapshots.getByTestId('snapshot-compared')).toContainText('invoice-2026-04.pdf', { timeout: 30_000 });
    await director.hold(1400);
    await dismiss(director);
    await bridge(page, 'snapshots_delete', { name: 'March' });
    await bridge(page, 'monitors_delete', { name: 'Invoices' });
  });
});

tour('results', 'the result menu, duplicates and a column', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx-notes');
  const target = row(page, /srcfx-notes/);
  await director.moveTo(target);
  await target.click({ button: 'right' });
  await director.hold(1100);
  camera.poster();
  await dismiss(director);
  // Build 7: copies under other names grouped by their bytes; keep the oldest, select the rest.
  await withTwins(page, async () => {
    await search(page, director, 'twinpic dupe:content');
    await expect(page.locator('.group-header')).toHaveCount(1, { timeout: 30_000 });
    await director.point(page.locator('.group-label').first(), 900);
    await pick(page, director, 'Edit', 'Select Duplicates', 'Keep the Oldest');
    await director.hold(1200);
  });
  // Build 10: the results as tiles, each picture drawn small as Explorer draws it, then the rows
  // again. ⚠ After each pick the hand goes to the title bar at once: left on a tile, its hover
  // preview would open over the menu bar (the syntax tour, 2026-11-23).
  const titlebar = page.getByTestId('titlebar');
  const picture = page.locator('section.lens[data-lens="filename"] img.picture').first();
  await search(page, director, 'srcfx ext:png;jpg;jpeg');
  await pick(page, director, 'View', 'Large Thumbnails');
  await director.moveTo(titlebar);
  await expect(picture).toBeVisible({ timeout: 20_000 });
  await director.hold(1600);
  await pick(page, director, 'View', 'Extra Large Thumbnails');
  await director.moveTo(titlebar);
  await expect(picture).toBeVisible({ timeout: 20_000 });
  await director.hold(1800);
  await pick(page, director, 'View', 'Details');
  await director.moveTo(titlebar);
  await director.hold(800);
  // Build 11: Sort by › Run Count and Date Run, the runs of what you open from the app. ⚠ Nothing
  // is opened on camera: this is the shipped build, with no test doors, and an open would start
  // the program on the screen. The choice is picked, and the submenu shown with it ticked.
  await pick(page, director, 'View', 'Sort by', 'Run Count');
  await director.moveTo(titlebar);
  await director.click(page.getByRole('navigation', { name: 'Main menu' }).getByRole('button', { name: 'View', exact: true }));
  await director.point(page.getByRole('menuitem', { name: /^Sort by/ }).last(), 450);
  const runCount = page.getByRole('menuitemradio', { name: /^Run Count/ }).last();
  await expect(runCount).toHaveAttribute('aria-checked', 'true');
  await director.hold(1800);
  await dismiss(director);
  await pick(page, director, 'View', 'Sort by', 'Name');
  await director.moveTo(titlebar);
});

tour('rename', 'renaming in bulk, previewed first', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx-notes-alpha');
  await director.click(row(page, /srcfx-notes-alpha/));
  await pick(page, director, 'Edit', 'Rename…');
  const dialog = page.getByRole('dialog', { name: /^Rename/ });
  await expect(dialog).toBeVisible();
  await director.hold(1000);
  camera.poster();
  await dismiss(director);
});

tour('preview', 'the preview pane and the Large Preview', async ({ page, director, camera }) => {
  await search(page, director, 'srcfx-notes-alpha');
  await director.click(row(page, /srcfx-notes-alpha/));
  await pick(page, director, 'View', 'Preview');
  await director.hold(1100);
  camera.poster();
  await pick(page, director, 'View', 'Preview');
  // The hover preview (2026-11-18): three seconds of rest on a name, and the square beside it.
  await search(page, director, 'srcfx-wide-photo');
  await director.moveTo(row(page, /srcfx-wide-photo/).locator('.cell.name'));
  await expect(page.getByTestId('hover-peek')).toBeVisible({ timeout: 6_000 });
  await director.hold(1600);
});

tour('drives', 'volumes and file lists', async ({ page, director, camera }) => {
  await options(page, director, 'Volumes');
  camera.poster();
  await director.hold(900);
  await dismiss(director);
});

tour('health', 'Index Health', async ({ page, director, camera }) => {
  await pick(page, director, 'Tools', 'Index maintenance', 'Index Health…');
  await expect(page.getByRole('dialog', { name: /Index health/i })).toBeVisible({ timeout: 20_000 });
  await director.hold(1100);
  camera.poster();
  await dismiss(director);
});

tour('settings', 'Options, and the hotkey', async ({ page, director, camera }) => {
  await options(page, director, 'UI');
  camera.poster();
  await director.hold(900);
  await dismiss(director);
});

tour('language', 'the app in another language', async ({ page, director, camera }) => {
  const dialog = await options(page, director, 'Locale');
  await director.choose(dialog.locator('#lc-locale'), 'fr', 'Français');
  await director.hold(1200);
  camera.poster();
  // Cancel puts the language back, as Escape does.
  await dismiss(director);
});
