/**
 * ⛔ One version, in every place it is written (`scripts/version.mjs`). Run
 * with `node --test`.
 *
 * THE PHASE CLOSEOUT's step 3 moves the version in every place at once
 * (`npm run version:set -- X.Y.Z`), and the gate (`version:check`) fails
 * when any place says another. The places: the workspace's `Cargo.toml`, the
 * app shell's `Cargo.toml` (outside the workspace), the interface's
 * `package.json`, `tauri.conf.json` (what the installer and the updater
 * read), the docs site's `site.json` (its footer), the changelog's newest
 * release heading, and a rung of the site's ladder.
 */

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, it } from 'node:test';

import { PLACES, problems, setVersion, versions } from './version.mjs';

/** A scratch repository with every place written at `version`. */
function scratch(version) {
  const root = mkdtempSync(join(tmpdir(), 'version-'));
  const write = (path, text) => {
    mkdirSync(join(root, path, '..'), { recursive: true });
    writeFileSync(join(root, path), text);
  };
  write(
    'Cargo.toml',
    `[workspace]\nmembers = ["crates/*"]\n\n[workspace.package]\nversion = "${version}"\nedition = "2024"\n\n[workspace.dependencies]\nserde = "1"\n`,
  );
  write(
    'apps/freally-ui/src-tauri/Cargo.toml',
    `[package]\nname = "freally-ui"\nversion = "${version}"\nedition = "2024"\n\n[dependencies]\ntauri = { version = "2" }\n`,
  );
  write(
    'apps/freally-ui/package.json',
    `${JSON.stringify({ name: 'freally-ui', version, private: true, scripts: { build: 'vite build' } }, null, 2)}\n`,
  );
  write(
    'apps/freally-ui/src-tauri/tauri.conf.json',
    `${JSON.stringify({ productName: 'Freally Sourcerer', version, identifier: 'com.freallyproducts.sourcerer' }, null, 2)}\n`,
  );
  write('docs/site.json', `${JSON.stringify({ product: 'sourcerer', version: `v${version}` }, null, 2)}\n`);
  write(
    'docs/CHANGELOG.md',
    `# Changelog\n\n## [Unreleased]\n\n## [${version}] — 2026-11-16 — A rung\n\n## [0.1.0] — 2026-01-01\n`,
  );
  write(
    'docs/ladder.json',
    `${JSON.stringify({ rungs: [{ version: 'v0.1.0', state: 'done' }, { version: `v${version.replace(/\.\d+$/, '.0')}`, state: 'done' }, { version: 'v1.0.0', state: 'goal' }] }, null, 2)}\n`,
  );
  return root;
}

let root;
beforeEach(() => {
  root = scratch('0.24.0');
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

describe('one version, in every place it is written', () => {
  it('reads every place', () => {
    const found = versions(root);
    assert.deepEqual(Object.keys(found).sort(), [...PLACES].sort());
    for (const place of PLACES.filter((p) => p !== 'docs/ladder.json')) assert.equal(found[place], '0.24.0', place);
    // The ladder answers its rungs.
    assert.ok(found['docs/ladder.json'].includes('v0.24.0'));
    assert.deepEqual(problems(root), []);
  });

  it('names a place that says another version', () => {
    const conf = join(root, 'apps/freally-ui/src-tauri/tauri.conf.json');
    writeFileSync(conf, readFileSync(conf, 'utf8').replace('0.24.0', '0.23.2'));
    assert.deepEqual(problems(root), [
      'apps/freally-ui/src-tauri/tauri.conf.json says 0.23.2, Cargo.toml says 0.24.0',
    ]);
  });

  it('reads the workspace version from [workspace.package], never a dependency’s', () => {
    const cargo = join(root, 'Cargo.toml');
    writeFileSync(cargo, readFileSync(cargo, 'utf8').replace('serde = "1"', 'serde = { version = "9.9.9" }'));
    assert.equal(versions(root)['Cargo.toml'], '0.24.0');
  });

  it('wants the newest release heading of the changelog, not [Unreleased]', () => {
    const log = join(root, 'docs/CHANGELOG.md');
    writeFileSync(log, readFileSync(log, 'utf8').replace('## [0.24.0] — 2026-11-16 — A rung\n\n', ''));
    assert.deepEqual(problems(root), ['docs/CHANGELOG.md says 0.1.0, Cargo.toml says 0.24.0']);
  });

  it('wants a rung of the ladder for the version, a patch standing on its minor’s', () => {
    assert.deepEqual(problems(scratch('0.24.0')), []);
    const patched = scratch('0.24.3');
    const ladder = join(patched, 'docs/ladder.json');
    writeFileSync(ladder, readFileSync(ladder, 'utf8').replace('"v0.24.0"', '"v0.25.0"'));
    assert.deepEqual(problems(patched), ['docs/ladder.json has no rung for v0.24.3 (nor v0.24.0)']);
    rmSync(patched, { recursive: true, force: true });
  });

  it('refuses a version that is not semver', () => {
    assert.throws(() => setVersion(root, '0.24'), /not semver/);
    assert.throws(() => setVersion(root, 'v0.24.0'), /not semver/);
  });

  it('sets every place at once, and touches nothing else in them', () => {
    setVersion(root, '0.25.0');
    const found = versions(root);
    for (const place of PLACES.filter((p) => p !== 'docs/CHANGELOG.md' && p !== 'docs/ladder.json'))
      assert.equal(found[place], '0.25.0', place);
    // The dependency, the edition and the identifier are as they were.
    const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
    assert.match(cargo, /edition = "2024"/);
    assert.match(cargo, /serde = "1"/);
    assert.match(readFileSync(join(root, 'apps/freally-ui/src-tauri/Cargo.toml'), 'utf8'), /tauri = \{ version = "2" \}/);
    assert.equal(JSON.parse(readFileSync(join(root, 'docs/site.json'), 'utf8')).version, 'v0.25.0');
    assert.equal(
      JSON.parse(readFileSync(join(root, 'apps/freally-ui/src-tauri/tauri.conf.json'), 'utf8')).identifier,
      'com.freallyproducts.sourcerer',
    );
    // The changelog's heading and the ladder's rung are the closeout's own
    // writing, with their prose: the check says what is missing.
    assert.deepEqual(problems(root), [
      'docs/CHANGELOG.md says 0.24.0, Cargo.toml says 0.25.0',
      'docs/ladder.json has no rung for v0.25.0 (nor v0.25.0)',
    ]);
  });
});
