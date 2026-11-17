#!/usr/bin/env node
/**
 * ⛔ **Contrast AA, in both themes** (Build 5.9, TASK-030; the Freally UI kit's rule: *"every pair
 * is measured: text at 4.5:1 or more, graphics at 3:1 or more"*). Every pair the app draws in is
 * worked out from the tokens themselves, each theme resolved as the page resolves it: the Freally UI
 * kit (`src/ui-kit/theme.css`), then this app's own tokens on it (`src/theme/`), dark on `:root`
 * and light under `:root[data-theme='light']`.
 *
 *   node scripts/check-contrast.mjs
 *
 * ⚠ Read as text, never through a browser: a test page in jsdom applies no theme selector. Every
 * pair names what it is drawn in, so a failure says where to look.
 */

import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SHEETS = ['src/ui-kit/theme.css', 'src/theme/tokens.shared.css', 'src/theme/tokens.dark.css', 'src/theme/tokens.light.css'];
const DARK = [':root', ":root, :root[data-theme='dark']"];
const LIGHT = ":root[data-theme='light']";

/** Every block of a stylesheet: its selector and its custom properties. */
function blocks(css) {
  return [...css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selector, body]) => ({
    selector: selector.replace(/\s+/g, ' ').replaceAll('"', "'").trim(),
    tokens: [...body.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)].map(([, name, value]) => [name, value.trim()]),
  }));
}

/** Every token one theme declares: dark under light. */
export function theme(which, root = ROOT) {
  const all = SHEETS.flatMap((sheet) => blocks(readFileSync(join(root, sheet), 'utf8')));
  const pick = (test) => all.filter((b) => test(b.selector)).flatMap((b) => b.tokens);
  const dark = pick((s) => DARK.includes(s));
  return new Map(which === 'dark' ? dark : [...dark, ...pick((s) => s === LIGHT)]);
}

/** A token's colour, following `var()` to a hex value. */
export function colour(tokens, name) {
  let value = tokens.get(name);
  for (let hops = 0; value && hops < 8; hops += 1) {
    const alias = /^var\((--[\w-]+)\)$/.exec(value);
    if (!alias) break;
    value = tokens.get(alias[1]);
  }
  if (!value || !/^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(value)) throw new Error(`${name} is not a colour: ${value}`);
  return value;
}

function luminance(hex) {
  const full = hex.length === 4 ? hex.replace(/[0-9a-f]/gi, '$&$&') : hex;
  const [r, g, b] = [1, 3, 5].map((at) => {
    const c = parseInt(full.slice(at, at + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** The WCAG contrast ratio of two hex colours. */
export const contrast = (a, b) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

const GROUNDS = ['--bg-canvas', '--bg-surface', '--bg-surface-2', '--color-well', '--color-menu-bg'];
const WORDS = ['--text-primary', '--text-secondary', '--accent-cyan', '--success', '--warning', '--danger', '--lens-filename', '--lens-content', '--lens-similarity'];

/** Every pair the app draws in: `[ink, ground, ratio, where]`. */
export const PAIRS = [
  ...WORDS.flatMap((fg) => GROUNDS.map((bg) => [fg, bg, 4.5, 'words'])),
  ...GROUNDS.map((bg) => ['--lens-audio', bg, 3, "the audio lens's mark"]),
  ...GROUNDS.map((bg) => ['--color-ctl-line', bg, 3, "a control's edge"]),
  ...GROUNDS.slice(0, 3).map((bg) => ['--color-focus', bg, 3, 'the focus ring']),
  ...['--accent-cyan', '--warning', '--danger'].map((fill) => ['--bg-canvas', fill, 4.5, "a fill under the ground's ink"]),
  ['--text-primary', '--color-menu-hover', 4.5, 'a menu row under the pointer'],
  ['--color-display-ink', '--color-display-bg', 7, "a display's figures"],
  ['--color-display-label', '--color-display-bg', 4.5, "a display's labels"],
  ['--color-tip-ink', '--color-tip-bg', 4.5, 'a tooltip'],
  ['--switch-word-on', '--switch-lit', 4.5, "the switch's On"],
  ['--switch-word-off', '--switch-unlit', 4.5, "the switch's Off"],
];

/** Every pair below its ratio, in both themes, as sentences. */
export function measure(root = ROOT, pairs = PAIRS) {
  const out = [];
  for (const which of ['dark', 'light']) {
    const tokens = theme(which, root);
    for (const [fg, bg, ratio, where] of pairs) {
      const got = contrast(colour(tokens, fg), colour(tokens, bg));
      if (got < ratio) out.push(`${which}: ${fg} on ${bg} (${where}) is ${got.toFixed(2)}:1, under ${ratio}:1`);
    }
  }
  return out;
}

if (argv[1] && resolve(argv[1]) === fileURLToPath(import.meta.url)) {
  const low = measure();
  if (low.length > 0) {
    console.error(`check-contrast: ${low.length} pair(s) under AA:\n  · ${low.join('\n  · ')}`);
    exit(1);
  }
  console.log(`check-contrast: ${PAIRS.length} pairs in each of 2 themes, every one AA or better`);
}
