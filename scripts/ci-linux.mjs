#!/usr/bin/env node
/**
 * Every Linux gate, in Docker Desktop — THE PHASE CLOSEOUT step 5. The list is
 * `scripts/lib/gates.mjs`, the same one `ci-local.mjs` runs on this machine.
 * Freally Flipcopy's `scripts/ci-linux.mjs`, in this repository's shape.
 *
 *   npm run ci:linux                     every Linux gate
 *   npm run ci:linux -- --only=<a>,<b>   only those (the red ones, by themselves)
 *   npm run ci:linux -- --no-build       skip the slow app build
 *   npm run ci:linux -- --rebuild        rebuild the image first
 *
 * ⛔⛔ **The host tree is mounted READ-ONLY and copied in.** A container's
 * install once replaced another Freally repo's `.bin` shims through a writable
 * mount; nothing here can write to the working tree.
 *
 * ⛔ **Memory capped with swap disabled** (`--memory 7424m --memory-swap
 * 7424m`: the fleet's 7.25 GB, so two runs can share the machine): a build
 * that would exhaust the host fails here instead. `SOURCERER_CI_LINUX_MEM`,
 * `SOURCERER_CI_LINUX_CPUS` and `CARGO_BUILD_JOBS` override.
 *
 * ⛔ **Never beside `ci:local`**: together they ran the owner's machine out of
 * memory. This refuses to start while this repository's `ci:local` is running.
 *
 * ▶ **Offline compile.** The shared report crate lives in a private repository
 * the container has no credentials for, so the host vendors every crate of
 * both graphs first (the workspace's and the app shell's) and the container
 * builds from that snapshot with the network off for cargo.
 */

import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { argv, env, exit, platform } from 'node:process';

import { exitOf, ROOT } from './lib/common.mjs';
import {
  gatesFor,
  linuxStep,
  loadVolume,
  onlyFrom,
  stampVolume,
  VENDOR_STAMP,
} from './lib/gates.mjs';

const TOOL = 'ci:linux';
const rebuild = argv.includes('--rebuild');
const noBuild = argv.includes('--no-build');
const MEMORY = env.SOURCERER_CI_LINUX_MEM ?? '7424m';
const CPUS = env.SOURCERER_CI_LINUX_CPUS ?? '12';
/** rustc jobs apart from the CPUs: each costs memory the cap may not have. */
const JOBS = env.CARGO_BUILD_JOBS ?? '6';
const CONTAINER = 'freally-sourcerer-ci-linux';

const sha256 = (data) => createHash('sha256').update(data).digest('hex');
const run = (cmd, args, opts = {}) =>
  spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 512 * 1024 * 1024, ...opts });

function fail(message) {
  console.error(`${TOOL}: ${message}`);
  exit(1);
}

/** A command whose output is shown as it arrives and kept: its status and what it printed. */
function streamed(cmd, args, opts = {}) {
  return new Promise((resolve) => {
    const child = spawn(cmd, args, { ...opts, stdio: ['ignore', 'pipe', 'inherit'] });
    let stdout = '';
    child.stdout.setEncoding('utf8');
    child.stdout.on('data', (chunk) => {
      stdout += chunk;
      process.stdout.write(chunk);
    });
    child.on('error', (error) => resolve({ status: 1, stdout: `${stdout}\n${error.message}` }));
    child.on('close', (status) => resolve({ status: status ?? 1, stdout }));
  });
}

let gates;
try {
  gates = gatesFor('linux', { noBuild, only: onlyFrom(argv) });
} catch (error) {
  console.error(`${TOOL}: ${error.message}`);
  exit(2);
}

// ── Never beside ci:local, and never two of these ──────────────────────────
if (platform === 'win32') {
  const beside = run('powershell', [
    '-NoProfile',
    '-Command',
    `(Get-CimInstance Win32_Process -Filter "name='node.exe'" | Where-Object { $_.CommandLine -match 'ci-local\\.mjs' -and $_.CommandLine -match [regex]::Escape('${ROOT.replace(/'/g, "''")}') } | Measure-Object).Count`,
  ]).stdout?.trim();
  if (Number(beside) > 0)
    fail('this repository’s ci:local is running — one leg at a time (wait for it)');
}

if (run('docker', ['version', '--format', '{{.Server.Version}}']).status !== 0) {
  fail(
    'Docker is not running — start Docker Desktop and run this again (COULD NOT LAUNCH, not a pass)',
  );
}
if (run('docker', ['ps', '-q', '--filter', `name=^${CONTAINER}$`]).stdout?.trim())
  fail(`a ${CONTAINER} container is already running — one Linux run at a time`);

// ── The image, tagged by everything that goes into it ──────────────────────
const toolchain = /channel\s*=\s*"([^"]+)"/.exec(
  readFileSync(join(ROOT, 'rust-toolchain.toml'), 'utf8'),
)?.[1];
if (!toolchain) fail('could not read the Rust toolchain from rust-toolchain.toml');
// The same nextest on both legs: this machine's version, asked of it.
const nextest = /cargo-nextest ([\d.]+)/.exec(
  run('cargo', ['nextest', '--version']).stdout ?? '',
)?.[1];
if (!nextest) fail('cargo-nextest is not installed on this machine: its version is the image’s');
const dockerfile = readFileSync(join(ROOT, 'scripts', 'docker', 'linux-ci.Dockerfile'), 'utf8');
const IMAGE = `freally-sourcerer-ci-linux:${sha256(`${dockerfile}\n${toolchain}\n${nextest}`).slice(0, 12)}`;

if (rebuild || run('docker', ['image', 'inspect', IMAGE]).status !== 0) {
  console.log(
    `building ${IMAGE} (Rust ${toolchain}, nextest ${nextest}) — one time, several minutes …`,
  );
  const built = run(
    'docker',
    [
      'build',
      '-f',
      'scripts/docker/linux-ci.Dockerfile',
      '-t',
      IMAGE,
      '--build-arg',
      `RUST_TOOLCHAIN=${toolchain}`,
      '--build-arg',
      `NEXTEST_VERSION=${nextest}`,
      'scripts/docker',
    ],
    { cwd: ROOT, stdio: 'inherit' },
  );
  if (built.status !== 0) fail('the image did not build');
}

// ── The vendored crates, made on the host where the credentials are ────────
// Both graphs at once: the workspace's and the app shell's, which is outside
// it and has a lockfile of its own. Skipped when neither lockfile has changed
// since the last vendoring.
const TAURI = join('apps', 'freally-ui', 'src-tauri');
const vendor = join(ROOT, 'target', 'ci-linux-vendor');
const stampFile = join(vendor, VENDOR_STAMP);
const lockHash = sha256(
  readFileSync(join(ROOT, 'Cargo.lock')) + readFileSync(join(ROOT, TAURI, 'Cargo.lock')),
);
const configFile = join(vendor, 'source-config.toml');
if (
  !existsSync(configFile) ||
  !existsSync(stampFile) ||
  readFileSync(stampFile, 'utf8') !== lockHash
) {
  console.log('vendoring crates on the host (the container compiles offline) …');
  const vendored = run(
    'cargo',
    ['vendor', '--versioned-dirs', '--locked', '--sync', join(TAURI, 'Cargo.toml'), vendor],
    { cwd: ROOT },
  );
  if (vendored.status !== 0) fail(`cargo vendor failed:\n${vendored.stderr}`);
  writeFileSync(configFile, vendored.stdout.replace(/directory = ".*"/, 'directory = "/vendor"'));
  writeFileSync(stampFile, lockHash);
}

// ⚠ The vendored crates live in a Docker volume, loaded as one stream:
// bind-mounted from Windows, every cargo command walks hundreds of crates
// through Docker Desktop's file sharing (Flipcopy measured minutes). One tar
// stream into a volume takes seconds, and is redone only when a lockfile
// changes (the volume carries the same stamp as the vendor folder).
const VENDOR_VOLUME = 'freally-sourcerer-ci-linux-vendor';
const volumeStamp = run('docker', [
  'run',
  '--rm',
  '-v',
  `${VENDOR_VOLUME}:/v:ro`,
  IMAGE,
  'cat',
  `/v/${VENDOR_STAMP}`,
]).stdout?.trim();
if (volumeStamp !== lockHash) {
  console.log('loading the vendored crates into a Docker volume (once per lockfile) …');
  const tarBin =
    platform === 'win32' ? join(env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe') : 'tar';
  const pack = spawn(tarBin, ['-C', vendor, '-cf', '-', '.'], {
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const load = spawn(
    'docker',
    ['run', '--rm', '-i', '-v', `${VENDOR_VOLUME}:/v`, IMAGE, 'bash', '-c', loadVolume('/v')],
    { stdio: ['pipe', 'inherit', 'inherit'] },
  );
  pack.stdout.pipe(load.stdin);
  // A docker that ends early is reported by its exit code below, not by an
  // EPIPE thrown from the pipe (S-45).
  load.stdin.on('error', () => {});
  const [packed, loaded] = await Promise.all([exitOf(pack), exitOf(load)]);
  if (packed !== 0 || loaded !== 0)
    fail(`could not load the vendored crates (tar ${packed}, docker ${loaded})`);
  // ⛔ stamped only now, both ends of the stream having said it all went
  const stamped = run('docker', [
    'run',
    '--rm',
    '-v',
    `${VENDOR_VOLUME}:/v`,
    IMAGE,
    'bash',
    '-c',
    stampVolume('/v', lockHash),
  ]);
  if (stamped.status !== 0) fail(`could not stamp the vendored crates:\n${stamped.stderr}`);
}

/**
 * The working tree, copied from the read-only mount into `dest`. ⚠ The
 * gitignored planning papers are left out: nothing in the container reads
 * them, and they never leave this machine's own folders.
 */
const copyTree = (dest) =>
  [
    'tar -C /src',
    '--exclude=./target',
    '--exclude=./.git',
    '--exclude=./apps/freally-ui/node_modules',
    '--exclude=./apps/freally-ui/dist',
    '--exclude=./apps/freally-ui/src-tauri/target',
    '--exclude=./apps/freally-ui/e2e/.output',
    "--exclude='./*oadmap*'",
    "--exclude='./*uild-*rompts*'",
    '--exclude=./Live-To-Do-List.md',
    '--exclude=./HANDOFF.md',
    `-cf - . | tar -C ${dest} -xf -`,
  ].join(' ');

// ── node_modules, installed once per pnpm-lock.yaml ─────────────────────────
// Kept in a Docker volume, stamped like the vendored crates, and installed in
// a container of its own: the gate run only mounts it.
const UI = 'apps/freally-ui';
const NODE_VOLUME = 'freally-sourcerer-ci-linux-node-modules';
const PNPM_STORE = 'freally-sourcerer-ci-linux-pnpm-store:/root/.local/share/pnpm/store';
const pnpmLockHash = sha256(readFileSync(join(ROOT, UI, 'pnpm-lock.yaml')));
const nodeStamp = run('docker', [
  'run',
  '--rm',
  '-v',
  `${NODE_VOLUME}:/v:ro`,
  IMAGE,
  'cat',
  '/v/.pnpm-lock.sha256',
]).stdout?.trim();
if (nodeStamp !== pnpmLockHash) {
  console.log('installing node_modules into a Docker volume (once per pnpm-lock.yaml) …');
  const installed = run(
    'docker',
    [
      'run',
      '--rm',
      '--init',
      '-v',
      `${ROOT}:/src:ro`,
      '-v',
      `${NODE_VOLUME}:/build/${UI}/node_modules`,
      '-v',
      PNPM_STORE,
      '-e',
      'CI=true',
      IMAGE,
      'bash',
      '-c',
      [
        'set -eo pipefail',
        copyTree('/build'),
        `cd /build/${UI}`,
        'rm -f node_modules/.pnpm-lock.sha256',
        'pnpm install --frozen-lockfile',
        `echo ${pnpmLockHash} > node_modules/.pnpm-lock.sha256`,
      ].join('\n'),
    ],
    { stdio: 'inherit' },
  );
  if (installed.status !== 0) fail('pnpm install failed in the container');
}

// ── The gates, run inside ──────────────────────────────────────────────────
const script = [
  'set -o pipefail',
  copyTree('/build'),
  // Into cargo's home, not the tree's `.cargo/config.toml`: the tree stays
  // exactly as committed.
  'cat /vendor/source-config.toml >> "${CARGO_HOME:-$HOME/.cargo}/config.toml"',
  'SKIPS=0; RED=""',
  ...gates.map((gate) => linuxStep(gate)),
  'echo "RED=${RED#, }"',
  'exit ${FAILED:-0}',
].join('\n');

console.log(
  `\nLinux gates in ${IMAGE} — memory ${MEMORY} (swap off), ${CPUS} CPUs, ${JOBS} cargo jobs\n`,
);
const started = Date.now();
// ⚠ Streamed, not gathered: each gate's line is on screen (and in the log
// `ci-gates.mjs watch` reads) the moment the gate ends.
const result = await streamed(
  'docker',
  [
    'run',
    '--rm',
    '--init',
    '--name',
    CONTAINER,
    '--memory',
    MEMORY,
    '--memory-swap',
    MEMORY,
    '--cpus',
    CPUS,
    '-v',
    `${ROOT}:/src:ro`,
    '-v',
    `${VENDOR_VOLUME}:/vendor:ro`,
    // Kept between runs: the two build caches (the workspace's and the app
    // shell's, as on the host), pnpm's store, and the installed node_modules.
    '-v',
    'freally-sourcerer-ci-linux-target:/build/target',
    '-v',
    `freally-sourcerer-ci-linux-target-tauri:/build/${UI}/src-tauri/target`,
    '-v',
    PNPM_STORE,
    '-v',
    `${NODE_VOLUME}:/build/${UI}/node_modules`,
    '-e',
    `CARGO_BUILD_JOBS=${JOBS}`,
    '-e',
    'CARGO_INCREMENTAL=0',
    '-e',
    'CARGO_NET_OFFLINE=true',
    '-e',
    'CI=true',
    '-e',
    'CARGO_TERM_COLOR=never',
    IMAGE,
    'bash',
    '-c',
    script,
  ],
  { cwd: ROOT },
);

// The run's last line: the count and the minutes, as `ci-gates.mjs` reads it.
const minutes = ((Date.now() - started) / 60000).toFixed(1);
const out = result.stdout;
const red = /^RED=(.*)$/m.exec(out)?.[1]?.trim() ?? '';
const reds = red ? red.split(', ').length : 0;
const skipped = [...out.matchAll(/^ {2}skip {4}(.+?) {2,}[\d.]+s$/gm)].map(([, name]) => name.trim());
const ran = [...out.matchAll(/^ {2}(?:✓ pass|✗ FAIL|skip  ) /gm)].length;
console.log(
  `\n${TOOL}: ${ran - reds} of ${gates.length} gates green · ${minutes} min` +
    (skipped.length ? ` · skipped: ${skipped.join(', ')}` : '') +
    (red ? ` · red: ${red}` : '') +
    (ran < gates.length ? ` · ${gates.length - ran} did not run` : ''),
);
if (noBuild) console.log('note: --no-build skipped the app build. Run without it before a closeout.');
exit(result.status === 0 && ran === gates.length ? 0 : 1);
