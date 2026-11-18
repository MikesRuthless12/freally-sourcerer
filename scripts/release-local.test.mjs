/**
 * ⛔ The closeout's release scripts refuse before they act. Run with
 * `node --test`.
 *
 * - `release:local` builds only a tagged, clean commit, so a release is always
 *   exactly a tag (`unreleasable`), and writes the sums an install checks
 *   (`sums`).
 * - `target:clean` deletes nothing unless the version's release folder holds
 *   the app, both sidecars, an installer and the sums (`missing`), and never
 *   a folder outside this repository (`inside`).
 */

import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { inside, missing } from './clean-target.mjs';
import { APP_FILES, sums, unreleasable } from './release-local.mjs';

describe('release:local builds only a tagged, clean commit', () => {
  const tag = 'v0.24.0';
  it('refuses with no tag', () => {
    assert.match(unreleasable({ tagCommit: '', head: 'abc', dirty: false, tag }), /no tag v0\.24\.0/);
  });
  it('refuses a tag that is not HEAD', () => {
    assert.match(unreleasable({ tagCommit: 'def', head: 'abc', dirty: false, tag }), /not HEAD/);
  });
  it('refuses a tree with uncommitted changes', () => {
    assert.match(unreleasable({ tagCommit: 'abc', head: 'abc', dirty: true, tag }), /uncommitted/);
  });
  it('builds the tagged, clean commit', () => {
    assert.equal(unreleasable({ tagCommit: 'abc', head: 'abc', dirty: false, tag }), null);
  });
});

describe('the release folder', () => {
  const folder = () => {
    const dir = mkdtempSync(join(tmpdir(), 'release-app-'));
    mkdirSync(join(dir, 'app'));
    for (const name of APP_FILES) writeFileSync(join(dir, 'app', `${name}.exe`), name);
    writeFileSync(join(dir, 'Freally Sourcerer_0.24.0_x64-setup.exe'), 'setup');
    return dir;
  };

  it('carries the app and both sidecars', () => {
    // Renamed from freally-ui (the owner, 2026-11-18): Freally File Manager's was freally-ui too,
    // and each installer closed the other app by that name.
    assert.deepEqual(APP_FILES, ['freally-sourcerer', 'freally-indexd', 'freally']);
  });

  it('sums every file but the sums and the install log, by its path inside', () => {
    const dir = folder();
    writeFileSync(join(dir, 'install.log'), 'a log');
    const text = sums(dir);
    const sha = (s) => createHash('sha256').update(s).digest('hex');
    assert.equal(
      text,
      [
        `${sha('setup')}  Freally Sourcerer_0.24.0_x64-setup.exe`,
        `${sha('freally')}  app/freally.exe`,
        `${sha('freally-indexd')}  app/freally-indexd.exe`,
        `${sha('freally-sourcerer')}  app/freally-sourcerer.exe`,
      ]
        .sort((a, b) => a.slice(66).localeCompare(b.slice(66)))
        .join('\n') + '\n',
    );
    rmSync(dir, { recursive: true, force: true });
  });

  it('is kept by target:clean only when it holds everything', () => {
    const dir = folder();
    assert.deepEqual(missing(dir), ['SHA256SUMS.txt']);
    writeFileSync(join(dir, 'SHA256SUMS.txt'), sums(dir));
    assert.deepEqual(missing(dir), []);
    rmSync(join(dir, 'app', 'freally-indexd.exe'));
    assert.deepEqual(missing(dir), ['app/freally-indexd.exe']);
    rmSync(join(dir, 'Freally Sourcerer_0.24.0_x64-setup.exe'));
    assert.deepEqual(missing(dir), ['app/freally-indexd.exe', 'an installer (setup.exe or .msi)']);
    rmSync(dir, { recursive: true, force: true });
    assert.equal(missing(join(dir, 'gone')).length, APP_FILES.length + 2);
  });

  it('deletes only folders inside this repository, never the repository itself', () => {
    const root = join(tmpdir(), 'a-repo');
    assert.equal(inside(join(root, 'target'), root), true);
    assert.equal(inside(join(root, 'apps', 'x', 'target'), root), true);
    assert.equal(inside(root, root), false);
    assert.equal(inside(join(root, '..', 'elsewhere', 'target'), root), false);
    assert.equal(inside(join(tmpdir(), 'b-repo', 'target'), root), false);
  });
});
