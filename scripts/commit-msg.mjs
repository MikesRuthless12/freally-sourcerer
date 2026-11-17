#!/usr/bin/env node
/**
 * The `commit-msg` hook's check: a commit message must carry `[skip ci]`.
 * Ported from Freally Flipcopy's `scripts/commit-msg.mjs`.
 *
 * ⛔ The owner, 2026-09-30: *"let's go back to ensuring that all 4 apps are
 * private repos … ensuring that i have a [skip ci] for the macOS, and do local
 * ci runners for Windows and Linux again"*, and 2026-10-01: *"i'm only doing
 * local:ci and linux:ci self-hosted from now on and skipping ci's to github
 * actions"*. CI runs on the owner's machine (`npm run ci:local`, `npm run
 * ci:linux`) before every push; GitHub skips every workflow for a push whose
 * message says `[skip ci]` (or one of its other spellings, below), and no
 * workflow here has an automatic trigger at all (`scripts/workflows.test.mjs`),
 * so this is the second of two locks.
 *
 * Usage (from `.githooks/commit-msg`): node scripts/commit-msg.mjs <message-file>
 */

import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

/** GitHub's own spellings of the skip instruction, any of which it honours. */
const SKIP = /\[(skip ci|ci skip|no ci|skip actions|actions skip)\]/i;

/**
 * The message as git will commit it: everything from the scissors line down
 * removed (`git commit -v` puts the staged diff there, and git strips it), then
 * every comment line. `commentChar` is `core.commentChar` (`#` by default).
 *
 * ⛔ Flipcopy's code review, 2026-09-26: the diff below the scissors was once
 * read as part of the message, so a `[skip ci]` in any staged file satisfied
 * the hook.
 */
export function withoutComments(message, commentChar = '#') {
  const lines = message.split(/\r?\n/);
  const scissors = lines.findIndex(
    (line) => line === `${commentChar} ------------------------ >8 ------------------------`,
  );
  return (scissors === -1 ? lines : lines.slice(0, scissors))
    .filter((line) => !line.startsWith(commentChar))
    .join('\n');
}

/** Why `message` may not be committed, or `null` when it may. */
export function refusal(message, commentChar = '#') {
  const text = withoutComments(message, commentChar).trim();
  if (text === '') return null; // git aborts an empty message itself
  // A merge or revert git writes for you still needs it: it is pushed too.
  if (!SKIP.test(text)) {
    return 'this repository never runs CI on push (ci:local and ci:linux run it): add [skip ci] to the commit message';
  }
  return null;
}

if (argv[1] === fileURLToPath(import.meta.url)) {
  const file = argv[2];
  if (!file) {
    console.error('commit-msg: no message file given');
    exit(2);
  }
  // One character, or git's default: `auto` picks a character the message
  // does not start a line with, which only matters for a message that does.
  const configured = spawnSync('git', ['config', 'core.commentChar'], {
    encoding: 'utf8',
  }).stdout?.trim();
  const commentChar = configured?.length === 1 ? configured : '#';
  const why = refusal(readFileSync(file, 'utf8'), commentChar);
  if (why) {
    console.error(`commit-msg: ${why}`);
    exit(1);
  }
}
