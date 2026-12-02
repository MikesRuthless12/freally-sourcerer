/**
 * A shell line run on chosen processors, whose exit status is the command's.
 *
 * ⛔ Found 2026-11-16 (Build 4): `start "" /b /wait /affinity <mask> <cmd>`
 * always exits 0 — `start` never passes its program's exit code back. So the
 * timed-budget gate of `ci:local`, run on the performance cores that way,
 * could never go red, and the app leg's builds on the efficiency cores went on
 * past a failed `cargo build` with a stale binary.
 *
 * So the command is written into a small `.cmd` file that records its own exit
 * code (`call`, so a batch shim such as `pnpm` returns to it); `start` runs
 * that file on the cores asked for; and the line then exits with the recorded
 * code — or 1 when none was written, the command never having finished.
 */

import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

/**
 * `cmd` as a shell line (run it with `shell: true`) on the processors in the
 * hex `mask` at `priority` (`belownormal`, `normal`, …). Off Windows, or with
 * no mask, `cmd` unchanged.
 */
export function onCores(cmd, mask, priority = 'normal') {
  if (process.platform !== 'win32' || !/^[0-9a-fA-F]{1,16}$/.test(mask ?? '')) return cmd;
  if (!/^[a-z]+$/.test(priority)) throw new Error(`onCores: not a priority: ${priority}`);
  const dir = mkdtempSync(join(tmpdir(), 'on-cores-'));
  // This run's own folder, gone with the process that made it: each run left
  // one behind in the temp directory (Gemini's review, S-41).
  process.once('exit', () => rmSync(dir, { recursive: true, force: true }));
  const script = join(dir, 'run.cmd');
  const code = join(dir, 'code.txt');
  // The redirection first: `echo 7> file` would read the 7 as a stream number.
  // A `%` in a batch file is a variable, and `call` reads the line once more:
  // four of them are one `%` again.
  writeFileSync(script, `@echo off\r\ncall ${cmd.replace(/%/g, '%%%%')}\r\n> "${code}" echo %errorlevel%\r\n`);
  return `start "" /b /wait /${priority} /affinity ${mask} cmd /d /c "${script}" & (for /f "usebackq" %c in ("${code}") do @exit %c) & exit 1`;
}
