/**
 * ⛔ `app:install` closes only Sourcerer's own programs (the owner, 2026-11-18). `freally-ui.exe` was
 * Sourcerer's program up to 0.23.2 and Freally File Manager's until its own rename the same day:
 * closing every process of that name closed File Manager too. Sourcerer's is `freally-sourcerer.exe` now; an
 * older copy's `freally-ui` is closed only where it runs from that copy's own install folder.
 * Run with `node --test`.
 */
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

const script = readFileSync(join(import.meta.dirname, 'install-release.ps1'), 'utf8');

test('the programs closed by name are Sourcerer\'s own, never a freally-ui', () => {
  const byName = script.match(/^\$Processes = @\(([^)]*)\)/m);
  assert.ok(byName, 'the list of programs closed by name');
  assert.match(byName[1], /'freally-sourcerer'/);
  assert.match(byName[1], /'freally-indexd'/);
  assert.doesNotMatch(byName[1], /'freally-ui'/, 'an older File Manager is freally-ui too');
});

test('an older copy\'s freally-ui is closed only from that copy\'s install folder', () => {
  assert.match(script, /Get-Process -Name 'freally-ui'/);
  assert.match(script, /InstallLocation/);
});
