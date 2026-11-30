#!/usr/bin/env node
/**
 * ⛔ **The contact is freallyproducts@gmail.com, everywhere** (the owner,
 * 2026-10-06: *"put to contact "freallyproducts@gmail.com" for the actual email
 * for the EULA and bug reports, etc."*, *"across all my apps"*, *"and my docs
 * site"*). Every author field, the licence's contact, the packaging manifests'
 * maintainers, the README and the docs site: never a personal address.
 *
 * This fails the run when a tracked file names any other email address. What
 * it lets through, and nothing else:
 *
 *  - the contact itself;
 *  - an address at a reserved example domain (`example.com`, `.org`, `.net`,
 *    RFC 2606), which is nobody's: the tests and the docs use `ada@example.com`;
 *  - `noreply@anthropic.com`, the co-author trailer's sender (`Co-Authored-By:
 *    Claude <noreply@anthropic.com>`), which nobody reads. Since 2026-11-30 the
 *    planning docs are tracked (the owner: every doc on GitHub), and the roadmap
 *    quotes that trailer.
 *
 * ⚠ Not an address: a file name (`128x128@2x.png`) or a package at a version
 * (`playwright@1.49.1`, `checkout@v4`). An address ends in letters.
 *
 * ⚠ Not read: a lockfile (`Cargo.lock`, `pnpm-lock.yaml`, `package-lock.json`).
 * It is written by the package manager in its packages' own words (one carries
 * a package's deprecation notice with its author's address), and editing it
 * breaks `--frozen-lockfile`. Nor is a skill under `.claude/skills/` (tracked
 * since 2026-11-30): another author's work, copied whole, in its own words.
 *
 * Usage: node scripts/check-contact.mjs [file …]
 *   with no file, every file git tracks; with files, those (the gate's test).
 */

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';

const TOOL = 'check-contact';

/** The fleet's one contact address. */
export const CONTACT = 'freallyproducts@gmail.com';

/** A name, an at sign, a host whose last label is letters only (so a package at a version is not one). */
const ADDRESS = /[A-Za-z0-9._%+-]+@(?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,}/g;
/** A reserved example domain (RFC 2606), or a host under one. */
const EXAMPLE = /@(?:[A-Za-z0-9-]+\.)*example\.(?:com|org|net)$/i;
/** Senders nobody reads: the co-author trailer's. */
const NOBODY = new Set(['noreply@anthropic.com']);
/** A picture's name at a density (`icon@2x.png`), which only looks like one. */
const PICTURE = /\.(?:png|jpe?g|gif|webp|svg|ico|icns|bmp|avif)$/i;

/** Whether `path` is a package manager's lockfile: its packages' words, never this product's. */
export const isLockfile = (path) => /(?:^|[\\/])(?:Cargo\.lock|pnpm-lock\.yaml|package-lock\.json)$/.test(path);

/** Whether `path` is in a skill copied under `.claude/skills/`: another author's words. */
export const isSkill = (path) => /(?:^|[\\/])\.claude[\\/]skills[\\/]/.test(path);

/** Every address in `text`, each with the line it is on. */
export function addressesIn(text) {
  const found = [];
  text.split('\n').forEach((line, at) => {
    for (const [address] of line.matchAll(ADDRESS))
      if (!PICTURE.test(address)) found.push({ address, line: at + 1 });
  });
  return found;
}

/** Every address in `files` (`[path, text]` each) that is not the contact's, as a line to print. */
export function problemsIn(files) {
  const problems = [];
  for (const [path, text] of files)
    for (const { address, line } of addressesIn(text))
      if (address.toLowerCase() !== CONTACT && !EXAMPLE.test(address) && !NOBODY.has(address.toLowerCase()))
        problems.push(`${path}:${line}: ${address} is not ${CONTACT}`);
  return problems;
}

/** A file's text, or null for one that is not text (a picture, a font, an icon). */
function textOf(file) {
  const bytes = readFileSync(file);
  return bytes.subarray(0, 8000).includes(0) ? null : bytes.toString('utf8');
}

if (argv[1] === fileURLToPath(import.meta.url)) {
  const given = argv.slice(2);
  const paths = given.length
    ? given
    : execFileSync('git', ['ls-files', '-z'], { cwd: ROOT, encoding: 'utf8', maxBuffer: 2 ** 26 })
        .split('\0')
        .filter((path) => path && !isLockfile(path) && !isSkill(path))
        .map((path) => join(ROOT, path));
  const files = [];
  for (const file of paths) {
    let text = null;
    try {
      text = textOf(file);
    } catch {
      // Tracked and not on disk: a deletion not yet committed has nothing to read.
    }
    if (text !== null) files.push([relative(ROOT, file).replace(/\\/g, '/'), text]);
  }
  if (files.length === 0) {
    console.error(`${TOOL}: no file was read — the gate is looking in the wrong place`);
    exit(1);
  }
  const problems = problemsIn(files);
  if (problems.length) {
    console.error(`${TOOL}: an address that is not the contact (${problems.length}):`);
    for (const problem of problems) console.error(`  - ${problem}`);
    exit(1);
  }
  console.log(`${TOOL}: ${files.length} files, no address but ${CONTACT}`);
}
