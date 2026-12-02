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

// S-27 (Gemini, 2026-12-01): the elevated half reads HKCU's uninstall keys,
// which any process of the user can write. It runs no uninstaller from them
// unless the MSI product code is a GUID, or the NSIS uninstaller lies inside
// the copy's own install folder under Program Files.
test("an older copy's uninstaller runs elevated only when it is what it says", () => {
  const msi = script.indexOf("Start-Process -FilePath 'msiexec.exe'");
  const nsis = script.indexOf("Start-Process -FilePath $exe");
  const guid = script.indexOf(String.raw`$code -notmatch '^\{[0-9A-Fa-f-]{36}\}$'`);
  const programFiles = script.indexOf('$under = @($env:ProgramFiles');
  assert.ok(guid > -1 && guid < msi, 'the product code is checked before msiexec runs');
  assert.ok(programFiles > -1 && programFiles < nsis, 'the uninstaller folder is checked before it runs');
});

// B-48 (Gemini, 2026-12-01): each older copy's install folder ends with a
// backslash before it is used as a prefix. Without one (the backslashes were
// lost from `TrimEnd('\') + '\'` on 2026-11-18), a copy at
// `C:\Program Files\Freally` matched `C:\Program Files\Freally File Manager\`
// and the install closed another app.
test("an older copy's folder is matched as a folder, not as a prefix of a sibling's", () => {
  const line = script.split(/\r?\n/).find((l) => l.startsWith('$folders = @($older'));
  assert.ok(line, "the older copies' install folders");
  assert.ok(
    line.includes(String.raw`ForEach-Object { $_.TrimEnd('\') + '\' }`),
    'every install folder ends with one backslash',
  );
});
