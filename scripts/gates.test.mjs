/**
 * ⛔ The gate list's own test (`scripts/lib/gates.mjs`): the one list both CI
 * legs read. Run with `node --test`.
 *
 * Two readers must agree, three times over here: the two legs (one list), the
 * timed-budget filter and the workflow that splits its tests the same way,
 * and the lines a run prints and the fleet's report tool that reads them
 * (`C:\Users\miken\.claude\ci-gates.mjs`: the owner's gate-by-gate report).
 */

import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { ROOT } from './lib/common.mjs';
import {
  failureExcerpt,
  gateLine,
  GATES,
  gatesFor,
  linuxStep,
  onlyFrom,
  passed,
  summaryLine,
  TIMED,
} from './lib/gates.mjs';

/**
 * The fleet report tool's own patterns for this repository's lines, copied
 * from `ci-gates.mjs` (its header names Sourcerer's form): a gate that
 * started, one that passed or failed, one that skipped, and the summary.
 */
const STARTED = /^▶ (.+?) … ?$/;
const DONE = /^\s*[✓✔✗✘]\s*(pass|FAIL)\s+(\S.*?)\s+([\d.]+)s\s*$/;
const SKIP = /^\s*(ok|FAIL|skip)\s{2,}(\S.*?)\s{2,}([\d.]+)s\b/;
const SUMMARY = /^(ci:(local|linux):|All .*\bpass|Linux gates FAILED|✓ All checks|.*\bgate\(s\) red\b)/;

describe('the gate list', () => {
  it('names every gate once', () => {
    const names = GATES.map((gate) => gate.name);
    assert.deepEqual([...new Set(names)], names);
  });

  it('runs only scripts that exist', () => {
    for (const gate of GATES) {
      const script = /^(?:node|bash) (?:--test )?"?((?:scripts|docs|tests)\/[\w./-]+\.(?:mjs|sh))/.exec(gate.cmd)?.[1];
      // A gate of the interface's runs in its own folder.
      const base = gate.in === 'ui' ? join(ROOT, 'apps', 'freally-ui') : ROOT;
      if (script) assert.ok(existsSync(join(base, script)), `${gate.name}: ${script} is missing`);
    }
  });

  it('gives each leg its own gates, and both the shared ones', () => {
    const host = gatesFor('host').map((gate) => gate.name);
    const linux = gatesFor('linux').map((gate) => gate.name);
    // Judged once, on this machine: the whole dependency graph, and git's own list of files.
    for (const name of ['rust: cargo-deny', 'rust: cargo-deny (src-tauri)', 'zero AI (dependencies)', 'contact (freallyproducts@gmail.com)']) {
      assert.ok(host.includes(name), name);
      assert.ok(!linux.includes(name), `${name} is not the Linux leg's`);
    }
    // Only Linux can run its own change journal.
    assert.ok(linux.includes('linux: journal smoke (inotify, fanotify)'));
    assert.ok(!host.includes('linux: journal smoke (inotify, fanotify)'));
    // The app shell is checked on BOTH: each leg sees only its own `cfg` branches.
    for (const name of ['rust: clippy (src-tauri)', 'rust: test (src-tauri)', 'rust: nextest', 'ui: tauri build', 'ui: Freally plot kit'])
      assert.ok(host.includes(name) && linux.includes(name), name);
  });

  it('runs the timed budgets last and alone, with the filter the workflow uses', () => {
    const timed = GATES.filter((gate) => gate.timed);
    assert.deepEqual(timed.map((gate) => gate.name), ['rust: timed budgets']);
    assert.equal(GATES.at(-1), timed[0], 'the timed gate is the list’s last');
    assert.ok(timed[0].cmd.includes(`-E "${TIMED}"`));
    assert.ok(GATES.find((gate) => gate.name === 'rust: nextest').cmd.includes(`-E "not (${TIMED})"`));
    // The workflow kept as a reference splits its tests by the same expression.
    const workflow = readFileSync(join(ROOT, '.github', 'workflows', 'ci.yml'), 'utf8');
    assert.ok(workflow.includes(TIMED), 'ci.yml no longer names the same timed tests');
  });

  it('leaves the slow build out of --no-build, and nothing else', () => {
    const all = gatesFor('host').map((gate) => gate.name);
    const quick = gatesFor('host', { noBuild: true }).map((gate) => gate.name);
    assert.deepEqual(all.filter((name) => !quick.includes(name)), ['ui: tauri build']);
  });

  it('runs only the gates named, and refuses a name that is no gate', () => {
    // In the list's own order, whatever order they were asked for in.
    assert.deepEqual(
      gatesFor('host', { only: ['rust: fmt', 'ui: vitest unit'] }).map((gate) => gate.name),
      ['ui: vitest unit', 'rust: fmt'],
    );
    assert.throws(() => gatesFor('host', { only: ['rust: fmtt'] }), /no host gate named "rust: fmtt"/);
    // A gate of the other leg is no gate of this one: never an empty run that reads as green.
    assert.throws(() => gatesFor('linux', { only: ['rust: cargo-deny'] }), /no linux gate named/);
  });

  it('reads --only= whole, a comma inside a gate’s own name included', () => {
    assert.equal(onlyFrom(['--no-build']), null);
    assert.deepEqual(onlyFrom(['--only=rust: fmt,ui: vitest unit']), ['rust: fmt', 'ui: vitest unit']);
    assert.deepEqual(
      onlyFrom(['--only=linux: journal smoke (inotify, fanotify),rust: fmt']),
      ['linux: journal smoke (inotify, fanotify)', 'rust: fmt'],
    );
    assert.deepEqual(onlyFrom(['--only=nonsense, rust: fmt']), ['nonsense', 'rust: fmt']);
  });
});

describe('what a gate’s run says', () => {
  it('calls a gate that says it skipped a skip, never a quiet pass', () => {
    assert.deepEqual(passed('all good\n'), { status: 'pass', notes: [] });
    const skipped = passed('building…\ne2e-app: SKIPPED — Windows only (this is linux)\n');
    assert.equal(skipped.status, 'skip');
    assert.deepEqual(skipped.notes, ['e2e-app: SKIPPED — Windows only (this is linux)']);
    // A tool's own per-test word is not the gate skipping.
    assert.equal(passed('test result: ok. 3 passed; 0 failed; 1 SKIPPED\n').status, 'pass');
  });

  it('keeps each failing test’s own output, then the tail', () => {
    const lines = [
      'running 3 tests',
      '---- lens::reads_png stdout ----',
      'thread panicked at src/image.rs:10',
      'left: 4, right: 5',
      '',
      'failures:',
      '    lens::reads_png',
      ...Array.from({ length: 80 }, (_, i) => `noise ${i}`),
    ];
    const excerpt = failureExcerpt(lines, 5);
    assert.match(excerpt, /---- lens::reads_png stdout ----\nthread panicked at src\/image\.rs:10\nleft: 4, right: 5/);
    assert.ok(excerpt.endsWith('noise 75\nnoise 76\nnoise 77\nnoise 78\nnoise 79'));
    assert.ok(!excerpt.includes('noise 10'));
  });

  it('prints lines the fleet’s report tool reads: started, passed, failed, skipped, the summary', () => {
    assert.ok(STARTED.test('▶ rust: clippy … '), 'a gate that started');
    const pass = DONE.exec(gateLine('rust: clippy (src-tauri)', 'pass', 465.31));
    assert.deepEqual(pass?.slice(1), ['pass', 'rust: clippy (src-tauri)', '465.3']);
    const fail = DONE.exec(gateLine('ui: vitest unit', 'fail', 22));
    assert.deepEqual(fail?.slice(1), ['FAIL', 'ui: vitest unit', '22.0']);
    const skip = SKIP.exec(gateLine('linux: journal smoke (inotify, fanotify)', 'skip', 3.2));
    assert.deepEqual(skip?.slice(1), ['skip', 'linux: journal smoke (inotify, fanotify)', '3.2']);

    const results = [
      { name: 'rust: fmt', status: 'pass' },
      { name: 'rust: clippy', status: 'fail' },
      { name: 'linux: journal smoke (inotify, fanotify)', status: 'skip' },
    ];
    const summary = summaryLine('local', results, 23.46);
    assert.equal(
      summary,
      'ci:local: 2 of 3 gates green · 23.5 min · skipped: linux: journal smoke (inotify, fanotify) · red: rust: clippy',
    );
    assert.ok(SUMMARY.test(summary));
    assert.equal(/([\d.]+)\s*min/.exec(summary)?.[1], '23.5');
  });

  it('writes the same lines from inside the container', () => {
    const gate = GATES.find((g) => g.name === 'rust: clippy (src-tauri)');
    const step = linuxStep(gate);
    assert.ok(step.startsWith("echo '▶ rust: clippy (src-tauri) …'; "));
    assert.ok(step.includes('cd /build/apps/freally-ui/src-tauri && cargo clippy --all-targets --locked -- -D warnings'));
    // The three outcomes, in `gateLine`'s own shapes (bash fills in the seconds).
    assert.ok(step.includes(`printf '  %s  %-24s %s.0s\\n' '✓ pass' 'rust: clippy (src-tauri)'`));
    assert.ok(step.includes(`printf '  %s  %-24s %s.0s\\n' '✗ FAIL' 'rust: clippy (src-tauri)'`));
    assert.ok(step.includes(`printf '  skip    %-24s  %s.0s\\n' 'rust: clippy (src-tauri)'`));
    // What bash prints for 465 seconds reads back as the report tool expects.
    assert.deepEqual(DONE.exec('  ✓ pass  rust: clippy (src-tauri) 465.0s')?.slice(1), ['pass', 'rust: clippy (src-tauri)', '465.0']);
    assert.ok(step.includes('FAILED=1'));
  });
});
