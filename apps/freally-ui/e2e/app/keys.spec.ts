import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, openOptions, test } from "./window";

/**
 * ⛔ Every rendered key is one width, and its words fit in it in every language (Build 5.9,
 * TASK-028; the owner, 2026-10-06: "ensure that all button widths are wide enough to carry all
 * translations and that they are all the same width for every single button"; the Freally UI
 * kit's `--hard-key-w`).
 *
 * The keys' words are read from the app's own sources: every `<HardButton …>{t("id")}</HardButton>`
 * in `src/components`, each id's message in all 18 `locales/*\/freally.ftl`. Each is then set, one
 * after another, into a real key on the real window (Options' OK), so the measure is the release
 * build's own stylesheet and font: a label wider than the key's face is named, with its language.
 */

function svelteFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return svelteFiles(path);
    return entry.name.endsWith(".svelte") ? [path] : [];
  });
}

/** The message id of every key's words. */
const KEY_IDS = [
  ...new Set(
    svelteFiles("src/components").flatMap((file) =>
      [...readFileSync(file, "utf8").matchAll(/<HardButton\b(?:[^>{]|\{[^}]*\})*>\s*\{t\("([\w-]+)"\)\}\s*<\/HardButton>/g)].map((m) => m[1]!)
    )
  )
].sort();

/** Each language's words for each key. */
const WORDS = readdirSync("../../locales").map((code) => {
  const ftl = readFileSync(join("../../locales", code, "freally.ftl"), "utf8");
  const message = (id: string) => new RegExp(`^${id} = (.+)$`, "m").exec(ftl)?.[1]?.trim() ?? "";
  return { code, words: KEY_IDS.map((id) => ({ id, text: message(id) })) };
});

test("every key is one width, and its words fit in it in all 18 languages @keys", async ({ window: page }) => {
  expect(KEY_IDS.length, "the keys' words were found in the components").toBeGreaterThan(3);
  expect(WORDS).toHaveLength(18);
  for (const { code, words } of WORDS) for (const { id, text } of words) expect(text, `${code}: ${id}`).not.toBe("");

  const options = await openOptions(page);
  try {
    const key = options.locator(".freally-hard-button").first();
    await expect(key).toBeVisible();
    const { width, all } = await options.evaluate((root) => ({
      width: getComputedStyle(document.documentElement).getPropertyValue("--hard-key-w").trim(),
      all: [...root.querySelectorAll<HTMLElement>(".freally-hard-button")].map((k) => k.getBoundingClientRect().width)
    }));
    expect(width).toBe("260px");
    for (const w of all) expect(Math.round(w)).toBe(260);

    const overflow = await key.evaluate((button, languages) => {
      const label = button.querySelector<HTMLElement>(".freally-hard-button-label")!;
      const before = label.textContent;
      const out: string[] = [];
      for (const { code, words } of languages)
        for (const { id, text } of words) {
          label.textContent = text;
          if (label.scrollWidth > label.clientWidth + 0.5) out.push(`${code} ${id}: "${text}" ${label.scrollWidth} > ${label.clientWidth}`);
        }
      label.textContent = before;
      return out;
    }, WORDS);
    expect(overflow).toEqual([]);
  } finally {
    await page.keyboard.press("Escape");
  }
});
