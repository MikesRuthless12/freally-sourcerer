import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/common.mjs';

// Gemini's review, S-42 (2026-12-01): the CI image installed `pnpm@10`, so
// whatever pnpm 10.x was newest on the day of a build. It is the exact
// version this machine runs.
test('the CI image installs one exact pnpm', () => {
  const file = readFileSync(join(ROOT, 'scripts', 'docker', 'linux-ci.Dockerfile'), 'utf8');
  const pin = file.match(/^ARG PNPM_VERSION=(\S+)$/m)?.[1];
  assert.match(pin ?? '', /^\d+\.\d+\.\d+$/, `PNPM_VERSION is ${pin}`);
});
