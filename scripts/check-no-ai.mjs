#!/usr/bin/env node
/**
 * ⛔ **Zero AI** (the charter; the owner: *"ensure that none of these apps uses
 * ai for the entire project"*). No ML, neural-network or LLM code, no models,
 * weights or datasets, no ML crates or packages, no cloud AI service. The
 * README promises *"No telemetry, no AI services, no account"*, and
 * The owner's rule: no AI anywhere in the product (the AGPL, since 2026-12-04,
 * cannot itself forbid training on the code). Every lens is
 * classic code: bigram MinHash, EBU R128 measurement, header reading.
 *
 * This fails the run when any dependency carries a banned name: every package
 * of the Rust workspace's graph and of the app shell's
 * (`apps/freally-ui/src-tauri`, which is outside the workspace), for every
 * target and every feature (`cargo metadata`), and every package the
 * interface's lockfile names (`apps/freally-ui/pnpm-lock.yaml`).
 *
 * ⛔ Never an allow-list: there is none, and a build is never let through by
 * adding one. `wasmtime` is the custom-extractor host's sandbox, not ML, and
 * carries no banned name.
 *
 * Usage: node scripts/check-no-ai.mjs [--cargo <manifest folder>]… [--pnpm <lockfile>]…
 *   with neither, this repository's two graphs and its lockfile.
 */

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT } from './lib/common.mjs';

const TOOL = 'check-no-ai';

/** The banned names: `*` stands for anything, and nothing else is a wildcard. */
export const BANNED = {
  cargo: [
    'onnx*',
    'ort',
    'tract*',
    'candle*',
    'burn*',
    'tch',
    'tensorflow*',
    'tflite*',
    'llama*',
    'whisper*',
    'openai*',
    'anthropic*',
    'rust-bert',
    'fastembed',
    'tokenizers',
  ],
  npm: ['@tensorflow/*', 'onnxruntime*', '@xenova/*', 'openai', '@anthropic-ai/*'],
};

const matcher = (pattern) =>
  new RegExp(`^${pattern.replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*')}$`);
const MATCHERS = Object.fromEntries(
  Object.entries(BANNED).map(([kind, patterns]) => [kind, patterns.map((p) => [p, matcher(p)])]),
);

/** The pattern that bans `name` among the `kind` of packages (`cargo` or `npm`), or null. */
export const bannedBy = (name, kind) =>
  MATCHERS[kind].find(([, pattern]) => pattern.test(name))?.[0] ?? null;

/** Every package of the graph `cargo metadata` resolves for the manifest in `dir`, by name. */
export function cargoPackages(dir) {
  const metadata = JSON.parse(
    execFileSync('cargo', ['metadata', '--format-version', '1', '--locked'], {
      cwd: dir,
      encoding: 'utf8',
      maxBuffer: 2 ** 28,
      stdio: ['ignore', 'pipe', 'pipe'],
    }),
  );
  return [...new Set(metadata.packages.map((pkg) => pkg.name))].sort();
}

/** Every package a pnpm lockfile's `packages:` and `snapshots:` name, by name. */
export function pnpmPackages(lock) {
  const names = new Set();
  let within = false;
  for (const line of lock.split(/\r?\n/)) {
    if (/^\S/.test(line)) within = /^(packages|snapshots):/.test(line);
    else if (within) {
      // `  '@scope/name@1.2.3(peer@4)':` or `  name@1.2.3:`; a scope's `@` is the first character.
      const key = /^ {2}'?(@?[^@'\s]+)@/.exec(line)?.[1];
      if (key) names.add(key);
    }
  }
  return [...names].sort();
}

if (argv[1] === fileURLToPath(import.meta.url)) {
  const given = (flag) => argv.flatMap((arg, at) => (arg === flag ? [argv[at + 1]] : []));
  const chosen = given('--cargo').length + given('--pnpm').length > 0;
  const manifests = chosen ? given('--cargo') : [ROOT, join(ROOT, 'apps', 'freally-ui', 'src-tauri')];
  const lockfiles = chosen ? given('--pnpm') : [join(ROOT, 'apps', 'freally-ui', 'pnpm-lock.yaml')];
  const where = (path) => relative(ROOT, path).replace(/\\/g, '/') || '.';

  const problems = [];
  let crates = 0;
  let packages = 0;
  for (const dir of manifests) {
    let names;
    try {
      names = cargoPackages(dir);
    } catch (error) {
      console.error(`${TOOL}: COULD NOT RUN cargo metadata in ${where(dir)}: ${String(error.stderr ?? error.message).trim()}`);
      exit(1);
    }
    crates += names.length;
    for (const name of names) {
      const pattern = bannedBy(name, 'cargo');
      if (pattern) problems.push(`${name} (${where(dir)}): banned by \`${pattern}\``);
    }
  }
  for (const file of lockfiles) {
    const names = pnpmPackages(readFileSync(file, 'utf8'));
    packages += names.length;
    for (const name of names) {
      const pattern = bannedBy(name, 'npm');
      if (pattern) problems.push(`${name} (${where(file)}): banned by \`${pattern}\``);
    }
  }
  if (crates + packages === 0) {
    console.error(`${TOOL}: no dependency was read — the gate is looking in the wrong place`);
    exit(1);
  }
  if (problems.length) {
    console.error(`${TOOL}: an AI or ML dependency (${problems.length}); the charter allows none:`);
    for (const problem of problems) console.error(`  - ${problem}`);
    exit(1);
  }
  console.log(`${TOOL}: ${crates} crates and ${packages} packages, no AI or ML among them`);
}
