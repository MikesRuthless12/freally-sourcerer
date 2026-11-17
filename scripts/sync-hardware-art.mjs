#!/usr/bin/env node
/**
 * ⛔ **The hardware set is the playbook's** (the fleet-wide instruction of 2026-10-06: *"the
 * exact same images … for all of them"*; Build 5.9, TASK-026). The keys, the slider's thumb and
 * the state lamp are rendered once, in Blender, by the Freally playbook's `blender/fader.py`, the
 * same set in every Freally product, in a **dark and a light** variant, and copied in here byte
 * for byte. Never rendered, retouched or drawn here.
 *
 *   node scripts/sync-hardware-art.mjs           copy the pieces this app draws from
 *                                                `Freally/renders/hardware/{dark,light}` into
 *                                                `apps/freally-ui/public/ui/hardware/` and write
 *                                                the one manifest
 *   node scripts/sync-hardware-art.mjs --check   every file the manifest lists is there, byte for
 *                                                byte (sha256), and nothing else is; and, on a
 *                                                machine with the playbook, the manifest is the
 *                                                playbook's renders exactly
 *
 * ⚠ **Only the pieces this app draws** (TASK-023's inventory, after Freally Oscillate's): the
 * rendered key (`button`: one main key per panel), the slider's thumb (`slider`: the preview's
 * seek and volume), the state lamp (`lamp`: the LED beside a word) and the on/off switch's track
 * and knob (`switch`: every on/off setting, as Oscillate's Settings have it; TASK-029). **All of each piece's
 * states**: its files are the ones `hardware.json` names for it, so a state the set gains comes
 * with the next sync. `hardware.json` (the anchors) is copied whole. A piece this app takes up
 * later (the meter, TASK-031F; a knob, TASK-031E) joins `PIECES`.
 *
 * The shape is Freally Oscillate's `scripts/sync-fader-art.mjs` (itself Freally Flipcopy's).
 */

import { createHash } from 'node:crypto';
import {
  copyFileSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { argv, env, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';

export const DEST = join(ROOT, 'apps', 'freally-ui', 'public', 'ui', 'hardware');
/** The two variants, one per theme (owner, 2026-10-06: light and dark only). */
export const VARIANTS = ['dark', 'light'];
/** The pieces of the set this app draws (TASK-023). */
export const PIECES = ['button', 'slider', 'lamp', 'switch'];
const ANCHORS = 'hardware.json';
const MANIFEST = 'manifest.json';

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

/** The playbook's renders, if this machine has every variant: `FREALLY_PLAYBOOK_DIR`, else `Freally` beside any folder above the repository. */
export function playbook() {
  const found = (dir) => VARIANTS.every((variant) => existsSync(join(dir, 'renders', 'hardware', variant, ANCHORS)));
  if (env.FREALLY_PLAYBOOK_DIR) {
    const dir = resolve(env.FREALLY_PLAYBOOK_DIR);
    return found(dir) ? join(dir, 'renders', 'hardware') : null;
  }
  for (let at = ROOT; ; at = dirname(at)) {
    const dir = join(at, '..', 'Freally');
    if (found(dir)) return resolve(dir, 'renders', 'hardware');
    if (dirname(at) === at) return null;
  }
}

/** Every `.webp` a piece's anchors name, wherever in it they are. */
function filesNamed(value) {
  if (typeof value === 'string') return value.endsWith('.webp') ? [value] : [];
  if (value && typeof value === 'object') return Object.values(value).flatMap(filesNamed);
  return [];
}

/** The files of `pieces` in one variant's anchors, and the anchors themselves, sorted. */
export function piecesFiles(anchors, pieces = PIECES) {
  const missing = pieces.filter((piece) => !(piece in anchors));
  if (missing.length > 0) throw new Error(`the set has no ${missing.join(', ')}`);
  return [...new Set([ANCHORS, ...pieces.flatMap((piece) => filesNamed(anchors[piece]))])].sort();
}

/** The set's files under `dir` (a playbook or this app's copy), as `variant/name`. */
export function setFiles(dir) {
  return VARIANTS.flatMap((variant) => {
    const anchors = JSON.parse(readFileSync(join(dir, variant, ANCHORS), 'utf8'));
    return piecesFiles(anchors).map((name) => `${variant}/${name}`);
  });
}

/** The manifest of the set under `dir`: each file's size and sha256. */
export function manifestOf(dir) {
  return {
    note: "The Freally playbook's hardware set (blender/fader.py), dark and light: the pieces this app draws. Written by `node scripts/sync-hardware-art.mjs`; held by its `--check`.",
    variants: VARIANTS,
    pieces: PIECES,
    files: setFiles(dir).map((path) => {
      const bytes = readFileSync(join(dir, path));
      return { path, bytes: bytes.length, sha256: sha256(bytes) };
    }),
  };
}

/** Every file lying under `dir` but the manifest, as `/`-separated paths. */
function present(dir, at = '') {
  return readdirSync(join(dir, at), { withFileTypes: true }).flatMap((entry) => {
    const path = at ? `${at}/${entry.name}` : entry.name;
    if (entry.isDirectory()) return present(dir, path);
    return path === MANIFEST ? [] : [path];
  });
}

/** What is wrong with the copy in `dir` against `manifest`, as sentences. */
export function problems(manifest, dir = DEST) {
  const out = [];
  if (JSON.stringify(manifest.variants) !== JSON.stringify(VARIANTS))
    out.push(`the manifest's variants are ${JSON.stringify(manifest.variants)}, not dark and light`);
  if (JSON.stringify(manifest.pieces) !== JSON.stringify(PIECES))
    out.push(`the manifest's pieces are ${JSON.stringify(manifest.pieces)}, not ${JSON.stringify(PIECES)}`);
  const listed = new Set();
  for (const { path, bytes, sha256: hash } of manifest.files) {
    listed.add(path);
    const file = join(dir, ...path.split('/'));
    if (!existsSync(file)) out.push(`${path} is missing`);
    else {
      const got = readFileSync(file);
      if (got.length !== bytes || sha256(got) !== hash) out.push(`${path} is not the set's (edited?)`);
    }
  }
  if (existsSync(dir)) for (const path of present(dir)) if (!listed.has(path)) out.push(`${path} is not in the set`);
  return out;
}

function sync() {
  const from = playbook();
  if (!from) {
    console.error("sync-hardware-art: the Freally playbook's renders/hardware/{dark,light} are not on this machine (FREALLY_PLAYBOOK_DIR)");
    exit(1);
  }
  const files = setFiles(from);
  // ⛔ Nothing copied is a link, checked before anything is removed.
  for (const path of files)
    if (lstatSync(join(from, path)).isSymbolicLink()) {
      console.error(`sync-hardware-art: ${path} is a link, not a render`);
      exit(1);
    }
  rmSync(DEST, { recursive: true, force: true });
  for (const path of files) {
    mkdirSync(join(DEST, path, '..'), { recursive: true });
    copyFileSync(join(from, path), join(DEST, path));
  }
  writeFileSync(join(DEST, MANIFEST), `${JSON.stringify(manifestOf(from), null, 2)}\n`);
  console.log(`sync-hardware-art: ${files.length} files (${PIECES.join(', ')}) from ${from}`);
}

function check() {
  const at = join(DEST, MANIFEST);
  if (!existsSync(at)) {
    console.error('sync-hardware-art: public/ui/hardware has no manifest — run `node scripts/sync-hardware-art.mjs`');
    exit(1);
  }
  const manifest = JSON.parse(readFileSync(at, 'utf8'));
  const found = problems(manifest);
  const from = playbook();
  if (from && JSON.stringify(manifestOf(from).files) !== JSON.stringify(manifest.files))
    found.push("the manifest is not the playbook's renders — run `node scripts/sync-hardware-art.mjs`");
  if (found.length > 0) {
    console.error(`sync-hardware-art: the hardware art is not the playbook's:\n  · ${found.join('\n  · ')}`);
    exit(1);
  }
  console.log(
    `sync-hardware-art: ${manifest.files.length} files (${PIECES.join(', ')}) in ${VARIANTS.length} variants, byte for byte${from ? ", the playbook's" : ' (no playbook here: the manifest)'}`,
  );
}

if (argv[1] && resolve(argv[1]) === fileURLToPath(import.meta.url)) {
  if (argv.includes('--check')) check();
  else sync();
}
