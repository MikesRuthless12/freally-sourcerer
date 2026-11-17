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
  for (const [i, label] of path.entries()) {
    const item = menuItem(page, label).last();
    if (i < path.length - 1) await director.point(item, 450);
    else await director.click(item);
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
