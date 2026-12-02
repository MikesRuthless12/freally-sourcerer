/**
 * Plumbing the docs-site scripts share, written once: the repository root,
 * the site's folder, the version, and directory walking.
 *
 * Ported from Freally Flipcopy's `scripts/lib/common.mjs`, keeping only what
 * the docs-site scripts here use. ⚠ Unlike Flipcopy, whose site is its own
 * private repository nested at `docs/`, Sourcerer's site is tracked in this
 * repository, so there is no "site absent, skip" case.
 */

import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/** The repository root, whatever directory a script is run from. */
export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

/** The docs site: everything under it that is not Markdown is published. */
export const DOCS = join(ROOT, 'docs');

/**
 * The version being built: the workspace's `[workspace.package] version`, which
 * every crate and the app (`tauri.conf.json`) carry.
 */
export function workspaceVersion() {
  const toml = readFileSync(join(ROOT, 'Cargo.toml'), 'utf8');
  const section = toml.split(/^\[workspace\.package\]\s*$/m)[1] ?? '';
  const version = /^version\s*=\s*"([^"]+)"/m.exec(section.split(/^\[/m)[0])?.[1];
  if (version === undefined) throw new Error('Cargo.toml has no [workspace.package] version');
  return version;
}

/**
 * Every file under `dir`, recursively, as absolute paths. `skipDirs` are
 * directory names never entered; `ext` (a Set of lower-case extensions with the
 * dot) keeps only those files.
 */
export function* walk(dir, { skipDirs = new Set(), ext = null } = {}) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!skipDirs.has(entry.name)) yield* walk(full, { skipDirs, ext });
    } else if (!ext || ext.has(entry.name.slice(entry.name.lastIndexOf('.')).toLowerCase())) {
      yield full;
    }
  }
}

/**
 * The exit code of a spawned `child` once it has closed; -1 when it could not
 * start at all (its `'error'`). With no `'error'` handler, a program that
 * could not start (docker not running, no tar) threw instead of failing its
 * step (Gemini's review, S-45).
 */
export function exitOf(child) {
  return new Promise((resolve) => {
    child.on('error', () => resolve(-1));
    child.on('close', (code) => resolve(code ?? -1));
  });
}
