#!/usr/bin/env node
/**
 * ⛔ **The release carries the indexer and the command** (found 2026-11-16:
 * no installer up to 0.23.2 carried `freally-indexd`, so an installed copy
 * started with no index, while the docs site said "The installer sets up
 * both").
 *
 * Builds `freally-indexd` and `freally` (the command line) and puts each where
 * Tauri takes a sidecar from: `apps/freally-ui/src-tauri/binaries/<name>-<target
 * triple>[.exe]`. The release config (`tauri.release.conf.json`) declares them
 * and runs this before the app is built (`pnpm run sidecars`); Tauri copies
 * each beside the app's executable (`<name>[.exe]`), in the build folder and
 * in every installer, which is where the app looks for its indexer first
 * (`daemon.rs::locate_indexd_binary`).
 *
 * The target and the profile are the release build's: Tauri's own
 * `TAURI_ENV_TARGET_TRIPLE` and `TAURI_ENV_DEBUG`, else `--target <triple>`
 * and `--debug`, else this machine's triple, in release.
 *
 * Usage: node scripts/sidecars.mjs [--target <triple>] [--debug]
 */

import { execFileSync, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { argv, env, exit } from 'node:process';

import { ROOT } from './lib/common.mjs';

const TOOL = 'sidecars';
/** Each sidecar: the cargo package that builds it, and its binary's name. */
export const SIDECARS = [
  { package: 'freally-indexd', bin: 'freally-indexd' },
  { package: 'freally-cli', bin: 'freally' },
];
export const BINARIES = join(ROOT, 'apps', 'freally-ui', 'src-tauri', 'binaries');

const flag = (name) => {
  const at = argv.indexOf(name);
  return at === -1 ? undefined : argv[at + 1];
};
const host = /^host:\s*(\S+)/m.exec(execFileSync('rustc', ['-vV'], { encoding: 'utf8' }))?.[1];
const target = env.TAURI_ENV_TARGET_TRIPLE || flag('--target') || host;
const debug = env.TAURI_ENV_DEBUG === 'true' || argv.includes('--debug');
if (!target) {
  console.error(`${TOOL}: could not tell the target triple (rustc -vV)`);
  exit(1);
}
const exe = target.includes('windows') ? '.exe' : '';

const args = ['build', '--locked', ...(debug ? [] : ['--release'])];
for (const { package: pkg, bin } of SIDECARS) args.push('-p', pkg, '--bin', bin);
// A target other than this machine's builds into a folder of its own.
const cross = target !== host;
if (cross) args.push('--target', target);
console.log(`${TOOL}: cargo ${args.join(' ')}`);
const built = spawnSync('cargo', args, { cwd: ROOT, stdio: 'inherit' });
if (built.status !== 0) {
  console.error(`${TOOL}: the sidecars did not build`);
  exit(built.status ?? 1);
}

const out = join(ROOT, 'target', ...(cross ? [target] : []), debug ? 'debug' : 'release');
mkdirSync(BINARIES, { recursive: true });
for (const { bin } of SIDECARS) {
  const from = join(out, `${bin}${exe}`);
  if (!existsSync(from)) {
    console.error(`${TOOL}: ${from} was not built`);
    exit(1);
  }
  const to = join(BINARIES, `${bin}-${target}${exe}`);
  copyFileSync(from, to);
  console.log(`${TOOL}: ${bin}${exe} → src-tauri/binaries/${bin}-${target}${exe}`);
}
