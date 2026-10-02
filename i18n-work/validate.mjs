#!/usr/bin/env node
/**
 * Checks one language's translation of the docs site against the English.
 *
 *   node i18n-work/validate.mjs <code>
 *
 * - docs/i18n/changelog/<code>.json against docs/i18n/changelog/en.json
 *   (Markdown blocks): the same keys in the same order, every value a
 *   non-empty string, the same code spans (`…`) exactly, the same link
 *   targets, the same number of `**`, and no mojibake.
 * - docs/i18n/<code>.json against docs/i18n/en.json (plain text, when it
 *   exists): the same keys, the same {{placeholders}}, no mojibake.
 *
 * Values identical to the English are listed as WARNINGS: each one must be
 * genuinely untranslatable (a product name, a version and nothing else) —
 * translate everything else.
 */
import { existsSync, readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const code = process.argv[2];
if (!code) {
  console.error('usage: node i18n-work/validate.mjs <code>');
  process.exit(2);
}
const MOJIBAKE = /[ÂÃ][\u0080-¿]|�/;
const errors = [];
const warnings = [];
const read = (p) => JSON.parse(readFileSync(p, 'utf8'));

// ── the changelog ──
const clEnPath = join(ROOT, 'docs/i18n/changelog/en.json');
const clPath = join(ROOT, `docs/i18n/changelog/${code}.json`);
if (existsSync(clPath)) {
  const en = read(clEnPath);
  const tr = read(clPath);
  const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
  const targets = (s) => [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
  const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
  const enKeys = Object.keys(en);
  const trKeys = Object.keys(tr);
  if (JSON.stringify(enKeys) !== JSON.stringify(trKeys)) {
    const missing = enKeys.filter((k) => !(k in tr));
    const extra = trKeys.filter((k) => !(k in en));
    if (missing.length) errors.push(`changelog: ${missing.length} key(s) missing, e.g. ${missing.slice(0, 5).join(', ')}`);
    if (extra.length) errors.push(`changelog: ${extra.length} key(s) not in en.json, e.g. ${extra.slice(0, 5).join(', ')}`);
    if (!missing.length && !extra.length) errors.push('changelog: the keys are not in en.json\'s order');
  }
  for (const [key, english] of Object.entries(en)) {
    const text = tr[key];
    if (typeof text !== 'string' || text.trim() === '') {
      if (key in tr) errors.push(`changelog ${key}: empty`);
      continue;
    }
    if (text === english) warnings.push(`changelog ${key}: identical to English: ${english.slice(0, 80)}`);
    if (JSON.stringify(spans(text)) !== JSON.stringify(spans(english)))
      errors.push(`changelog ${key}: code spans differ — English has ${JSON.stringify(spans(english))}, yours ${JSON.stringify(spans(text))}`);
    if (JSON.stringify(targets(text)) !== JSON.stringify(targets(english)))
      errors.push(`changelog ${key}: link targets differ`);
    if (bolds(text) !== bolds(english)) errors.push(`changelog ${key}: ${bolds(english)} "**" in English, ${bolds(text)} in yours`);
    if (MOJIBAKE.test(text)) errors.push(`changelog ${key}: mojibake`);
  }
  console.log(`changelog: ${trKeys.length}/${enKeys.length} blocks`);
} else {
  console.log(`changelog: docs/i18n/changelog/${code}.json does not exist yet`);
}

// ── the pages ──
const uiEnPath = join(ROOT, 'docs/i18n/en.json');
const uiPath = join(ROOT, `docs/i18n/${code}.json`);
if (existsSync(uiPath) && existsSync(uiEnPath)) {
  const en = read(uiEnPath);
  const tr = read(uiPath);
  const ph = (s) => [...s.matchAll(/\{\{(\w+)\}\}/g)].map((m) => m[1]).sort().join(',');
  for (const key of Object.keys(en)) {
    if (!(key in tr)) errors.push(`pages ${key}: missing`);
  }
  for (const key of Object.keys(tr)) {
    if (!(key in en)) errors.push(`pages ${key}: not an English key`);
  }
  for (const [key, english] of Object.entries(en)) {
    const text = tr[key];
    if (typeof text !== 'string') continue;
    if (text.trim() === '') errors.push(`pages ${key}: empty`);
    if (ph(text) !== ph(english)) errors.push(`pages ${key}: placeholders differ`);
    if (MOJIBAKE.test(text)) errors.push(`pages ${key}: mojibake`);
    if (/<[a-z]/i.test(text) && !/<[a-z]/i.test(english)) errors.push(`pages ${key}: contains markup the English does not`);
    if (text === english) warnings.push(`pages ${key}: identical to English: ${english.slice(0, 80)}`);
  }
  console.log(`pages: ${Object.keys(tr).length}/${Object.keys(en).length} strings`);
}

for (const w of warnings) console.log(`WARNING ${w}`);
for (const e of errors) console.log(`ERROR ${e}`);
console.log(errors.length === 0 ? `OK — ${warnings.length} warning(s)` : `${errors.length} error(s)`);
process.exit(errors.length === 0 ? 0 : 1);
