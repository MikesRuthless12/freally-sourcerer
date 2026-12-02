import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './common.mjs';
import { playwrightCli } from './playwright.mjs';

// Gemini's review, S-41 (2026-12-01): the app leg ran Playwright as one
// `cmd.exe` line (`shell: true`, each argument in JSON quotes), so an
// argument holding `"` or `%VAR%` broke out of its quoting.

test("Playwright's own CLI, run under node: no shell between", () => {
  const cli = playwrightCli(join(ROOT, 'apps', 'freally-ui'));
  assert.match(cli, /[\\/]@playwright[\\/]test[\\/]cli\.js$/);
});

test('an argument holding a quote or a %VAR% reaches the child as it was', () => {
  const odd = ['--grep', 'a "quoted" title', '%PATH%', 'x & echo broke'];
  const out = spawnSync(
    process.execPath,
    ['-e', 'console.log(JSON.stringify(process.argv.slice(1)))', '--', ...odd],
    { encoding: 'utf8' },
  );
  assert.deepEqual(JSON.parse(out.stdout), odd);
});
