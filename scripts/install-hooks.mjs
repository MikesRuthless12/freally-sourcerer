#!/usr/bin/env node
/**
 * `npm install` → `prepare` → this: point git at `.githooks/`, where the
 * `commit-msg` hook refuses a message that carries `[skip ci]` (since 2026-12-06: CI
 * runs on GitHub on every push). Ported from Freally
 * Flipcopy's `scripts/install-hooks.mjs`.
 *
 * Quietly does nothing outside a git checkout (a source archive, the Linux CI
 * container's read-only copy): there is nothing to hook there.
 */

import { execFileSync } from 'node:child_process';
import { chmodSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const root = process.cwd();
if (!existsSync(join(root, '.git'))) process.exit(0);
try {
  execFileSync('git', ['config', 'core.hooksPath', '.githooks'], { stdio: 'ignore' });
  // Git on macOS and Linux runs a hook only if it is executable.
  chmodSync(join(root, '.githooks', 'commit-msg'), 0o755);
} catch (error) {
  console.warn(`install-hooks: could not set core.hooksPath (${error.message})`);
}
