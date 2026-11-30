/**
 * ⛔ The contact gate's own test (`scripts/check-contact.mjs`). Run with
 * `node --test`.
 *
 * The owner, 2026-10-06: *"put to contact "freallyproducts@gmail.com" for the
 * actual email for the EULA and bug reports, etc."*, *"across all my apps"*,
 * *"and my docs site"*. No tracked file names any other address.
 *
 * ⚠ The address the gate must refuse is put together here, at run time: no
 * personal address is ever written into a fixture, not even to prove the gate.
 */

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

import { addressesIn, CONTACT, isLockfile, isSkill, problemsIn } from './check-contact.mjs';

const GATE = fileURLToPath(new URL('./check-contact.mjs', import.meta.url));
/** An address that is neither the contact nor an example: made here, written nowhere. */
const PLANTED = ['someone', ['not-the-contact', 'dev'].join('.')].join('@');

describe('the contact gate', () => {
  it('names the fleet contact', () => {
    assert.equal(CONTACT, ['freallyproducts', 'gmail.com'].join('@'));
  });

  it('finds every address in a text, with its line', () => {
    const text = `authors = ["Mike Weaver <${CONTACT}>"]\n\nmail ${PLANTED} today\n`;
    assert.deepEqual(addressesIn(text), [
      { address: CONTACT, line: 1 },
      { address: PLANTED, line: 3 },
    ]);
  });

  it('refuses an address that is not the contact', () => {
    const problems = problemsIn([['LICENSE.md', `Permission requests: \`${PLANTED}\`\n`]]);
    assert.deepEqual(problems, [`LICENSE.md:1: ${PLANTED} is not ${CONTACT}`]);
  });

  it('lets the contact through, however it is cased', () => {
    assert.deepEqual(problemsIn([['a.toml', `<${CONTACT}> and ${CONTACT.toUpperCase()}\n`]]), []);
  });

  it('lets the reserved example domains through: they are nobody', () => {
    const text = 'ada@example.com, charles@example.org, m@mail.example.net';
    assert.deepEqual(problemsIn([['a.test.ts', text]]), []);
  });

  it('does not take a file name or a package version for an address', () => {
    const text = [
      'icons/128x128@2x.png',
      'npx playwright@1.49.1 install',
      'pnpm@10.4.0',
      'uses: actions/checkout@v4',
      "'@tauri-apps/api@2.1.1'",
    ].join('\n');
    assert.deepEqual(addressesIn(text), []);
  });

  // Found by the gate's first run, 2026-11-16: `pnpm-lock.yaml` carries a
  // package's own deprecation notice, with its author's address in it. A
  // lockfile is its packages' words, written by the package manager; editing
  // one breaks `--frozen-lockfile`.
  it('does not read a lockfile: its words are its packages’, not this product’s', () => {
    for (const path of ['Cargo.lock', 'apps/freally-ui/pnpm-lock.yaml', 'a/b/package-lock.json'])
      assert.equal(isLockfile(path), true, path);
    for (const path of ['Cargo.toml', 'apps/freally-ui/package.json', 'docs/lock.md'])
      assert.equal(isLockfile(path), false, path);
  });

  // 2026-11-30: the planning docs are tracked (the owner: every doc on GitHub).
  // The roadmap quotes the co-author trailer, and a skill copied under
  // `.claude/skills/` is another author's, with that author's address.
  it('lets the co-author trailer’s sender through: nobody reads it', () => {
    const text = 'Co-Authored-By: Claude <noreply@anthropic.com>\n';
    assert.deepEqual(problemsIn([['product-roadmap.md', text]]), []);
    assert.equal(problemsIn([['product-roadmap.md', `ask ${PLANTED}\n`]]).length, 1);
  });

  it('does not read a skill copied under .claude/skills/: its words are its author’s', () => {
    for (const path of ['.claude/skills/x/README.md', 'apps/a/.claude/skills/y/SKILL.md'])
      assert.equal(isSkill(path), true, path);
    for (const path of ['.claude/CLAUDE.md', 'docs/skills.md', 'skills/README.md'])
      assert.equal(isSkill(path), false, path);
  });

  it('exits 1 on a file that names another address, and 0 on one that does not', () => {
    const dir = mkdtempSync(join(tmpdir(), 'check-contact-'));
    try {
      const bad = join(dir, 'bad.md');
      const good = join(dir, 'good.md');
      writeFileSync(bad, `write to ${PLANTED}\n`);
      writeFileSync(good, `write to ${CONTACT}, or try ada@example.com\n`);
      const red = spawnSync(process.execPath, [GATE, bad], { encoding: 'utf8' });
      assert.equal(red.status, 1, red.stdout + red.stderr);
      assert.match(red.stderr, new RegExp(`bad\\.md:1: .* is not ${CONTACT.replace('.', '\\.')}`));
      const green = spawnSync(process.execPath, [GATE, good], { encoding: 'utf8' });
      assert.equal(green.status, 0, green.stdout + green.stderr);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
