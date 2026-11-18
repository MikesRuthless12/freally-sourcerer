/**
 * ⛔ `app:install` closes only Sourcerer's own programs (the owner, 2026-11-18). Freally File
 * Manager's program is `freally-ui.exe`, the name Sourcerer's had up to 0.23.2: closing every
 * process of that name closed File Manager too. Sourcerer's is `freally-sourcerer.exe` now; an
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
  assert.doesNotMatch(byName[1], /'freally-ui'/, 'File Manager is freally-ui too');
});

test('an older copy\'s freally-ui is closed only from that copy\'s install folder', () => {
  assert.match(script, /Get-Process -Name 'freally-ui'/);
  assert.match(script, /InstallLocation/);
});
