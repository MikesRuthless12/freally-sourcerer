#!/usr/bin/env node
/**
 * ⛔ **The Freally UI kit is synced, never edited** (the owner, 2026-10-06: light and dark on
 * Freally green, *"just like Flipcopy"*, in every app; Build 5.9, TASK-024). `src/ui-kit/` is a
 * copy of `Freally Bugs/ui-kit/kit/`, written by that folder's `sync-kit.mjs`, and this gate
 * refuses:
 *
 *   - a file the manifest lists that is missing or not its bytes (sha256);
 *   - a file in `src/ui-kit/` the manifest does not list;
 *   - a manifest whose version is not the hash of its files;
 *   - on a machine with the kit's source: a source whose files are not its own manifest's
 *     (edited without a sync), or a manifest that is not the source's (the copy is behind).
 *
 *   node scripts/check-ui-kit.mjs
 *
 * The kit ships no gate of its own, so this is Freally Oscillate's `check-ui-kit.mjs` in the
 * shape of this app's other kit gates: self-contained, the web UI's root this script's folder's
 * parent, and the source `FREALLY_UI_KIT_DIR`, else `Freally Bugs/ui-kit/kit` beside any folder
 * above the root.
 */

import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { argv, env, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const KIT = join(ROOT, 'src', 'ui-kit');
const MANIFEST = 'manifest.json';

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

function walk(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...walk(path));
    else out.push(path);
  }
  return out;
}

/** Where the kit's source is, or `null` on a machine without it. */
export function sourceDir() {
  if (env.FREALLY_UI_KIT_DIR) return resolve(env.FREALLY_UI_KIT_DIR);
  for (let at = ROOT; ; at = dirname(at)) {
    const kit = join(at, '..', 'Freally Bugs', 'ui-kit', 'kit');
    if (existsSync(join(kit, MANIFEST))) return resolve(kit);
    if (dirname(at) === at) return null;
  }
}

/** The version a manifest's files hash to (`sync-kit.mjs`'s rule). */
export const versionOf = (files) =>
  sha256(
    Object.entries(files)
      .map(([path, hash]) => `${path} ${hash}`)
      .join('\n'),
  ).slice(0, 12);

/** Everything wrong with the kit in `dir` against its own manifest, as sentences. */
export function problems(dir = KIT) {
  const at = join(dir, MANIFEST);
  if (!existsSync(at)) return [`${relative(ROOT, dir) || dir} has no ${MANIFEST}`];
  const manifest = JSON.parse(readFileSync(at, 'utf8'));
  const out = [];
  for (const [path, hash] of Object.entries(manifest.files)) {
    const file = join(dir, ...path.split('/'));
    if (!existsSync(file)) out.push(`${path} is missing`);
    else if (sha256(readFileSync(file)) !== hash) out.push(`${path} is not the kit's (edited?)`);
  }
  for (const file of walk(dir)) {
    const path = relative(dir, file).split('\\').join('/');
    if (path !== MANIFEST && !(path in manifest.files)) out.push(`${path} is not in the kit`);
  }
  if (versionOf(manifest.files) !== manifest.version)
    out.push(`the manifest's version ${manifest.version} is not the hash of its files`);
  return out;
}

/**
 * Everything that says `kit` is not the kit's `source`. ⛔ The source's files are held to its
 * own manifest first (Oscillate's code review, 2026-10-09): comparing the two manifests alone
 * passed a source edited without a sync, whose manifest still named the old bytes.
 */
export function sourceProblems(source, kit = KIT) {
  const out = problems(source).map((problem) => `the kit's source: ${problem}`);
  const theirs = JSON.parse(readFileSync(join(source, MANIFEST), 'utf8')).version;
  const ours = JSON.parse(readFileSync(join(kit, MANIFEST), 'utf8')).version;
  if (theirs !== ours)
    out.push(
      `src/ui-kit is ${ours}, the kit's source is ${theirs} — run node "Freally Bugs/ui-kit/sync-kit.mjs" "<this web UI's root>"`,
    );
  return out;
}

function check() {
  const found = problems();
  const source = sourceDir();
  if (found.length === 0 && source) found.push(...sourceProblems(source));
  if (found.length > 0) {
    console.error(`check-ui-kit: src/ui-kit is not the Freally UI kit:\n  · ${found.join('\n  · ')}`);
    exit(1);
  }
  const { version, files } = JSON.parse(readFileSync(join(KIT, MANIFEST), 'utf8'));
  console.log(
    `check-ui-kit: the Freally UI kit ${version} (${Object.keys(files).length} files), byte for byte${source ? ", the source's" : ' (no source here: the manifest)'}`,
  );
}

if (argv[1] && resolve(argv[1]) === fileURLToPath(import.meta.url)) check();
