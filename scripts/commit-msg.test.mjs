/**
 * ⛔ The `commit-msg` hook's test (`scripts/commit-msg.mjs`). Run with `node --test`.
 *
 * The owner, 2026-12-06 (TASK-074A, the fleet rule *GitHub's free public runners first*): Sourcerer is
 * public, so CI runs on GitHub's standard runners on every push and is made fully green there. A commit
 * that says `[skip ci]` (or any spelling GitHub honours) would let a push skip it, so the hook now
 * refuses one. Before 2026-12-06 it was the other way round: every commit had to carry `[skip ci]`
 * while CI ran only on the owner's machine (2026-09-30, 2026-10-01).
 */

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { refusal } from './commit-msg.mjs';

describe('the commit-msg hook refuses [skip ci]: every push runs CI on GitHub', () => {
  it('lets an ordinary message through', () => {
    assert.equal(refusal('Build 14: the code lens\n'), null);
    assert.equal(refusal('Fix the splitter\n\nBug-fix: the splitter lost its place\n'), null);
  });

  it('refuses every spelling GitHub honours', () => {
    for (const skip of ['[skip ci]', '[ci skip]', '[no ci]', '[skip actions]', '[actions skip]', '[CI SKIP]'])
      assert.match(refusal(`Build 14: the gates ${skip}\n`), /CI runs on GitHub/, skip);
  });

  it('lets the words through when they are not GitHub\'s instruction', () => {
    assert.equal(refusal('skip ci but not in brackets'), null);
  });

  it('does not count a [skip ci] that only appears in a git comment line', () => {
    assert.equal(refusal('Add the bridge\n# [skip ci]\n'), null);
  });

  // Flipcopy's code review, 2026-09-26: under `git commit -v` (or `commit.verbose`) the message file
  // carries the staged diff below git's scissors line, which git strips before committing.
  it('does not count a [skip ci] below the scissors line of `git commit -v`', () => {
    const verbose = [
      'Tidy the contributing guide',
      '# Please enter the commit message for your changes.',
      '# ------------------------ >8 ------------------------',
      '# Do not modify or remove the line above.',
      '# Everything below it will be ignored.',
      'diff --git a/README.md b/README.md',
      '+Every commit message once carried [skip ci].',
      '',
    ].join('\n');
    assert.equal(refusal(verbose), null);
    assert.notEqual(refusal(verbose.replace('Tidy the contributing guide', 'Tidy it [skip ci]')), null);
  });

  it('honours a comment character other than #', () => {
    assert.equal(refusal('Add the bridge\n; [skip ci]\n', ';'), null);
    assert.notEqual(refusal('Add it [skip ci]\n; a comment\n', ';'), null);
  });

  it('leaves an empty message to git', () => {
    assert.equal(refusal('\n# only comments\n'), null);
  });
});
