/**
 * ⛔ Which workflows start by themselves, and that none keeps a build. Run with `node --test`.
 *
 * The owner, 2026-12-06 (TASK-074A, the fleet rule *GitHub's free public runners first*: *"github does the
 * ci runners and only if githubs free public runners cannot be run, then do my own local runners"*):
 * Sourcerer is public, so `ci.yml` runs on GitHub's standard runners on every push to a branch, on every
 * pull request, and by hand. Never on a tag: a tag pushed at a closeout must never build or publish
 * anything. Every other workflow (`release.yml`) starts only when a person starts it. `npm run ci:local`
 * and `npm run ci:linux` stay complete as the fallback. (Before 2026-12-06, CI was local only and every
 * workflow started by hand: the owner, 2026-10-01.)
 */

import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { ROOT } from './lib/common.mjs';

const WORKFLOWS = join(ROOT, '.github', 'workflows');
/** The only way a workflow here may start: a person pressing Run. */
const BY_HAND = 'workflow_dispatch';

/**
 * The events a workflow's `on:` names, in any of the three ways YAML lets it
 * be written: a mapping (`on:` then `  push:`), a list (`on: [push, pull_request]`)
 * or one word (`on: push`). No YAML library: the repository's root installs
 * nothing, and `on:` is the one key read.
 */
export function triggersOf(text) {
  const lines = text.split(/\r?\n/);
  const at = lines.findIndex((line) => /^(on|"on"|'on'):/.test(line));
  if (at === -1) return [];
  const inline = lines[at].replace(/^[^:]+:/, '').replace(/#.*$/, '').trim();
  if (inline.startsWith('[')) {
    return inline
      .replace(/[[\]]/g, '')
      .split(',')
      .map((event) => event.trim().replace(/^['"]|['"]$/g, ''))
      .filter(Boolean);
  }
  if (inline.startsWith('{')) return [...inline.matchAll(/([a-z_]+)\s*:/g)].map(([, event]) => event);
  if (inline) return [inline.replace(/^['"]|['"]$/g, '')];
  const events = [];
  for (const line of lines.slice(at + 1)) {
    if (/^\S/.test(line) && !line.startsWith('#')) break; // the next top-level key
    const event = /^ {2}([a-z_]+)\s*:/.exec(line)?.[1] ?? /^ {2}- ([a-z_]+)/.exec(line)?.[1];
    if (event) events.push(event);
  }
  return events;
}

/**
 * Every way a workflow here could leave a build on GitHub: an Actions artifact,
 * a release (tauri-action uploads to one whenever it is given a tag or a
 * release id), or the `gh` command making or filling one. Comments are read
 * past by the caller.
 */
export function keepsABuild(code) {
  const found = [];
  if (/actions\/upload-artifact/.test(code)) found.push('an upload-artifact step');
  if (/tauri-apps\/tauri-action/.test(code) && /^\s*(tagName|releaseId)\s*:/m.test(code)) {
    found.push('tauri-action given a release to upload to');
  }
  if (/gh\s+release\s+(create|upload)/.test(code)) found.push('gh release create/upload');
  if (/softprops\/action-gh-release|ncipollo\/release-action/.test(code)) found.push('a release-upload action');
  if (/^\s*contents\s*:\s*write/m.test(code)) found.push('permission to write releases (contents: write)');
  return found;
}

describe('a workflow that keeps a build', () => {
  it('is caught whichever way it uploads', () => {
    assert.deepEqual(keepsABuild('- uses: actions/upload-artifact@v4\n'), ['an upload-artifact step']);
    assert.deepEqual(keepsABuild('- uses: tauri-apps/tauri-action@v0\n  with:\n    tagName: v1\n'), [
      'tauri-action given a release to upload to',
    ]);
    assert.deepEqual(keepsABuild('run: gh release upload v1 x.exe\n'), ['gh release create/upload']);
    assert.deepEqual(keepsABuild('permissions:\n  contents: write\n'), ['permission to write releases (contents: write)']);
  });

  it('passes tauri-action building alone', () => {
    assert.deepEqual(keepsABuild('permissions:\n  contents: read\n- uses: tauri-apps/tauri-action@v0\n  with:\n    projectPath: apps/x\n'), []);
  });
});

describe('reading a workflow’s triggers', () => {
  it('reads a mapping, however deep its events go', () => {
    const text = 'name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\n    branches: [main]\n  workflow_dispatch:\n\nenv:\n  A: 1\n';
    assert.deepEqual(triggersOf(text), ['push', 'pull_request', 'workflow_dispatch']);
  });

  it('reads a list and a single word', () => {
    assert.deepEqual(triggersOf('on: [push, pull_request]\n'), ['push', 'pull_request']);
    assert.deepEqual(triggersOf('on: push # every commit\n'), ['push']);
    assert.deepEqual(triggersOf('on:\n  - push\n  - workflow_dispatch\njobs:\n'), ['push', 'workflow_dispatch']);
    assert.deepEqual(triggersOf('on: { push: { tags: ["v*"] }, workflow_dispatch: {} }\n'), ['push', 'tags', 'workflow_dispatch']);
  });

  it('reads a tag trigger and a schedule as triggers too', () => {
    const text = 'on:\n  push:\n    tags: ["v*"]\n  schedule:\n    - cron: "0 3 * * *"\n  workflow_dispatch:\n    inputs:\n      tag:\n        required: true\n';
    assert.deepEqual(triggersOf(text), ['push', 'schedule', 'workflow_dispatch']);
  });
});

describe('no workflow starts by itself', () => {
  const files = readdirSync(WORKFLOWS).filter((file) => /\.ya?ml$/.test(file));

  it('finds the workflows', () => {
    assert.ok(files.length > 0, 'no workflow was read — the test is looking in the wrong place');
  });

  for (const file of files) {
    it(`${file} keeps no build on GitHub`, () => {
      // ⛔ The owner, 2026-12-05: no installer on GitHub, ever: not a release
      // asset (published or draft), not an Actions artifact, nothing a run
      // leaves behind. A workflow that builds the app builds and keeps nothing.
      const text = readFileSync(join(WORKFLOWS, file), 'utf8');
      const code = text
        .split(/\r?\n/)
        .filter((line) => !line.trimStart().startsWith('#'))
        .join('\n');
      const kept = keepsABuild(code);
      assert.deepEqual(kept, [], `${file} keeps a build on GitHub: ${kept.join('; ')}`);
    });

    it(`${file} starts only as allowed`, () => {
      const text = readFileSync(join(WORKFLOWS, file), 'utf8');
      const triggers = triggersOf(text);
      if (file === 'ci.yml') {
        // Every push to a branch, every pull request, and by hand: CI on GitHub's free runners.
        assert.deepEqual(triggers, ['push', 'pull_request', BY_HAND], `${file} starts on ${triggers.join(', ')}`);
        assert.match(text, /^\s+push\s*:\s*\r?\n\s+branches\s*:/m, `${file}'s push must be filtered to branches`);
        // A `branches` filter is what keeps a pushed tag from starting it; never a `tags` filter.
        assert.doesNotMatch(text, /^\s+tags\s*:/m, `${file} must not start on a tag`);
        // A push runs all three systems; one alone only when a person picks it by hand
        // (the owner, 2026-12-06: "next time … that all 3 run instead of just running the macOS runner").
        assert.match(text, /fromJSON\('\["windows-latest","macos-latest","ubuntu-22\.04"\]'\)/, `${file} must run Windows, macOS and Linux`);
        assert.match(text, /^\s+default:\s*all\s*$/m, `${file}'s by-hand choice must default to all three`);
        return;
      }
      assert.deepEqual(
        triggers,
        [BY_HAND],
        `${file} starts on ${triggers.filter((event) => event !== BY_HAND).join(', ') || 'nothing'}: only ${BY_HAND} is allowed`,
      );
    });
  }
});
