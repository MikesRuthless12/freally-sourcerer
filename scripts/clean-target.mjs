#!/usr/bin/env node
/**
 * ⛔ After the closeout, `target/` holds only the release app and its
 * installer (THE PHASE CLOSEOUT step 10; the owner, 2026-10-12: *"the target
 * folder cleaned … after every phase"*). Freally Handscore's
 * `scripts/clean-target.mjs`, for this repository's two build folders.
 *
 *   npm run target:clean
 *
 * Run last, after `npm run release:local`: it keeps `target/release-app/<x.y.z>/`
 * (the installers, the app with its indexer and command, `SHA256SUMS.txt`)
 * and deletes every other thing in `target/`, and the app shell's own build
 * folder (`apps/freally-ui/src-tauri/target/`) whole.
 *
 * It refuses, deleting nothing, when the version's release folder lacks an
 * installer or the app, or when a build folder is not inside this repository
 * (a shared `CARGO_TARGET_DIR` holds other products' builds).
 */

import { existsSync, readdirSync, rmSync } from 'node:fs';
import { isAbsolute, join, relative } from 'node:path';
import { env, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';
import { APP_FILES } from './release-local.mjs';
import { versions } from './version.mjs';

const TOOL = 'clean-target';

/** What the release folder `dir` lacks, a line each: the app's files and an installer. */
export function missing(dir) {
  const out = [];
  for (const name of APP_FILES)
    if (!existsSync(join(dir, 'app', `${name}.exe`))) out.push(`app/${name}.exe`);
  const installers = existsSync(dir) ? readdirSync(dir).filter((f) => /\.(exe|msi)$/.test(f)) : [];
  if (installers.length === 0) out.push('an installer (setup.exe or .msi)');
  if (!existsSync(join(dir, 'SHA256SUMS.txt'))) out.push('SHA256SUMS.txt');
  return out;
}

/** Whether `path` is inside this repository (never the repository itself). */
export function inside(path, root = ROOT) {
  const rel = relative(root, path);
  return rel !== '' && !rel.startsWith('..') && !isAbsolute(rel);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const target = env.CARGO_TARGET_DIR ?? join(ROOT, 'target');
  const shell = join(ROOT, 'apps', 'freally-ui', 'src-tauri', 'target');
  for (const dir of [target, shell])
    if (!inside(dir)) {
      console.error(`${TOOL}: ${dir} is not inside this repository: nothing deleted`);
      exit(1);
    }
  const version = versions(ROOT)['Cargo.toml'];
  const kept = join(target, 'release-app', version);
  const lacking = missing(kept);
  if (lacking.length) {
    console.error(
      `${TOOL}: ${relative(ROOT, kept)} lacks ${lacking.join(', ')}: nothing deleted (run \`npm run release:local\` first)`,
    );
    exit(1);
  }
  for (const entry of readdirSync(target))
    if (entry !== 'release-app') rmSync(join(target, entry), { recursive: true, force: true });
  for (const entry of readdirSync(join(target, 'release-app')))
    if (entry !== version) rmSync(join(target, 'release-app', entry), { recursive: true, force: true });
  rmSync(shell, { recursive: true, force: true });
  console.log(`${TOOL}: target/ now holds only ${relative(ROOT, kept)}; the app shell's build folder is gone`);
}
