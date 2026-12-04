/**
 * ⛔ The zero-AI gate's own test (`scripts/check-no-ai.mjs`). Run with
 * `node --test`.
 *
 * The charter: no ML, neural-network or LLM code, no models, no ML crates or
 * packages, no cloud AI service. The README promises *"no AI services"*, and
 * The owner's rule: no AI in the product (the AGPL cannot forbid training on the code). The gate reads every Rust and npm
 * dependency by name; this watches it refuse a banned one in a scratch copy
 * (a local crate that only carries the name: nothing is downloaded).
 */

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

import { bannedBy, pnpmPackages } from './check-no-ai.mjs';

const GATE = fileURLToPath(new URL('./check-no-ai.mjs', import.meta.url));

describe('the zero-AI gate', () => {
  it('bans the ML runtimes, model loaders and AI clients by name', () => {
    for (const crate of [
      'onnx',
      'onnxruntime',
      'ort',
      'tract-onnx',
      'candle-core',
      'burn',
      'burn-ndarray',
      'tch',
      'tensorflow',
      'tflite',
      'llama-cpp-2',
      'whisper-rs',
      'openai-api-rs',
      'anthropic',
      'rust-bert',
      'fastembed',
      'tokenizers',
    ])
      assert.notEqual(bannedBy(crate, 'cargo'), null, crate);
    for (const pkg of [
      '@tensorflow/tfjs',
      'onnxruntime-web',
      '@xenova/transformers',
      'openai',
      '@anthropic-ai/sdk',
    ])
      assert.notEqual(bannedBy(pkg, 'npm'), null, pkg);
  });

  it('lets through what only sounds alike: a sandbox, a sorter, a tokenizer of code', () => {
    // `wasmtime` is the custom-extractor host's sandbox, not ML.
    for (const crate of ['wasmtime', 'tantivy', 'symphonia', 'sort', 'portable-atomic', 'tchotchke', 'support', 'proc-macro2', 'tokenize'])
      assert.equal(bannedBy(crate, 'cargo'), null, crate);
    for (const pkg of ['svelte', '@tauri-apps/api', 'opener', 'typescript'])
      assert.equal(bannedBy(pkg, 'npm'), null, pkg);
  });

  it('reads every package a pnpm lockfile names, scoped or not', () => {
    const lock = [
      "lockfileVersion: '9.0'",
      '',
      'importers:',
      '  .:',
      '    dependencies:',
      "      '@tauri-apps/api':",
      '        specifier: ^2.1.1',
      '        version: 2.1.1',
      '',
      'packages:',
      '',
      "  '@tauri-apps/api@2.1.1':",
      '    resolution: {integrity: sha512-x}',
      '',
      '  glob@7.2.3:',
      '    resolution: {integrity: sha512-y}',
      '    deprecated: Old versions of glob are not supported',
      '',
      'snapshots:',
      '',
      "  '@sveltejs/vite-plugin-svelte@5.0.1(svelte@5.16.0)(vite@6.0.5)':",
      '    dependencies:',
      '      svelte: 5.16.0',
      '',
    ].join('\n');
    assert.deepEqual(pnpmPackages(lock), ['@sveltejs/vite-plugin-svelte', '@tauri-apps/api', 'glob']);
  });

  it('refuses a banned crate in a scratch copy, and passes the copy without it', () => {
    const dir = mkdtempSync(join(tmpdir(), 'check-no-ai-'));
    try {
      const crate = (name, deps = '') => {
        mkdirSync(join(dir, name, 'src'), { recursive: true });
        writeFileSync(
          join(dir, name, 'Cargo.toml'),
          `[package]\nname = "${name}"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n${deps}\n[workspace]\n`,
        );
        writeFileSync(join(dir, name, 'src', 'lib.rs'), '');
      };
      // A local crate that carries a banned name and nothing else.
      crate('ort');
      crate('with-it', 'ort = { path = "../ort" }\n');
      crate('without-it');
      // The gate reads a graph as it is locked (`--locked`), as the
      // repository's are: each scratch crate gets its lockfile first, made
      // offline (path crates only: nothing is downloaded).
      for (const name of ['with-it', 'without-it']) {
        const locked = spawnSync('cargo', ['generate-lockfile', '--offline'], {
          cwd: join(dir, name),
          encoding: 'utf8',
        });
        assert.equal(locked.status, 0, locked.stderr);
      }
      const lock = join(dir, 'pnpm-lock.yaml');
      writeFileSync(lock, "lockfileVersion: '9.0'\n\npackages:\n\n  svelte@5.16.0:\n    resolution: {integrity: sha512-z}\n");
      const run = (project) =>
        spawnSync(process.execPath, [GATE, '--cargo', join(dir, project), '--pnpm', lock], {
          encoding: 'utf8',
        });
      const red = run('with-it');
      assert.equal(red.status, 1, red.stdout + red.stderr);
      assert.match(red.stderr, /ort \(.*with-it.*\): banned by `ort`/);
      const green = run('without-it');
      assert.equal(green.status, 0, green.stdout + green.stderr);

      // …and a banned npm package, in a scratch lockfile.
      writeFileSync(lock, "lockfileVersion: '9.0'\n\npackages:\n\n  '@xenova/transformers@2.17.2':\n    resolution: {integrity: sha512-z}\n");
      const npmRed = run('without-it');
      assert.equal(npmRed.status, 1, npmRed.stdout + npmRed.stderr);
      assert.match(npmRed.stderr, /@xenova\/transformers \(.*pnpm-lock\.yaml\): banned by `@xenova\/\*`/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
