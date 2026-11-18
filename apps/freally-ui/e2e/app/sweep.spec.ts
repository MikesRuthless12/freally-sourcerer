import type { Locator, Page, TestInfo } from "@playwright/test";

import { expect, invoke, openOptions, test } from "./window";

/**
 * ⛔ **The sweep** (*THE RC MARK*, *The sweep and the guard*; TASK-031C): every
 * control of every Options panel that keeps a setting, worked on the release
 * app. Each checkbox both ways, each list through every choice, each number to
 * its ends, each text and colour field changed; each change applied and read
 * back from the backend itself (`settings_get`, `history_get`,
 * `excludes_get`), then put back and read back again, so nothing is left
 * changed. A change that never reaches the backend fails, naming the control.
 *
 * Runs in the `last` project: a failure part way could leave a setting changed.
 * The panels with their own specs are not swept here: Keyboard (keyboard), the
 * Volumes, Folders, File Lists' own, Custom Commands, Custom, both Network
 * panels and Backup (theirs), About (help-about).
 */

/** Never changed by the sweep, each with why. */
const NOT_SWEPT: Record<string, string> = {
  "ix-db-loc": "moves the index's database",
  "ld-loc": "moves where the app writes its logs"
};

/** Values for text fields that take a shape (the rest take a plain word). */
const TEXT: Record<string, string> = {
  "lc-thou": "'",
  "lc-dec": ",",
  "lc-date-custom": "yyyy-MM-dd",
  "ex-include-only": "*.srcfx-sweep",
  "ex-exclude": "*.srcfx-sweep",
  "hm-endpoint-url": "https://127.0.0.1:7437"
};

/** Left out of every comparison: what the app keeps on its own while the sweep works. */
const OWN = /^settings\.(recent_searches|window_state|window)(\.|$)/;

const CONTROLS =
  // an on/off row is the hardware set's switch since Build 5.9 (TASK-029): worked as a checkbox was
  "[role=switch], input[type=checkbox], input[type=number], input[type=text], input[type=color], input:not([type]), select, textarea";

type Backend = Record<string, unknown>;

async function backend(page: Page): Promise<Backend> {
  const [settings, history, excludes] = await Promise.all([
    invoke<unknown>(page, "settings_get"),
    invoke<unknown>(page, "history_get"),
    invoke<unknown>(page, "excludes_get")
  ]);
  return { settings, history, excludes };
}

/** An empty text field and a setting never given are the same: nothing. */
const nothing = (v: unknown) => v === null || v === undefined || v === "";

/** Every path where `a` and `b` differ, as `settings.theme`. */
function differ(a: unknown, b: unknown, path = ""): string[] {
  if (Object.is(a, b) || (nothing(a) && nothing(b))) return [];
  if (a && b && typeof a === "object" && typeof b === "object" && Array.isArray(a) === Array.isArray(b)) {
    const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
    return [...keys].flatMap((k) =>
      differ((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k], path ? `${path}.${k}` : k)
    );
  }
  return [path];
}
const changed = (a: Backend, b: Backend) => differ(a, b).filter((p) => !OWN.test(p));

/** The value at a path `differ` names. */
const valueAt = (o: unknown, path: string): unknown =>
  path.split(".").reduce<unknown>((v, k) => (v && typeof v === "object" ? (v as Record<string, unknown>)[k] : undefined), o);

/** Apply, by its place in the bar: its name is in the language the sweep may have chosen. */
const applyButton = (options: Locator) => options.locator("div.bar > button").last();

/**
 * Apply, once the change shows: the button enables on the app's next paint,
 * not the instant a control changes (found on the sweep's second run: a check
 * made at once saw it still disabled, so nothing was saved). A change that
 * never enables it was never taken, and fails here.
 */
async function apply(options: Locator): Promise<void> {
  const button = applyButton(options);
  await expect(button, "Apply enables: the change was taken").toBeEnabled({ timeout: 5_000 });
  const began = Date.now();
  await button.click();
  // Saved once the panel is no longer busy (it is inert while saving): a
  // disabled Apply alone also means "still saving" (the sweep's third run).
  await expect(options.locator("main.pane")).toHaveAttribute("aria-busy", "false", { timeout: 60_000 });
  await expect(button).toBeDisabled();
  const took = Date.now() - began;
  if (took > 2_000) slowApplies.push(`${took} ms`);
}

/** Applies that took over two seconds, said in each panel's annotations. */
const slowApplies: string[] = [];

interface Swept {
  worked: number;
  skipped: string[];
}

/** Works every control in the panel open now; returns what it worked and what it could not. */
async function sweep(page: Page, options: Locator, panel: string): Promise<Swept> {
  const pane = options.locator("main.pane");
  const out: Swept = { worked: 0, skipped: [] };
  const count = await pane.locator(CONTROLS).count();
  for (let i = 0; i < count; i++) {
    const at = pane.locator(CONTROLS).nth(i);
    const id = (await at.getAttribute("id")) ?? `${panel}#${i}`;
    if (id in NOT_SWEPT) {
      out.skipped.push(`${id}: ${NOT_SWEPT[id]}`);
      continue;
    }
    if (!(await at.isVisible()) || !(await at.isEnabled())) {
      out.skipped.push(`${id}: not enabled while the panel stands as it is`);
      continue;
    }
    // A handle of its own, so a control a change shows or hides never shifts it.
    await at.evaluate((el, key) => el.setAttribute("data-sweep", key), id);
    const control = pane.locator(`[data-sweep="${id}"]`);
    const kind = await control.evaluate((el) =>
      el.getAttribute("role") === "switch"
        ? "checkbox"
        : el.tagName === "SELECT"
          ? "select"
          : el.tagName === "TEXTAREA"
            ? "text"
            : (el as HTMLInputElement).type || "text"
    );
    const before = await backend(page);
    /** The paths the first change reached. */
    let touched: string[] = [];
    const reached = async (what: string) => {
      await apply(options);
      const now = changed(before, await backend(page));
      if (!touched.length) touched = now;
      expect(now, `${panel} › ${id} ${what}: reached the backend`).not.toEqual([]);
    };
    const original =
      kind === "checkbox" ? String(await control.isChecked()) : await control.inputValue();
    /** Back to where it stood, whatever happened: never a language or a setting left changed. */
    const restore = async () => {
      if (kind === "checkbox") {
        if (String(await control.isChecked()) !== original) await control.click();
      } else if (kind === "select") await control.selectOption(original);
      else if (kind === "color" && touched.length && touched.every((p) => nothing(valueAt(before, p))))
        // An unset colour shows as black; its row's Default sets it unset again.
        await control.locator("xpath=following-sibling::button[1]").click();
      else await control.fill(original);
    };

    try {
      if (kind === "checkbox") {
        await control.click();
        await reached("switched");
      } else if (kind === "select") {
        const values = await control.locator("option").evaluateAll((os) => os.map((o) => (o as HTMLOptionElement).value));
        for (const value of values.filter((v) => v !== original)) {
          await control.selectOption(value);
          await reached(`set to ${value}`);
          if (id === "lc-locale") {
            const rtl = ["ar", "he", "fa", "ur"].includes(value.split("-")[0]!);
            await expect(page.locator("html")).toHaveAttribute("dir", rtl ? "rtl" : "ltr");
          }
        }
      } else if (kind === "number") {
        const [min, max] = [await control.getAttribute("min"), await control.getAttribute("max")];
        const ends = [max ?? String(Number(original) + 1), min].filter((v): v is string => v !== null && v !== original);
        for (const end of [...new Set(ends)]) {
          await control.fill(end);
          await reached(`set to ${end}`);
        }
      } else if (kind === "color") {
        await control.fill(original === "#13a37b" ? "#7b13a3" : "#13a37b");
        await reached("given another colour");
      } else {
        await control.fill(TEXT[id] ?? "srcfx-sweep");
        await reached("written in");
      }
    } finally {
      await restore().catch(() => undefined);
      await apply(options).catch(() => undefined);
    }
    // A setting never given that now holds the value the panel showed for it
    // is the same setting (a colour aside: its black is not its default).
    const left = changed(before, await backend(page)).filter(
      (p) => kind === "color" || !nothing(valueAt(before, p))
    );
    expect(left, `${panel} › ${id}: put back as it was`).toEqual([]);
    out.worked++;
  }
  return out;
}

/** One panel, by its label in the tree, swept whole; the dialog closed after. */
async function panel(page: Page, label: string, testInfo: TestInfo): Promise<void> {
  await openOptions(page, label);
  // Found by the place it holds, not its title: the Locale sweep reads every language.
  const options = page.getByRole("dialog").filter({ has: page.locator("main.pane") });
  slowApplies.length = 0;
  const done = await sweep(page, options, label);
  testInfo.annotations.push({ type: "swept", description: `${done.worked} controls` });
  if (slowApplies.length) testInfo.annotations.push({ type: "slow Apply", description: slowApplies.join(", ") });
  for (const why of done.skipped) testInfo.annotations.push({ type: "not swept", description: why });
  expect(done.worked, `${label}: the sweep found its controls`).toBeGreaterThan(0);
  await options.locator("div.bar > button").nth(2).click(); // Cancel
  await expect(options).toBeHidden();
}

// Each title written out: the coverage check reads tags from the source.
test("Options › UI swept @options-ui", ({ window }, i) => panel(window, "UI", i));
test("Options › Home swept @options-home", ({ window }, i) => panel(window, "Home", i));
test("Options › Search swept @options-search", ({ window }, i) => panel(window, "Search", i));
test("Options › Results swept @options-results", ({ window }, i) => panel(window, "Results", i));
test("Options › View swept @options-view", ({ window }, i) => panel(window, "View", i));
test("Options › Context Menu swept @options-context-menu", ({ window }, i) => panel(window, "Context Menu", i));
test("Options › Fonts & Colors swept @options-fonts-colors", ({ window }, i) => {
  // Every installed font family, each applied and read back: hundreds of them since the panel
  // lists the system's own (TASK-031C). 1.5 min on a quiet machine, past 2 beside another
  // session's build (2026-11-18): three times the usual time.
  test.slow();
  return panel(window, "Fonts & Colors", i);
});
test("Options › History swept @options-history", ({ window }, i) => panel(window, "History", i));
test("Options › Indexes swept @options-indexes", ({ window }, i) => panel(window, "(top-level)", i));
test("Options › Exclude swept @options-exclude", ({ window }, i) => panel(window, "Exclude", i));
test("Options › Lenses › Filename swept @options-lens-filename", ({ window }, i) => panel(window, "Filename", i));
test("Options › Lenses › Content swept @options-lens-content", ({ window }, i) => panel(window, "Content", i));
test("Options › Lenses › Audio swept @options-lens-audio", ({ window }, i) => panel(window, "Audio", i));
test("Options › Lenses › Properties swept @options-lens-properties", ({ window }, i) => panel(window, "Properties", i));
test("Options › Lenses › Similarity swept @options-lens-similarity", ({ window }, i) => panel(window, "Similarity", i));
test("Options › Privacy & Updates swept @options-privacy", ({ window }, i) => panel(window, "Privacy & Updates", i));
test("Options › Logs & Debug swept @options-logs", ({ window }, i) => panel(window, "Logs & Debug", i));
test("Options › Locale swept @options-locale", ({ window }, i) => panel(window, "Locale", i));

test("Options: Apply, then Cancel, keeps what was applied; Escape is Cancel @options-apply-cancel", async ({
  window: page
}) => {
  const theme = async () => (await invoke<{ theme: string }>(page, "settings_get")).theme;
  const was = await theme();
  const other = was === "dark" ? "light" : "dark";
  let options = await openOptions(page, "UI");
  await options.locator("#ui-theme").selectOption(other);
  await apply(options);
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
  // Kept on disk, and in the app: Options shows it again, as the app runs it.
  expect(await theme()).toBe(other);
  options = await openOptions(page, "UI");
  await expect(options.locator("#ui-theme")).toHaveValue(other);
  await options.locator("#ui-theme").selectOption(was);
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden();
  expect(await theme()).toBe(was);

  // Escape is Cancel: a choice not applied is undone, on screen too.
  const shown = await page.locator("html").getAttribute("data-theme");
  options = await openOptions(page, "UI");
  await options.locator("#ui-theme").selectOption(other);
  await page.keyboard.press("Escape");
  await expect(options).toBeHidden();
  await expect(page.locator("html")).toHaveAttribute("data-theme", shown!);
  expect(await theme()).toBe(was);
  options = await openOptions(page, "UI");
  await expect(options.locator("#ui-theme")).toHaveValue(was);
  await page.keyboard.press("Escape");
  await expect(options).toBeHidden();
});
