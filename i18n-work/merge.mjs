#!/usr/bin/env node
/**
 * Merges i18n-work/out/<code>/part-*.json into docs/i18n/changelog/<code>.json,
 * in en.json's key order. Reports keys still missing.
 *
 *   node i18n-work/merge.mjs <code>
 */
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const code = process.argv[2];
if (!code) {
  console.error('usage: node i18n-work/merge.mjs <code>');
  process.exit(2);
}
const en = JSON.parse(readFileSync(join(ROOT, 'docs/i18n/changelog/en.json'), 'utf8'));
const dir = join(ROOT, 'i18n-work/out', code);
const all = {};
if (existsSync(dir)) {
  for (const name of readdirSync(dir).filter((n) => n.endsWith('.json')).sort()) {
    Object.assign(all, JSON.parse(readFileSync(join(dir, name), 'utf8')));
  }
}
const merged = {};
const missing = [];
for (const key of Object.keys(en)) {
  if (typeof all[key] === 'string') merged[key] = all[key];
  else missing.push(key);
}
writeFileSync(join(ROOT, 'docs/i18n/changelog', `${code}.json`), `${JSON.stringify(merged, null, 2)}\n`);
console.log(`docs/i18n/changelog/${code}.json: ${Object.keys(merged).length}/${Object.keys(en).length} blocks`);
if (missing.length) console.log(`missing: ${missing.join(', ')}`);
