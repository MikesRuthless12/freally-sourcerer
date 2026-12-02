#!/usr/bin/env node
/**
 * ⛔ **The app leg** (`npm run test:e2e:app`; *THE RELEASE APP, END TO END*;
 * the owner, 2026-10-24; Build 4, TASK-005): the REAL app — the release
 * `freally-sourcerer.exe` a person runs, its WebView2 window, its bridge, and the
 * release `freally-indexd.exe` it starts — driven by Playwright over the Chrome
 * DevTools Protocol, every feature of the app, with the benchmarks where speed
 * is the feature. Freally MIDI Master's leg, ported (the owner, 2026-11-16:
 * *"do cdp like my other apps … and look at exactly how they do it"*). It runs
 * at every closeout, whole, as a step of its own.
 *
 *  1. refuses to run elevated (the leg never needs UAC), or beside itself;
 *  2. checks the coverage list before anything is built (`check-app-coverage.mjs`);
 *  3. builds the production interface and the release app **with the `e2e`
 *     feature** (the test doors, `src-tauri/src/e2e.rs`), then again without it
 *     — the shipped one checked to carry no door — and the release indexer;
 *  4. writes the fixtures (`target/e2e-app/fixtures/`, `lib/e2e-fixtures.mjs`):
 *     the one folder the scratch app indexes, so the owner's disks are never
 *     walked;
 *  5. starts a **portable copy** (`lib/cdp.mjs`: `portable.flag`, `Data/`
 *     beside it, `TEMP` and `TMP` in the leg's folder) with a DevTools port
 *     drawn fresh, driven only when the app's own process tree holds it;
 *  6. runs `apps/freally-ui/playwright.app.config.ts` against it, then the
 *     coverage verdict (every feature a passed test);
 *  6a. ⛔ times it: the whole leg's tests in under 15 minutes (owner,
 *     2026-10-25), measured and reported every run; over the budget is red;
 *  7. closes the window whatever happened, keeping `Data/` on a failure, and
 *     checks the owner's own profile was never touched.
 *
 * ⚠ It runs alone, never inside `ci:local`: it takes the screen and the real
 * mouse. Windows only (WebView2 speaks CDP; WKWebView and WebKitGTK do not):
 * elsewhere it prints SKIPPED, with why — never a silent pass.
 *
 * Usage: node scripts/e2e-app.mjs [--built] [--allow-uncovered] [-- playwright args]
 *   --built            the interface and both apps are already built (a rerun)
 *   --allow-uncovered  while the leg is being built: a feature with no spec is
 *                      said, not fatal. Never at a closeout.
 *   SOURCERER_BUILD_AFFINITY=<hex mask>  the cargo builds on those cores
 *                      (`FFFF0000`: the efficiency cores of this machine)
 */

import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { argv, env, exit, pid, platform } from 'node:process';

import { portableCopy, releaseApp, shellTargetDir, targetDir } from './lib/cdp.mjs';
import { onCores } from './lib/cores.mjs';
import { playwrightCli } from './lib/playwright.mjs';
import { ROOT } from './lib/common.mjs';
import { writeFixtures } from './lib/e2e-fixtures.mjs';

const TOOL = 'e2e-app';
const UI = join(ROOT, 'apps', 'freally-ui');
const SHELL = join(UI, 'src-tauri');
/** The whole leg's tests, at most (owner, 2026-10-25): fifteen minutes. */
const BUDGET_MS = 15 * 60_000;
/** A sentence only the e2e build holds (`src-tauri/src/e2e.rs`, `MARK`). */
const DOOR_MARK = "the app leg's own door, never in a shipped build";

// ⛔ A skipped leg is printed, never silent.
if (platform !== 'win32') {
  console.log(
    `${TOOL}: SKIPPED — the app leg drives the real app over WebView2's CDP, on Windows only (this is ${platform}); the macOS and Linux windows are checked by hand (Live-To-Do-List.md) and their engine by the WebKit leg at the RC mark`,
  );
  exit(0);
}

const ps = (command) =>
  (
    spawnSync('powershell', ['-NoProfile', '-Command', command], {
      encoding: 'utf8',
      windowsHide: true,
    }).stdout ?? ''
  ).trim();

/**
 * ⛔ **No window but the app's own** (owner, 2026-11-17: *"don't open up
 * console windows with the app"*): the indexer is a console program, and
 * started without `CREATE_NO_WINDOW` Windows gave it a console window beside
 * the app, titled with its path; closing that window ended the indexer and
 * hung the app. Every visible top-level window named for the indexer, now.
 */
const indexerWindows = () =>
  ps(
    [
      'Add-Type -Namespace Leg -Name Windows -MemberDefinition @"',
      'public delegate bool Each(System.IntPtr w, System.IntPtr l);',
      '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool EnumWindows(Each f, System.IntPtr l);',
      '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr w);',
      '[System.Runtime.InteropServices.DllImport("user32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)] public static extern int GetWindowText(System.IntPtr w, System.Text.StringBuilder s, int n);',
      '"@',
      '$titles = New-Object System.Collections.Generic.List[string]',
      '[Leg.Windows]::EnumWindows({ param($w, $l) if ([Leg.Windows]::IsWindowVisible($w)) { $s = New-Object System.Text.StringBuilder 512; [void][Leg.Windows]::GetWindowText($w, $s, 512); if ($s.ToString() -match "freally-indexd") { $titles.Add($s.ToString()) } }; $true }, [System.IntPtr]::Zero) | Out-Null',
      '$titles -join "`n"',
    ].join('\n'),
  )
    .split('\n')
    .filter(Boolean);

/**
 * The app at `pid` closed as a person closes it (its windows asked to close, never ended by
 * force), then every indexer started from `appDir` checked gone. `null` when both are so; else
 * what was left. ⚠ Only this copy's indexer, by its path: never another app's or the owner's.
 */
async function closesWithItsIndexer(pid, appDir) {
  const quoted = appDir.replaceAll("'", "''");
  const indexers = () =>
    ps(
      // StartsWith, not -like: `[` and `]` in a path are wildcards to -like (S-41).
      `Get-CimInstance Win32_Process -Filter "Name='freally-indexd.exe'" | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith('${quoted}\\', [StringComparison]::OrdinalIgnoreCase) } | ForEach-Object { $_.ProcessId }`,
    )
      .split(/\s+/)
      .filter(Boolean);
  const alive = (id) => {
    try {
      process.kill(Number(id), 0);
      return true;
    } catch {
      return false;
    }
  };
  if (indexers().length === 0) return 'no indexer of this copy was running before the close';
  spawnSync('taskkill', ['/PID', String(pid)], { stdio: 'ignore', windowsHide: true });
  for (const deadline = Date.now() + 15_000; alive(pid) && Date.now() < deadline; )
    await new Promise((resolve) => setTimeout(resolve, 200));
  if (alive(pid)) return 'the app did not close when its window was asked to';
  for (const deadline = Date.now() + 10_000; indexers().length > 0 && Date.now() < deadline; )
    await new Promise((resolve) => setTimeout(resolve, 250));
  const left = indexers();
  return left.length === 0 ? null : `the app closed and its indexer ran on (pid ${left.join(', ')})`;
}

/** A gate's line, as the fleet's CI report reads it (`ci-gates.mjs`). */
const gateLine = (name, ok, seconds) =>
  console.log(`▶ ${name} … ${ok ? 'pass' : 'fail'} (${seconds.toFixed(1)}s)`);

/** One build step, run through the shell, its output shown; the leg stops if it fails. */
function step(label, command, cwd, { cores = false } = {}) {
  // ⛔ Through `onCores`, never `start /wait` alone: that always exits 0, and
  // a failed build would go on with a stale binary (found 2026-11-16).
  const line = cores ? onCores(command, env.SOURCERER_BUILD_AFFINITY ?? '', 'belownormal') : command;
  console.log(`▶ ${label} …`);
  const began = Date.now();
  const run = spawnSync(line, { cwd, stdio: 'inherit', shell: true, windowsHide: true });
  const ok = !run.error && run.status === 0;
  gateLine(label, ok, (Date.now() - began) / 1000);
  if (!ok) {
    console.error(`${TOOL}: ${label} failed${run.error ? `: ${run.error.message}` : ''}`);
    exit(1);
  }
}

// 1. Never elevated, never twice at once.
if (
  ps(
    '([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)',
  ) === 'True'
) {
  console.error(`${TOOL}: refusing to run elevated — the leg never needs UAC`);
  exit(1);
}
const legDir = join(targetDir(), TOOL);
mkdirSync(legDir, { recursive: true });
// A window a stopped run's restart left behind is not this run's.
rmSync(join(legDir, 'app.json'), { force: true });
const lock = join(legDir, 'leg.pid');
const holder = existsSync(lock) ? Number(readFileSync(lock, 'utf8')) : 0;
const running = (id) => {
  try {
    process.kill(id, 0);
    return true;
  } catch {
    return false;
  }
};
if (holder && holder !== pid && running(holder)) {
  console.error(`${TOOL}: another app leg is running (node ${holder}) — wait for it`);
  exit(1);
}
writeFileSync(lock, String(pid));
process.on('exit', () => rmSync(lock, { force: true }));

// 2. The coverage list, before anything is built. A focused rerun (a spec,
// `--grep`, a project) is not the whole leg: no coverage verdict on it.
const OWN = ['--', '--built', '--allow-uncovered', '--showcase'];
const extra = argv.slice(2).filter((a) => !OWN.includes(a));
// `--showcase` (`npm run showcase`, Build 5.9, TASK-031): the feature videos, filmed in the
// SHIPPED app (no test door) on this leg's scratch profile and fixtures, by the tours of
// `playwright.showcase.config.ts`; no coverage verdict, no budget.
const SHOWCASE = argv.includes('--showcase');
const whole = !SHOWCASE && extra.length === 0;
const lenient = argv.includes('--allow-uncovered');
if (whole) {
  const began = Date.now();
  const listed = spawnSync('node', [join('scripts', 'check-app-coverage.mjs')], {
    cwd: ROOT,
    stdio: 'inherit',
    windowsHide: true,
  });
  gateLine('the coverage list', listed.status === 0, (Date.now() - began) / 1000);
  if (listed.status !== 0 && !lenient) exit(1);
}

// 3. The builds.
const built = join(legDir, 'build');
mkdirSync(built, { recursive: true });
const e2eExe = join(built, 'freally-sourcerer.exe');
const shipped = join(shellTargetDir(), 'release', 'freally-sourcerer.exe');
const indexer = join(targetDir(), 'release', 'freally-indexd.exe');
if (!argv.includes('--built')) {
  step('the production interface', 'pnpm run build', UI);
  // `tauri/custom-protocol` is what `tauri build` turns on: the page is the
  // built interface, never the dev server's address.
  step(
    'the release app, with the test doors',
    'cargo build --release --features "e2e tauri/custom-protocol"',
    SHELL,
    { cores: true },
  );
  copyFileSync(shipped, e2eExe);
  step(
    'the release app again, without them',
    'cargo build --release --features tauri/custom-protocol',
    SHELL,
    { cores: true },
  );
  step('the release indexer', 'cargo build --release -p freally-indexd', ROOT, { cores: true });
}
for (const [file, what] of [
  [e2eExe, 'the e2e app'],
  [shipped, 'the shipped app'],
  [indexer, 'the release indexer'],
])
  if (!existsSync(file)) {
    console.error(`${TOOL}: ${what} is not built (${file}): run without --built`);
    exit(1);
  }
if (!readFileSync(e2eExe).includes(DOOR_MARK)) {
  console.error(`${TOOL}: the e2e app has no test door — its feature did not build`);
  exit(1);
}
// ⛔ No door in what ships.
if (readFileSync(shipped).includes(DOOR_MARK)) {
  console.error(`${TOOL}: the shipped app carries a test door (${DOOR_MARK})`);
  exit(1);
}
console.log(`  no test door in the shipped app`);

// 4. The fixtures: the one folder the scratch app is told to index.
const fixtures = join(legDir, 'fixtures');
rmSync(fixtures, { recursive: true, force: true, maxRetries: 20, retryDelay: 500 });
writeFixtures(fixtures);

/**
 * The owner's own folders for this app, as they stand: every entry and its
 * mtime. The leg's app is portable and must write none of them — the webview's
 * profile included.
 */
const MINE = [
  join(env.LOCALAPPDATA ?? '', 'com.freallyproducts.sourcerer'),
  join(env.APPDATA ?? '', 'com.freallyproducts.sourcerer'),
];
function snapshot() {
  const seen = {};
  for (const dir of MINE)
    seen[dir] = existsSync(dir)
      ? readdirSync(dir)
          .map((name) => `${name}@${statSync(join(dir, name)).mtimeMs}`)
          .sort()
          .join('|')
      : 'absent';
  return seen;
}
const before = snapshot();

/** What a missing endpoint leaves to look at: WebView2's browser processes. */
function diagnose() {
  const lines = ps(
    'Get-CimInstance Win32_Process -Filter "name=\'msedgewebview2.exe\'" | ForEach-Object { $_.CommandLine.Substring(0, [Math]::Min(300, $_.CommandLine.Length)) }',
  )
    .split(/\r?\n/)
    .filter(Boolean);
  console.error(`${TOOL}: ${lines.length} msedgewebview2.exe process(es) running`);
  for (const line of lines.slice(0, 4)) console.error(`  ${line}`);
}

// 5. The window: a portable copy of the e2e app and the release indexer.
const exe = portableCopy(join(legDir, 'app'), [SHOWCASE ? shipped : e2eExe, indexer]);
const app = releaseApp(exe, { tool: TOOL, stdio: ['ignore', 'inherit', 'inherit'], onMiss: diagnose });

const RESULTS = 'test-results-app';
const showcaseOut = join(ROOT, 'target', 'showcase', 'videos');
if (SHOWCASE) mkdirSync(showcaseOut, { recursive: true });
const results = join(UI, RESULTS);
let status = 1;
let keep = true;
try {
  const started = await app.start();
  // The indexer is up once the window answers; a console window opens with it.
  const strays = indexerWindows();
  gateLine('no window but the app’s own', strays.length === 0, 0);
  if (strays.length) throw new Error(`a window opened beside the app: ${strays.join('; ')}`);
  mkdirSync(results, { recursive: true });
  for (const file of ['touched.jsonl', 'commands.json', 'report.json'])
    rmSync(join(results, file), { force: true });
  const began = Date.now();
  console.log('▶ the specs …');
  // Playwright's own CLI under this node, its arguments an array: no shell to
  // break out of (Gemini's review, S-41).
  const run = spawnSync(
    process.execPath,
    [
      playwrightCli(UI),
      'test',
      '-c',
      SHOWCASE ? 'playwright.showcase.config.ts' : 'playwright.app.config.ts',
      ...extra,
    ],
    {
      cwd: UI,
      stdio: 'inherit',
      windowsHide: true,
      env: {
        ...env,
        SRC_CDP: `http://127.0.0.1:${started.port}`,
        SRC_APP_PID: String(started.pid),
        SRC_APP_DATA: started.data,
        SRC_APP_EXE: exe,
        SRC_APP_TEMP: started.temp,
        SRC_E2E_DIR: legDir,
        SRC_FIXTURES: fixtures,
        SRC_APP_LEG_RESULTS: RESULTS,
        SRC_APP_LEG_WHOLE: whole ? '1' : '0',
        // the showcase's camera: where the app answers, and where the clips go
        SHOWCASE_CDP: `http://127.0.0.1:${started.port}`,
        SHOWCASE_OUT: showcaseOut,
      },
    },
  );
  status = run.status ?? 1;
  // ...and none after the specs: a restart, a rebuild, a setting.
  const strayAfter = indexerWindows();
  if (strayAfter.length) {
    console.error(`${TOOL}: a window opened beside the app during the run: ${strayAfter.join('; ')}`);
    status = status || 1;
  }
  // 6a. The time, every run; the whole leg over its budget is red.
  const took = Date.now() - began;
  gateLine('the specs', status === 0, took / 1000);
  const features = JSON.parse(readFileSync(join(UI, 'e2e', 'app', 'coverage.json'), 'utf8')).features
    .length;
  const minutes = `${Math.floor(took / 60_000)} min ${Math.round((took % 60_000) / 1000)} s`;
  console.log(
    whole
      ? `${TOOL}: ${features} features tested in ${minutes} (${(took / 1000 / features).toFixed(1)} s a feature; the budget is ${BUDGET_MS / 60_000} min)`
      : `${TOOL}: the chosen tests took ${minutes}`,
  );
  if (whole && took > BUDGET_MS) {
    console.error(`${TOOL}: over the ${BUDGET_MS / 60_000}-minute budget`);
    status = status || 1;
  }
  // 6. The whole leg: every feature a passed test (a skipped one is a hole).
  if (whole && status === 0 && !lenient) {
    const verdictBegan = Date.now();
    const verdict = spawnSync(
      'node',
      [join('scripts', 'check-app-coverage.mjs'), '--report', join(results, 'report.json')],
      { cwd: ROOT, stdio: 'inherit', windowsHide: true },
    );
    status = verdict.status ?? 1;
    gateLine('every feature a passed test', status === 0, (Date.now() - verdictBegan) / 1000);
  }
  // The window the run ended with: the one a spec's restart left, if one
  // did (found 2026-11-17: the first window's pid, ended on purpose by the
  // restart, read as the app having closed during the run).
  const restartedNow = join(legDir, 'app.json');
  const lastPid = existsSync(restartedNow) ? JSON.parse(readFileSync(restartedNow, 'utf8')).pid : started.pid;
  const rss = Number(ps(`(Get-Process -Id ${lastPid} -ErrorAction SilentlyContinue).WorkingSet64`) || 0);
  if (rss > 0) {
    console.log(`${TOOL}: the app's resident memory ${(rss / 2 ** 20).toFixed(0)} MB`);
    // 6b. ⛔ Closed as a person closes it, and its indexer gone with it (found 2026-11-17: the
    // owner closed the app mid-run and its indexer ran on, orphaned; the leg had only ever ended
    // the whole tree by force, which hid it).
    const closeBegan = Date.now();
    const closed = await closesWithItsIndexer(lastPid, join(legDir, 'app'));
    gateLine('the indexer ends with the app', closed === null, (Date.now() - closeBegan) / 1000);
    if (closed !== null) {
      console.error(`${TOOL}: ${closed}`);
      status = status || 1;
    }
  } else {
    console.error(`${TOOL}: the app is no longer running — it closed during the run`);
    status = status || 1;
  }
  keep = status !== 0;
} catch (error) {
  console.error(`${TOOL}: ${error.message}`);
} finally {
  app.stop();
  // ...and the window a spec's restart left running, if it did.
  const restarted = join(legDir, 'app.json');
  if (existsSync(restarted)) {
    const { pid: again } = JSON.parse(readFileSync(restarted, 'utf8'));
    spawnSync('taskkill', ['/PID', String(again), '/T', '/F'], { stdio: 'ignore', windowsHide: true });
    rmSync(restarted, { force: true });
  }
  // ...and an indexer of this copy that outlived its app (no tree holds it any more), by its path.
  const appDir = join(legDir, 'app').replaceAll("'", "''");
  ps(
    `Get-CimInstance Win32_Process -Filter "Name='freally-indexd.exe'" | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith('${appDir}\\', [StringComparison]::OrdinalIgnoreCase) } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }`,
  );
}
// 7. The owner's own folders, untouched.
await new Promise((resolve) => setTimeout(resolve, 1500));
const after = snapshot();
for (const dir of MINE)
  if (before[dir] !== after[dir]) {
    console.error(`${TOOL}: ⛔ ${dir} changed during the run — the portable copy wrote outside Data/`);
    status = status || 1;
  }
if (status === 0) console.log(`${TOOL}: the owner's own folders are untouched`);
if (keep) console.error(`${TOOL}: the scratch app and its Data/ are kept in ${join(legDir, 'app')}`);
exit(status);
