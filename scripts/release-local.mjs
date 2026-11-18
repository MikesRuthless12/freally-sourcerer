#!/usr/bin/env node
/**
 * The release builds of a tagged version, made on this machine and kept off
 * GitHub (THE PHASE CLOSEOUT step 9). The owner: no release and no downloads
 * before v1.0.0 (2026-10-05), and no installer is ever public (2026-10-09):
 * every download goes through Polar, at his word. Freally Handscore's
 * `scripts/release-local.mjs`, for an app.
 *
 *   npm run release:local
 *
 * 1. Refuses unless the version's tag (`v<x.y.z>`, `version.mjs`) is HEAD and
 *    the tree is clean, so a release build is always exactly a tagged commit.
 * 2. Builds it: `cargo run -p xtask -- release`, which carries the product's
 *    report key and merges the release config (`tauri.release.conf.json`: the
 *    indexer and the `freally` command go into every installer).
 * 3. Collects it into `target/release-app/<x.y.z>/`: the installers
 *    (`setup.exe`, `.msi`), the release app's own folder (`app/`: the app,
 *    the indexer, the command), and `SHA256SUMS.txt` over all of it.
 *    `npm run app:install` installs from there; `npm run target:clean` keeps
 *    only it.
 *
 * macOS is built on a Mac; Linux's installers are the Linux leg's
 * (`ci:linux -- --release-assets`, when it exists).
 */

import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, relative } from 'node:path';
import { argv, exit, platform } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';
import { versions } from './version.mjs';

const TOOL = 'release-local';
const SHELL_TARGET = join(ROOT, 'apps', 'freally-ui', 'src-tauri', 'target', 'release');
/** What the release app's own folder holds: the app and its two sidecars. */
// The app's program is freally-sourcerer (renamed from freally-ui on 2026-11-18: Freally File
// Manager's was freally-ui too, and each installer closed the other by that name).
export const APP_FILES = ['freally-sourcerer', 'freally-indexd', 'freally'];

const git = (...args) => spawnSync('git', args, { cwd: ROOT, encoding: 'utf8' }).stdout?.trim() ?? '';

/** Why the tree cannot be released as `tag`, or null. */
export function unreleasable({ tagCommit, head, dirty, tag }) {
  if (!tagCommit) return `there is no tag ${tag} — tag the commit to release first`;
  if (tagCommit !== head) return `${tag} is not HEAD — check out the tagged commit`;
  if (dirty) return 'the working tree has uncommitted changes';
  return null;
}

/** `SHA256SUMS.txt`'s text for every file under `dir` (its own name left out), sorted. */
export function sums(dir) {
  const lines = [];
  const walk = (at) => {
    for (const entry of readdirSync(at, { withFileTypes: true })) {
      const full = join(at, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.name !== 'SHA256SUMS.txt' && entry.name !== 'install.log') {
        const hash = createHash('sha256').update(readFileSync(full)).digest('hex');
        lines.push(`${hash}  ${relative(dir, full).replace(/\\/g, '/')}`);
      }
    }
  };
  walk(dir);
  return `${lines.sort((a, b) => a.slice(66).localeCompare(b.slice(66))).join('\n')}\n`;
}

if (argv[1] === fileURLToPath(import.meta.url)) {
  if (platform !== 'win32') {
    console.log(`${TOOL}: SKIPPED — this builds the Windows release; macOS is built on a Mac (this is ${platform})`);
    exit(0);
  }
  const version = versions(ROOT)['Cargo.toml'];
  const tag = `v${version}`;
  const why = unreleasable({
    tagCommit: git('rev-list', '-n', '1', tag),
    head: git('rev-parse', 'HEAD'),
    dirty: git('status', '--porcelain') !== '',
    tag,
  });
  if (why) {
    console.error(`${TOOL}: ${why}: nothing was built`);
    exit(1);
  }

  console.log(`${TOOL}: building ${tag} (cargo run -p xtask -- release) …`);
  const built = spawnSync('cargo', ['run', '-p', 'xtask', '--locked', '--', 'release'], {
    cwd: ROOT,
    stdio: 'inherit',
  });
  if (built.status !== 0) {
    console.error(`${TOOL}: the release build failed`);
    exit(built.status ?? 1);
  }

  const out = join(ROOT, 'target', 'release-app', version);
  rmSync(out, { recursive: true, force: true });
  mkdirSync(join(out, 'app'), { recursive: true });
  for (const name of APP_FILES) {
    const from = join(SHELL_TARGET, `${name}.exe`);
    if (!existsSync(from)) {
      console.error(`${TOOL}: ${relative(ROOT, from)} is not in the build: the release carries the app and both sidecars`);
      exit(1);
    }
    copyFileSync(from, join(out, 'app', `${name}.exe`));
  }
  const installers = [];
  for (const kind of ['nsis', 'msi']) {
    const dir = join(SHELL_TARGET, 'bundle', kind);
    for (const file of existsSync(dir) ? readdirSync(dir) : [])
      if (file.includes(version) && /\.(exe|msi)$/.test(file)) {
        copyFileSync(join(dir, file), join(out, file));
        installers.push(file);
      }
  }
  if (installers.length === 0) {
    console.error(`${TOOL}: the build made no installer for ${version}`);
    exit(1);
  }
  writeFileSync(join(out, 'SHA256SUMS.txt'), sums(out));
  console.log(`${TOOL}: ${tag} in ${relative(ROOT, out)}: ${installers.join(', ')}, and the app with its indexer and command (app/)`);
  console.log(`${TOOL}: kept on this machine; nothing was published`);
}
