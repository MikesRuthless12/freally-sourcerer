// A small reader of the app's tokens, for the token tests (`theme.test.ts`, `finish.test.ts`).
//
// ⛔ It reads the stylesheets as text, never through a browser: jsdom does not apply
// `:root[data-theme='light']` to a computed style, so a rendered document gives the dark value in
// both themes. ⚠ Not a CSS parser: it handles the shapes the token files use.

import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export const SRC = resolve("src");
export const KIT_CSS = readFileSync(join(SRC, "ui-kit", "theme.css"), "utf8");
export const OWN_FILES = ["tokens.shared.css", "tokens.dark.css", "tokens.light.css"];
export const OWN = OWN_FILES.map((file) => readFileSync(join(SRC, "theme", file), "utf8"));
export const APP_CSS = readFileSync(join(SRC, "app.css"), "utf8");

export const DARK = [":root", ":root, :root[data-theme='dark']"];
export const LIGHT = ":root[data-theme='light']";

export const uncommented = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, "");

/** Every block of a stylesheet: its selector (spaces and quotes made one way) and its tokens. */
export function blocks(css: string): { selector: string; tokens: Map<string, string> }[] {
  return [...uncommented(css).matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selector, body]) => ({
    selector: selector.replace(/\s+/g, " ").replaceAll('"', "'").trim(),
    tokens: new Map([...body.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)].map(([, name, value]) => [name, value.trim()]))
  }));
}

/** Every token one theme declares: the kit's and Sourcerer's, dark under light. */
export function theme(which: "dark" | "light"): Map<string, string> {
  const all = [KIT_CSS, ...OWN].flatMap(blocks);
  const pick = (test: (selector: string) => boolean) =>
    all.filter((block) => test(block.selector)).flatMap((block) => [...block.tokens]);
  const dark = pick((selector) => DARK.includes(selector));
  return new Map(which === "dark" ? dark : [...dark, ...pick((selector) => selector === LIGHT)]);
}

/** A token's colour in a theme, following `var()` to a hex value. */
export function colour(tokens: Map<string, string>, name: string): string {
  let value = tokens.get(name);
  for (let hops = 0; value && hops < 8; hops++) {
    const alias = /^var\((--[\w-]+)\)$/.exec(value);
    if (!alias) break;
    value = tokens.get(alias[1]);
  }
  if (!value || !/^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(value)) throw new Error(`${name} is not a colour: ${value}`);
  return value;
}

function luminance(hex: string): number {
  const full = hex.length === 4 ? hex.replace(/[0-9a-f]/gi, "$&$&") : hex;
  const [r, g, b] = [1, 3, 5].map((at) => {
    const c = parseInt(full.slice(at, at + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** The WCAG contrast ratio of two hex colours. */
export const contrast = (a: string, b: string) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

/** Every file of the app's own code under `dir`, never a synced kit's and never the token files. */
export function ownFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory())
      return /^(ui-kit|plot-kit|cursor-kit|eula-kit|intro-kit|theme)$/.test(entry.name) ? [] : ownFiles(path);
    return /\.(svelte|css|ts|html)$/.test(entry.name) ? [path] : [];
  });
}

/** Every pair below its ratio in one theme, as sentences: `[fg, bg, ratio]`. */
export function lowPairs(which: "dark" | "light", pairs: [string, string, number][]): string[] {
  const tokens = theme(which);
  return pairs.flatMap(([fg, bg, ratio]) => {
    const got = contrast(colour(tokens, fg), colour(tokens, bg));
    return got < ratio ? [`${fg} on ${bg}: ${got.toFixed(2)} < ${ratio}`] : [];
  });
}
