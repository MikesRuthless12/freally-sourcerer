import { expect, type Locator, type Page } from '@playwright/test';

import type { Director } from './director';

/**
 * The tours' steps (Build 5.9, TASK-031): each one a person's gesture, made by the Director's hand
 * so the film shows where to click. The selectors are the app leg's own (`e2e/app/window.ts`),
 * proven there against the same release app.
 */

/** A menu item by its label: its accessible name carries its shortcut after the label. */
export function menuItem(page: Page, label: string): Locator {
  const named = new RegExp(`^${label.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(\\s|$)`);
  return page
    .getByRole('menuitem', { name: named })
    .or(page.getByRole('menuitemcheckbox', { name: named }))
    .or(page.getByRole('menuitemradio', { name: named }));
}

/** A menu command, as a person picks it: the menu, any submenus, then the item. */
export async function pick(page: Page, director: Director, menu: string, ...path: string[]): Promise<void> {
  await director.click(
    page.getByRole('navigation', { name: 'Main menu' }).getByRole('button', { name: menu, exact: true }),
  );
  let parent: Locator | null = null;
  for (const [i, label] of path.entries()) {
    const item = menuItem(page, label).last();
    // ⚠ Into a submenu across its parent's row first, then to the item, each straight: the
    // bowed glide from the parent to an item below cut the parent menu's next row, which closed
    // the submenu under the hand (2026-11-17: the Index Health tour pressed nothing).
    if (parent) {
      const from = await parent.boundingBox();
      const to = await item.boundingBox();
      if (from && to) await director.moveTo({ x: to.x + 12, y: from.y + from.height / 2 }, undefined, { straight: true });
      await director.moveTo(item, undefined, { straight: true });
    }
    if (i < path.length - 1) {
      await director.point(item, 450);
      parent = item;
    } else await director.click(item);
  }
}

/** The search box: pressed, cleared, and the query typed at a person's pace. */
export async function search(page: Page, director: Director, query: string): Promise<void> {
  const box = page.getByTestId('search-input');
  await director.click(box);
  await box.fill('');
  await director.type(query);
  await director.hold(900);
}

/** The first result row whose name holds `name`. */
export const row = (page: Page, name: RegExp): Locator => page.getByRole('option', { name }).first();

/** Options, opened by its shortcut from the search box, at `panel` if one is named. */
export async function options(page: Page, director: Director, panel?: string): Promise<Locator> {
  await director.click(page.getByTestId('search-input'));
  await director.press('Control+Comma', 'Ctrl + ,');
  const dialog = page.getByRole('dialog', { name: 'Options' });
  await expect(dialog).toBeVisible();
  if (panel) await director.click(dialog.getByRole('navigation').getByRole('button', { name: panel, exact: true }));
  await director.hold(700);
  return dialog;
}

/** Closes whatever is open on top, as a person would: Escape. */
export async function dismiss(director: Director): Promise<void> {
  await director.press('Escape', 'Esc');
  await director.hold(500);
}

/** The app's own bridge, as the page calls it (the shipped build: no test door). */
export async function bridge<T>(page: Page, cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  return page.evaluate(
    ([c, a]) =>
      (window as unknown as { __TAURI_INTERNALS__: { invoke: (c: string, a: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__.invoke(
        c as string,
        a
      ),
    [cmd, args] as const
  ) as Promise<T>;
}

/**
 * Build 9's clip: a folder of invoices, indexed as a person's is; `arrive` puts another one in
 * it and scans the folder again (the showcase's app is not elevated, so on Windows it has no live
 * journal and finds new files by a scan: Live-To-Do record 45). Emptied and out of the index
 * again after, as the twins are. No `srcfx` in a name: no other tour finds them.
 */
export async function withInbox(
  page: Page,
  body: (arrive: (name: string) => Promise<void>) => Promise<void>
): Promise<void> {
  const { mkdirSync, rmSync, writeFileSync } = await import('node:fs');
  const { join } = await import('node:path');
  const { tmpdir } = await import('node:os');
  const tree = join(tmpdir(), 'sourcerer-showcase-inbox');
  const id = 'sourcerer-showcase-inbox';
  rmSync(tree, { recursive: true, force: true });
  mkdirSync(join(tree, 'invoices'), { recursive: true });
  writeFileSync(join(tree, 'invoices', 'invoice-2026-03.pdf'), 'March');
  const files = async () => (await bridge<{ files_total: number }>(page, 'index_state')).files_total;
  const before = await files();
  try {
    await bridge(page, 'folders_add', {
      folder: { id, path: tree, monitor_changes: true, buffer_kb: 0, rescan_on_full_buffer: true, rescan_schedule: { kind: 'never' } },
    });
    await expect.poll(files, { timeout: 30_000 }).toBeGreaterThanOrEqual(before + 1);
    await body(async (name) => {
      writeFileSync(join(tree, 'invoices', name), name);
      await bridge(page, 'folders_rescan', { id });
    });
  } finally {
    rmSync(join(tree, 'invoices'), { recursive: true, force: true });
    await bridge(page, 'folders_rescan', { id }).catch(() => undefined);
    await expect.poll(files, { timeout: 30_000 }).toBeLessThanOrEqual(before + 1).catch(() => undefined);
    await bridge(page, 'folders_remove', { id }).catch(() => undefined);
    rmSync(tree, { recursive: true, force: true });
  }
}

/**
 * Build 7's clips: two copies of a picture under other names in other folders, and a third the
 * same size apart past its first 64 KiB, indexed for `body` and out of the index again after it,
 * as the app leg's `content-dupes` spec does. No `srcfx` in a name: no other tour finds them.
 */
export async function withTwins(page: Page, body: () => Promise<void>): Promise<void> {
  const { mkdirSync, rmSync, utimesSync, writeFileSync } = await import('node:fs');
  const { join } = await import('node:path');
  const { tmpdir } = await import('node:os');
  const tree = join(tmpdir(), 'sourcerer-showcase-twins');
  const id = 'sourcerer-showcase-twins';
  const photo = Buffer.from(Array.from({ length: 150_000 }, (_, i) => i % 241));
  const apart = Buffer.from(photo);
  apart[apart.length - 1] ^= 1;
  rmSync(tree, { recursive: true, force: true });
  mkdirSync(join(tree, 'photos'), { recursive: true });
  mkdirSync(join(tree, 'backup'), { recursive: true });
  writeFileSync(join(tree, 'photos', 'twinpic-holiday.jpg'), photo);
  writeFileSync(join(tree, 'backup', 'twinpic-IMG_0042 (copy).jpg'), photo);
  utimesSync(join(tree, 'backup', 'twinpic-IMG_0042 (copy).jpg'), new Date('2024-01-01'), new Date('2024-01-01'));
  writeFileSync(join(tree, 'photos', 'twinpic-edited.jpg'), apart);
  const files = async () => (await bridge<{ files_total: number }>(page, 'index_state')).files_total;
  const before = await files();
  try {
    await bridge(page, 'folders_add', {
      folder: { id, path: tree, monitor_changes: true, buffer_kb: 0, rescan_on_full_buffer: true, rescan_schedule: { kind: 'never' } },
    });
    await expect.poll(files, { timeout: 30_000 }).toBeGreaterThanOrEqual(before + 3);
    await body();
  } finally {
    rmSync(join(tree, 'photos'), { recursive: true, force: true });
    rmSync(join(tree, 'backup'), { recursive: true, force: true });
    await bridge(page, 'folders_rescan', { id }).catch(() => undefined);
    await expect.poll(files, { timeout: 30_000 }).toBeLessThanOrEqual(before + 1).catch(() => undefined);
    await bridge(page, 'folders_remove', { id }).catch(() => undefined);
    rmSync(tree, { recursive: true, force: true });
  }
}
