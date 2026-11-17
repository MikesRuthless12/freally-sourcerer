#!/usr/bin/env node
/**
 * ⛔ One version, in every place it is written (THE PHASE CLOSEOUT, step 3).
 * Freally Handscore's `scripts/version.mjs`, for this repository's places.
 *
 *   npm run version:set -- <x.y.z>   move every place to <x.y.z>
 *   npm run version:check            fail when any place says another
 *
 * The places ([`PLACES`]):
 *  - `Cargo.toml`'s `[workspace.package]` (every crate takes it);
 *  - the app shell's `Cargo.toml`, outside the workspace;
 *  - the interface's `package.json`;
 *  - `tauri.conf.json`: what the installer and the updater read, and what the
 *    app reports as its version (Help → About, Settings → About);
 *  - the docs site's `site.json` (`v<x.y.z>`, its footer);
 *  - the changelog's newest release heading (`## [x.y.z] — …`);
 *  - the site's ladder: a rung for the version, or for its minor's `.0` (a
 *    patch stands on its rung).
 *
 * `set` moves the first five, and both lockfiles' own entries with them
 * (offline: nothing is fetched or upgraded). The changelog's heading and the
 * ladder's rung are the closeout's own writing, with their prose, so `check`
 * says what is missing there and `set` leaves them.
 */

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';

const TOOL = 'version';
/** Semver, with an optional pre-release (`1.0.0-rc.1`). */
export const SEMVER = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?$/;

const SHELL = 'apps/freally-ui/src-tauri';
export const PLACES = [
  'Cargo.toml',
  `${SHELL}/Cargo.toml`,
  'apps/freally-ui/package.json',
  `${SHELL}/tauri.conf.json`,
  'docs/site.json',
  'docs/CHANGELOG.md',
  'docs/ladder.json',
];

/** The `version = "…"` line of one TOML table (`[workspace.package]`, `[package]`). */
const tomlTable = (table) =>
  new RegExp(`(^\\[${table.replace(/\./g, '\\.')}\\]\\s*$[\\s\\S]*?^version\\s*=\\s*")([^"]+)(")`, 'm');
const WORKSPACE = tomlTable('workspace.package');
const PACKAGE = tomlTable('package');

/** Every place's version, by place. */
export function versions(root = ROOT) {
  const read = (path) => readFileSync(join(root, path), 'utf8');
  const json = (path) => JSON.parse(read(path));
  const rungs = (json('docs/ladder.json').rungs ?? []).map((rung) => rung.version);
  return {
    'Cargo.toml': WORKSPACE.exec(read('Cargo.toml'))?.[2] ?? null,
    [`${SHELL}/Cargo.toml`]: PACKAGE.exec(read(`${SHELL}/Cargo.toml`))?.[2] ?? null,
    'apps/freally-ui/package.json': json('apps/freally-ui/package.json').version ?? null,
    [`${SHELL}/tauri.conf.json`]: json(`${SHELL}/tauri.conf.json`).version ?? null,
    'docs/site.json': (json('docs/site.json').version ?? '').replace(/^v/, '') || null,
    'docs/CHANGELOG.md': /^## \[(\d[^\]]*)\]/m.exec(read('docs/CHANGELOG.md'))?.[1] ?? null,
    // The ladder holds many: the rungs, for `problems` to look the version up in.
    'docs/ladder.json': rungs,
  };
}

/** Everything that disagrees with `Cargo.toml`'s version, a line each. */
export function problems(root = ROOT) {
  const found = versions(root);
  const want = found['Cargo.toml'];
  const out = [];
  if (!SEMVER.test(want ?? '')) return [`Cargo.toml's version ${want} is not semver`];
  for (const place of PLACES.filter((p) => p !== 'docs/ladder.json' && p !== 'Cargo.toml'))
    if (found[place] !== want) out.push(`${place} says ${found[place]}, Cargo.toml says ${want}`);
  const minor = `v${want.replace(/-.*$/, '').replace(/\.\d+$/, '.0')}`;
  if (!found['docs/ladder.json'].some((rung) => rung === `v${want}` || rung === minor))
    out.push(`docs/ladder.json has no rung for v${want} (nor ${minor})`);
  return out;
}

/** Every place `set` writes, moved to `next`. The lockfiles are the caller's (`relock`). */
export function setVersion(root, next) {
  if (!SEMVER.test(next ?? '')) throw new Error(`${next} is not semver (x.y.z)`);
  const edit = (path, change) => {
    const file = join(root, path);
    const text = readFileSync(file, 'utf8');
    const changed = change(text);
    if (changed === text && !text.includes(next)) throw new Error(`${path}: no version found to set`);
    writeFileSync(file, changed);
  };
  edit('Cargo.toml', (text) => text.replace(WORKSPACE, `$1${next}$3`));
  edit(`${SHELL}/Cargo.toml`, (text) => text.replace(PACKAGE, `$1${next}$3`));
  // JSON edited in place, one field: the files keep their own layout.
  const field = (name, value) => (text) =>
    text.replace(new RegExp(`("${name}"\\s*:\\s*")[^"]*(")`), `$1${value}$2`);
  edit('apps/freally-ui/package.json', field('version', next));
  edit(`${SHELL}/tauri.conf.json`, field('version', next));
  edit('docs/site.json', field('version', `v${next}`));
}

/** Both lockfiles' entries for this repository's own crates, moved with them, offline. */
function relock(root) {
  execFileSync('cargo', ['update', '--workspace', '--offline'], { cwd: root, stdio: 'inherit' });
  // The shell's lockfile also holds the workspace crates it uses by path;
  // reading its graph rewrites their entries, and nothing else.
  execFileSync('cargo', ['metadata', '--format-version', '1', '--offline'], {
    cwd: join(root, SHELL),
    stdio: ['ignore', 'ignore', 'inherit'],
  });
}

if (argv[1] === fileURLToPath(import.meta.url)) {
  const [command, next] = argv.slice(2);
  if (command === 'set') {
    try {
      setVersion(ROOT, next);
    } catch (error) {
      console.error(`${TOOL}: ${error.message} — usage: npm run version:set -- <x.y.z>`);
      exit(2);
    }
    relock(ROOT);
    console.log(
      `${TOOL}: set ${next} in ${PLACES.length - 2} places and both lockfiles. Now write \`## [${next}] — <date> — <title>\` in docs/CHANGELOG.md, and the rung's state in docs/ladder.json.`,
    );
    exit(0);
  }
  if (command === 'check') {
    const found = problems(ROOT);
    if (found.length) {
      console.error(`${TOOL}: the version disagrees with itself:`);
      for (const p of found) console.error(`  - ${p}`);
      exit(1);
    }
    console.log(`${TOOL}: ${versions(ROOT)['Cargo.toml']} in every place it is written`);
    exit(0);
  }
  console.error(`${TOOL}: usage: version.mjs set <x.y.z> | check`);
  exit(2);
}
