#!/usr/bin/env node
/**
 * Splits docs/i18n/changelog/en.json into parts of about 8,000 characters:
 * i18n-work/in/part-01.json, part-02.json, … — same keys, same order.
 *
 *   node i18n-work/split.mjs
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const en = JSON.parse(readFileSync(join(ROOT, 'docs/i18n/changelog/en.json'), 'utf8'));
const dir = join(ROOT, 'i18n-work/in');
mkdirSync(dir, { recursive: true });
const parts = [];
let current = {};
let size = 0;
for (const [key, value] of Object.entries(en)) {
  if (size > 0 && size + value.length > 8000) {
    parts.push(current);
    current = {};
    size = 0;
  }
  current[key] = value;
  size += value.length;
}
if (size > 0) parts.push(current);
parts.forEach((part, i) => {
  const name = `part-${String(i + 1).padStart(2, '0')}.json`;
  writeFileSync(join(dir, name), `${JSON.stringify(part, null, 2)}\n`);
});
console.log(`${parts.length} parts in i18n-work/in/`);
