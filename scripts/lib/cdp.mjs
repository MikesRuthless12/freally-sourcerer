/**
 * The real app, started for the app leg (`scripts/e2e-app.mjs`) and reached
 * over its DevTools port. Freally MIDI Master's launcher
 * (`scripts/lib/cdp.mjs` there; Handscore's and Takelight's before it), for
 * this app. Windows only: WebView2 speaks the Chrome DevTools Protocol.
 *
 * ⛔ Security (Takelight's Phase 0 review): a fixed port let any local process
 * attach to the app's webview for the length of a run, and one already
 * listening there passed for the app's. So the port is drawn fresh for each
 * launch, and a run drives it only when the app's own process tree holds it.
 *
 * ⛔ **The scratch profile is the app's own portable mode.** A copy of the
 * release binaries in a folder of the leg's, with `portable.flag` beside
 * them: settings, the index, the logs and the webview's profile all live in
 * `Data/` there, the app binds a pipe of its own, never adopts an installed
 * indexer, registers nothing with Windows, never runs the updater, and never
 * ends another running copy. ⚠ An installed start ends every other
 * `freally-sourcerer.exe` and `freally-indexd.exe` by name: the leg never starts the
 * app without the flag.
 */

import { execFile, spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { basename, join, relative } from 'node:path';

import { ROOT } from './common.mjs';

/** The workspace's build folder (`freally-indexd` is built here). */
export const targetDir = () => join(ROOT, 'target');
/** The app shell's own build folder: it is outside the workspace. */
export const shellTargetDir = () => join(ROOT, 'apps', 'freally-ui', 'src-tauri', 'target');

/** The file that turns portable mode on, beside the executable (`freally_rpc::portable::FLAG_FILE`). */
export const PORTABLE_FLAG = 'portable.flag';
/** Where a portable copy keeps everything (`freally_rpc::portable::DATA_DIR`). */
export const DATA_DIR = 'Data';

/** A port nothing listens on now, from the operating system. */
export function freePort() {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

const powershell = (script) =>
  (
    spawnSync('powershell', ['-NoProfile', '-Command', script], {
      encoding: 'utf8',
      windowsHide: true,
    }).stdout ?? ''
  ).trim();

/** The PowerShell that answers `yes` when `port`'s listener is `root` or under it. */
const heldScript = (port, root) =>
  [
    `$owner = (Get-NetTCPConnection -LocalPort ${Number(port)} -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1).OwningProcess`,
    "if (-not $owner) { 'no'; exit }",
    '$parent = @{}',
    'Get-CimInstance Win32_Process | ForEach-Object { $parent[[int]$_.ProcessId] = [int]$_.ParentProcessId }',
    '$p = [int]$owner',
    `for ($i = 0; $i -lt 16 -and $p; $i++) { if ($p -eq ${Number(root)}) { 'yes'; exit }; $p = $parent[$p] }`,
    "'no'",
  ].join('; ');

/**
 * Whether the process listening on `port` is `root` or one of its descendants
 * (WebView2's browser processes are the app's children). ⛔ Asked by every
 * launch that drives a window over CDP: the leg's own and a spec's restart.
 */
export const heldWithin = (port, root) => powershell(heldScript(port, root)) === 'yes';

/** `heldWithin`, asked without blocking (it takes a second and a half). */
export const heldWithinSoon = (port, root) =>
  new Promise((resolve) => {
    execFile(
      'powershell',
      ['-NoProfile', '-Command', heldScript(port, root)],
      { encoding: 'utf8', windowsHide: true },
      (_error, stdout) => resolve((stdout ?? '').trim() === 'yes'),
    );
  });

/**
 * Whether WebView2's browser process under `root` started without its DevTools
 * port — the argument dropped, so the launch is lost however long it waits:
 * `'yes'`, `'no'`, or `'unknown'` while no browser process has started yet.
 */
function portDropped(root) {
  return powershell(
    [
      '$parent = @{}',
      '$procs = Get-CimInstance Win32_Process',
      '$procs | ForEach-Object { $parent[[int]$_.ProcessId] = [int]$_.ParentProcessId }',
      "$browsers = $procs | Where-Object { $_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -notmatch '--type=' }",
      `$mine = $browsers | Where-Object { $p = [int]$_.ProcessId; $in = $false; for ($i = 0; $i -lt 16 -and $p; $i++) { if ($p -eq ${Number(root)}) { $in = $true; break }; $p = $parent[$p] }; $in }`,
      "if (-not $mine) { 'unknown'; exit }",
      "if ($mine | Where-Object { $_.CommandLine -match '--remote-debugging-port' }) { 'no' } else { 'yes' }",
    ].join('; '),
  );
}

/** How long a launch is given before its browser process is asked whether it took the port. */
const PORT_GRACE_MS = 5000;

/** Keeps WebView2 painting while another window covers it: the occlusion switches (Flipcopy's). */
const KEEP_PAINTING =
  '--disable-features=CalculateNativeWinOcclusion --disable-renderer-backgrounding --disable-background-timer-throttling';

/**
 * ⛔ Variables the owner's shell may carry that would point the scratch app at
 * something of theirs: an indexer of their own, a socket of their own,
 * WebView2's own user-data override, a log filter. The child never inherits
 * them.
 */
const OWNER_POINTERS = [
  'FREALLY_INDEXD_BIN',
  'FREALLY_RPC_SOCKET',
  'WEBVIEW2_USER_DATA_FOLDER',
  'RUST_LOG',
];

/**
 * ⛔ **The scratch app's environment**: the owner's, with `TEMP` and `TMP`
 * inside the leg's folder, the DevTools `port` in WebView2's own variable, the
 * leg's own (`extra`), and none of the owner's pointers.
 */
export function scratchEnv(env, temp, port, extra = {}) {
  const child = {
    ...env,
    TEMP: temp,
    TMP: temp,
    // ⛔ `--mute-audio`: the leg's page makes no sound on the owner's speakers (the intro, a
    // preview), and nothing is kept. Never mute an msedgewebview2.exe audio session instead:
    // Windows remembers that mute for every WebView2 app, every intro on the PC silenced (the
    // fleet's rule, 2026-11-17).
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --mute-audio ${KEEP_PAINTING}`,
    ...extra,
  };
  for (const name of OWNER_POINTERS) delete child[name];
  return child;
}

/**
 * The portable copy the leg runs: `binaries` copied into `dir` beside
 * `portable.flag`. ⚠ A copy of the leg's own, so a build never has to write a
 * binary that is running, and what is tested is never what a release step
 * picks up. Answers the copied app's path (the first binary's).
 */
export function portableCopy(dir, binaries) {
  mkdirSync(dir, { recursive: true });
  for (const file of binaries) copyFileSync(file, join(dir, basename(file)));
  writeFileSync(join(dir, PORTABLE_FLAG), '');
  return join(dir, basename(binaries[0]));
}

/** A few launches: WebView2 taking its port is not certain on every start. */
const ATTEMPTS = 4;

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/**
 * The app at `exe` (a portable copy: `portableCopy`) for the run `tool`:
 * `start()` empties its `Data/` (unless `keep`), lets `seed(data)` write what a
 * run wants there first, launches it and resolves to its DevTools port once
 * the endpoint answers from the app's own process tree, up to `ATTEMPTS`
 * launches. `stop()` ends the app and, with `taskkill /T`, WebView2's browser
 * processes and the indexer it started.
 */
export function releaseApp(
  exe,
  { tool, args = [], extra = {}, seed = () => {}, stdio = 'ignore', onMiss = () => {} },
) {
  const dir = join(exe, '..');
  const data = join(dir, DATA_DIR);
  const temp = join(targetDir(), tool, 'temp');
  let app = null;

  function stop() {
    if (app?.pid && app.exitCode === null && app.signalCode === null)
      spawnSync('taskkill', ['/PID', String(app.pid), '/T', '/F'], {
        stdio: 'ignore',
        windowsHide: true,
      });
    app = null;
  }

  async function launch(attempt, keep) {
    if (!existsSync(join(dir, PORTABLE_FLAG)))
      throw new Error(`${dir} has no ${PORTABLE_FLAG}: the leg never starts the app un-portable`);
    if (!keep) rmSync(data, { recursive: true, force: true, maxRetries: 20, retryDelay: 500 });
    rmSync(temp, { recursive: true, force: true, maxRetries: 20, retryDelay: 500 });
    for (const made of [data, temp]) mkdirSync(made, { recursive: true });
    if (!keep) seed(data);
    const port = await freePort();
    console.log(
      `▶ starting ${relative(ROOT, exe)} (portable, CDP port ${port}, attempt ${attempt} of ${ATTEMPTS})`,
    );
    app = spawn(exe, ['--portable', ...args], {
      cwd: dir,
      stdio,
      env: scratchEnv(process.env, temp, port, extra),
    });
    const began = Date.now();
    // ⚠ 90 s: a cold WebView2 start is slow.
    const deadline = began + 90_000;
    let asked = 0;
    while (Date.now() < deadline) {
      if (app.exitCode !== null || app.signalCode !== null)
        throw new Error('the app exited before its window opened');
      let open = false;
      try {
        open = (await fetch(`http://127.0.0.1:${port}/json/version`)).ok;
      } catch {
        // not listening yet
      }
      if (open) {
        if (heldWithin(port, app.pid)) return port;
        throw new Error(`port ${port} is held outside the app's tree — not driving it`);
      }
      // WebView2 up without the port: launched again at once, never waited out.
      if (Date.now() - began > PORT_GRACE_MS && Date.now() - asked > 2000) {
        asked = Date.now();
        if (portDropped(app.pid) === 'yes')
          throw new Error('WebView2 started without its DevTools port');
      }
      await sleep(250);
    }
    throw new Error(`no DevTools endpoint on port ${port} after 90 s`);
  }

  /** `keep`: start again on the same `Data/` (what a person does between two sittings). */
  async function start({ keep = false } = {}) {
    for (let attempt = 1; ; attempt++) {
      try {
        const port = await launch(attempt, keep);
        return { port, pid: app.pid, data, dir, temp };
      } catch (error) {
        console.error(`${tool}: attempt ${attempt}: ${error.message}`);
        onMiss();
        stop();
        if (attempt === ATTEMPTS)
          throw new Error(`no DevTools endpoint in ${ATTEMPTS} launches`, { cause: error });
        // let the ended tree release the profile before the next try
        await sleep(2000);
      }
    }
  }

  return { start, stop };
}
