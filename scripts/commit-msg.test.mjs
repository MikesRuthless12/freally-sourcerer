/**
 * ⛔ The `commit-msg` hook's test (`scripts/commit-msg.mjs`), ported from
 * Freally Flipcopy's, case for case. Run with `node --test`.
 *
 * The owner, 2026-09-30: every repository is private and CI runs on the
 * owner's machine, so every commit carries `[skip ci]` (or any spelling GitHub
 * honours) and no push starts a hosted run.
 */

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { refusal } from './commit-msg.mjs';

describe('the commit-msg hook requires [skip ci]', () => {
  it('lets a message with [skip ci] through', () => {
    assert.equal(refusal('Build 4: Property lens — images and video [skip ci]\n'), null);
    assert.equal(refusal('Fix the splitter\n\n[skip ci]\n'), null);
    assert.equal(refusal('Tidy [CI SKIP]'), null);
  });

  it('accepts every spelling GitHub honours', () => {
    for (const skip of ['[skip ci]', '[ci skip]', '[no ci]', '[skip actions]', '[actions skip]'])
      assert.equal(refusal(`Build 4: the gates ${skip}\n`), null, skip);
  });

  it('refuses one without it', () => {
    assert.match(refusal('Build 4: Property lens — images and video\n'), /\[skip ci\]/);
    assert.notEqual(refusal('skip ci but not in brackets'), null);
  });

  it('does not count a [skip ci] that only appears in a git comment line', () => {
    assert.notEqual(refusal('Add the bridge\n# [skip ci]\n'), null);
  });

  // Flipcopy's code review, 2026-09-26: under `git commit -v` (or
  // `commit.verbose`) the message file carries the staged diff below git's
  // scissors line, which git strips before committing. A `[skip ci]` in that
  // diff — any change to a file that mentions it — let a message without one
  // through.
  it('does not count a [skip ci] below the scissors line of `git commit -v`', () => {
    const verbose = [
      'Tidy the contributing guide',
      '# Please enter the commit message for your changes.',
      '# ------------------------ >8 ------------------------',
      '# Do not modify or remove the line above.',
      '# Everything below it will be ignored.',
      'diff --git a/README.md b/README.md',
      '+Every commit message carries [skip ci].',
      '',
    ].join('\n');
    assert.notEqual(refusal(verbose), null);
    assert.equal(refusal(verbose.replace('Tidy the contributing guide', 'Tidy it [skip ci]')), null);
  });

  it('honours a comment character other than #', () => {
    assert.notEqual(refusal('Add the bridge\n; [skip ci]\n', ';'), null);
    const scissors =
      'Add it\n; ------------------------ >8 ------------------------\n+[skip ci]\n';
    assert.notEqual(refusal(scissors, ';'), null);
    assert.equal(refusal('Add it [skip ci]\n; a comment\n', ';'), null);
  });

  it('leaves an empty message to git', () => {
    assert.equal(refusal('\n# only comments\n'), null);
  });
});
