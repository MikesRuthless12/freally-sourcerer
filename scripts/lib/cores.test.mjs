import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

import { onCores } from './cores.mjs';

const run = (line) => spawnSync(line, { shell: true, encoding: 'utf8' });

test('a command on chosen cores exits with its own status, not start\'s', { skip: process.platform !== 'win32' }, () => {
  // ⛔ The bug: `start /b /wait` alone answered 0 for this.
  assert.equal(run('start "" /b /wait /affinity 1 cmd /d /c exit 7').status, 0);
  assert.equal(run(onCores('cmd /d /c exit 7', '1')).status, 7);
  assert.equal(run(onCores('cmd /d /c exit 0', '1')).status, 0);
});

test('its output still reaches the caller', { skip: process.platform !== 'win32' }, () => {
  const out = run(onCores('echo on-the-cores', '1', 'belownormal'));
  assert.equal(out.status, 0);
  assert.match(out.stdout, /on-the-cores/);
});

test('a % in the command stays a %', { skip: process.platform !== 'win32' }, () => {
  assert.match(run(onCores('echo 100%', '1')).stdout, /100%/);
});

test('a batch shim returns to it (pnpm, npm are .cmd files)', { skip: process.platform !== 'win32' }, () => {
  // `node --version` through npm's own shim would need npm; `cmd /c` stands in.
  assert.equal(run(onCores('cmd /d /c "exit 3"', '1')).status, 3);
});

test('no mask, or off Windows, leaves the command as it is', () => {
  assert.equal(onCores('cargo build', ''), 'cargo build');
  assert.equal(onCores('cargo build', undefined), 'cargo build');
  if (process.platform !== 'win32') assert.equal(onCores('cargo build', 'FF'), 'cargo build');
});

// Gemini's review, S-41 (2026-12-01): every run left its on-cores-* folder in
// the temp directory.
test('its temporary folder is gone once the process that made it ends', { skip: process.platform !== 'win32' }, () => {
  const lib = pathToFileURL(join(import.meta.dirname, 'cores.mjs')).href;
  const child = spawnSync(
    process.execPath,
    ['--input-type=module', '-e', `import { onCores } from ${JSON.stringify(lib)}; console.log(onCores('cmd /d /c exit 0', '1'));`],
    { encoding: 'utf8' },
  );
  const dir = child.stdout.match(/"([^"]*on-cores-[^"\\]*)\\run\.cmd"/)?.[1];
  assert.ok(dir, child.stdout + child.stderr);
  assert.equal(existsSync(dir), false, dir);
});
