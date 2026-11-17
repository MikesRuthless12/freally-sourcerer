#!/usr/bin/env node
/**
 * The app leg's coverage list (`apps/freally-ui/e2e/app/coverage.json`;
 * Build 4, TASK-005): every feature of the app, each tagged `@<id>` by a spec
 * of the app leg, or listed by hand with why no machine can prove it.
 *
 * - Before a run (no arguments): every feature has a spec that tags it (or a
 *   reason it is by hand), and every tag a spec uses names a listed feature.
 * - After a whole run (`--report <playwright json>`): every feature a passed
 *   test. A skipped test is a hole, never a pass.
 *
 * ⛔ The owner (2026-10-24): *"a feature with no spec is a hole to close,
 * never a silent pass"*.
 */

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';

const TOOL = 'check-app-coverage';
const DIR = join(ROOT, 'apps', 'freally-ui', 'e2e', 'app');

/**
 * The tags in a test title: each whole `@<id>`, so `@view-details` is never
 * `@view` (Build 4 closeout's code review: a feature was credited by any
 * passed test whose tag began with its id).
 */
export function titleTags(title) {
  return new Set([...` ${title}`.matchAll(/\s@([a-z][a-z0-9-]*)(?![a-z0-9-])/g)].map((m) => m[1]));
}

/**
 * A spec's tags, from its test titles alone: a comment's `@see` is no tag
 * (the same review: one would have failed the list as a feature unknown).
 */
export function tagsInSpec(text) {
  const titles = [...text.matchAll(/\btest(?:\.(?:only|skip|fixme|fail))?\(\s*(["'`])((?:\\.|(?!\1)[^\\])*)\1/g)];
  return new Set(titles.flatMap((m) => [...titleTags(m[2])]));
}

function main() {
  const list = JSON.parse(readFileSync(join(DIR, 'coverage.json'), 'utf8'));
  const byHand = list.byHand ?? {};
  const problems = [];

  const ids = list.features.map((f) => f.id);
  for (const id of new Set(ids.filter((id, i) => ids.indexOf(id) !== i))) problems.push(`${id}: listed twice`);
  for (const f of list.features) {
    if (!/^[a-z][a-z0-9-]*$/.test(f.id ?? '')) problems.push(`${JSON.stringify(f.id)}: not a feature id`);
    if (!f.what) problems.push(`${f.id}: says nothing of what it is`);
  }

  /** Each spec file's tags, from its test titles. */
  const specs = readdirSync(DIR).filter((f) => f.endsWith('.spec.ts'));
  const tagsIn = new Map(specs.map((file) => [file, tagsInSpec(readFileSync(join(DIR, file), 'utf8'))]));
  const tagged = new Set([...tagsIn.values()].flatMap((tags) => [...tags]));
  for (const f of list.features)
    if (!tagged.has(f.id) && !(f.id in byHand)) problems.push(`${f.id}: no spec tags @${f.id}, and it is not listed by hand`);
  for (const [file, tags] of tagsIn)
    for (const tag of tags) if (!ids.includes(tag)) problems.push(`${file}: @${tag} names no listed feature`);
  for (const id of Object.keys(byHand)) if (!ids.includes(id)) problems.push(`byHand: ${id} is no listed feature`);

  // After a whole run: every feature a passed test.
  const at = argv.indexOf('--report');
  if (at > 0) {
    const report = JSON.parse(readFileSync(argv[at + 1], 'utf8'));
    /** Every test's title and whether it passed (a skip is no pass). */
    const results = [];
    const walk = (suite) => {
      for (const spec of suite.specs ?? [])
        for (const t of spec.tests ?? []) results.push({ title: spec.title, passed: t.status === 'expected' && !(t.results ?? []).some((r) => r.status === 'skipped') });
      for (const inner of suite.suites ?? []) walk(inner);
    };
    for (const suite of report.suites ?? []) walk(suite);
    for (const f of list.features) {
      if (f.id in byHand) continue;
      const mine = results.filter((r) => titleTags(r.title).has(f.id));
      if (mine.length === 0) problems.push(`${f.id}: no test of it ran`);
      else if (!mine.some((r) => r.passed)) problems.push(`${f.id}: no test of it passed`);
    }
  }

  // What is known to do nothing yet, said every run, never hidden: each with where it is built or removed.
  for (const [what, why] of Object.entries(list.knownUnwired ?? {})) console.log(`  ⚠ known unwired: ${what} — ${why}`);

  if (problems.length > 0) {
    console.error(`${TOOL}: ${problems.length} problem(s)`);
    for (const p of problems) console.error(`  ✗ ${p}`);
    exit(1);
  }
  console.log(
    `${TOOL}: ${list.features.length} features, ${list.features.length - Object.keys(byHand).length} tagged by a spec, ${Object.keys(byHand).length} by hand${at > 0 ? '; every one a passed test' : ''}`,
  );
}

if (argv[1] === fileURLToPath(import.meta.url)) main();
