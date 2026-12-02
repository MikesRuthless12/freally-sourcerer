import { spawn } from 'node:child_process';
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { exitOf } from './common.mjs';

// Gemini's review, S-45 (2026-12-01): ci-linux.mjs piped tar into docker
// with no 'error' handler, so a program that could not start (docker not
// running, no tar) threw instead of failing the step with its message.
test('a program that cannot start ends as a failure, not a throw', async () => {
  const child = spawn('no-such-program-freally-test', [], { stdio: 'ignore' });
  assert.notEqual(await exitOf(child), 0);
});

test("a program's own exit code comes back", async () => {
  const child = spawn(process.execPath, ['-e', 'process.exit(3)'], { stdio: 'ignore' });
  assert.equal(await exitOf(child), 3);
});
