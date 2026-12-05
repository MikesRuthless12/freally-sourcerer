/**
 * ⛔ **The gate list — one list, read by both CI legs.** `ci-local.mjs` runs it
 * on this machine (Windows); `ci-linux.mjs` runs it in the Docker container.
 * Freally Flipcopy's shape (`scripts/lib/gates.mjs` there), with this
 * repository's own gates: two hand-kept copies drift, and a Linux leg that
 * judges less than the Windows one is how a `[skip ci]` push stops being safe.
 *
 * Each gate:
 *  - `name`: what the summary and `--only=` call it;
 *  - `cmd`: its command line, run through the shell;
 *  - `in`: where it runs — `root`, `ui` (`apps/freally-ui`) or `tauri`
 *    (`apps/freally-ui/src-tauri`, which is OUTSIDE the cargo workspace: no
 *    `--workspace` command ever reaches it, which is how three clippy errors
 *    once sat there unnoticed);
 *  - `lane`: `rust` or `ui`. On Windows the two lanes run side by side, each
 *    in order; in the container every gate runs in turn;
 *  - `legs`: the legs it runs on, when not both (`host` is this machine,
 *    `linux` the container);
 *  - `slow`: left out by `--no-build`;
 *  - `timed`: asserts a wall-clock budget, so it runs alone after everything
 *    else (under load it measures the load, not the code);
 *  - `needs`: a cargo subcommand it cannot run without.
 */

/**
 * The tests that assert a wall-clock budget. ⚠ Kept identical to the filter
 * in `.github/workflows/ci.yml`, which splits its nextest step the same way.
 */
export const TIMED = 'test(magic_moment) or test(latency)';

export const GATES = [
  // ── The docs site and the house rules: Node only, a second each ──────────
  {
    name: 'site: the kit build is current',
    cmd: 'node docs/kit/build.mjs --check',
    in: 'root',
    lane: 'ui',
  },
  { name: 'site: no downloads', cmd: 'node scripts/check-no-downloads.mjs', in: 'root', lane: 'ui' },
  // The legal gate: nothing flagged is released (the legal register, 2026-12-05).
  { name: 'legal: no open flag', cmd: 'node scripts/check-legal-flags.mjs', in: 'root', lane: 'ui' },
  // One version in every place it is written: both Cargo.toml files, the
  // interface's package, tauri.conf.json, the site, the changelog, the ladder.
  { name: 'version (one, everywhere)', cmd: 'node scripts/version.mjs check', in: 'root', lane: 'ui' },
  // The menu reference is the menu spec's own output (Build 10: it went a whole build stale).
  {
    name: 'docs: the menu reference is current',
    cmd: 'node scripts/gen-menu-reference.mjs --check',
    in: 'root',
    lane: 'ui',
  },
  // ⛔ the owner, 2026-10-06: freallyproducts@gmail.com is the contact,
  // everywhere. It reads the files git tracks, and the container's copy of the
  // tree carries no `.git`: the same files are judged here.
  {
    name: 'contact (freallyproducts@gmail.com)',
    cmd: 'node scripts/check-contact.mjs',
    in: 'root',
    lane: 'ui',
    legs: ['host'],
  },
  // ⛔ the charter: zero AI. It judges both dependency graphs for every target
  // at once, so the Linux leg would judge the same graphs again.
  {
    name: 'zero AI (dependencies)',
    cmd: 'node scripts/check-no-ai.mjs',
    in: 'root',
    lane: 'ui',
    legs: ['host'],
  },
  // Every `scripts/**/*.test.mjs`: the site's rules, and each gate's own test
  // (the contact, the commit-msg hook, the workflows' triggers, zero AI, this
  // list).
  // ⚠ The pattern quoted: Node expands it itself, the same on both legs.
  { name: 'scripts: tests', cmd: 'node --test "scripts/**/*.test.mjs"', in: 'root', lane: 'ui' },

  // ── The interface (apps/freally-ui, pnpm) ────────────────────────────────
  // ⛔ the owner, 2026-11-16: every drawing made from data is drawn with the
  // fleet's one pen. `src/plot-kit/` is a copy of `Freally Bugs/plot-kit`,
  // synced, sealed by its manifest, never edited here.
  // The fleet's two themes (Build 5.9, TASK-024): `src/ui-kit/` is a copy of
  // `Freally Bugs/ui-kit`, light and dark on Freally green, synced, never edited.
  { name: 'ui: Freally UI kit', cmd: 'node scripts/check-ui-kit.mjs', in: 'ui', lane: 'ui' },
  // Contrast AA in both themes (Build 5.9, TASK-030): every pair the app draws in, from the
  // kit's tokens and the app's own, text 4.5:1 and graphics 3:1.
  { name: 'ui: contrast AA', cmd: 'node scripts/check-contrast.mjs', in: 'ui', lane: 'ui' },
  // The playbook's hardware art (Build 5.9, TASK-026): the key, the slider's thumb and the lamp,
  // copied from `Freally/renders/hardware` byte for byte, never rendered or retouched here.
  { name: 'ui: hardware art', cmd: 'node scripts/sync-hardware-art.mjs --check', in: 'root', lane: 'ui' },
  { name: 'ui: Freally plot kit', cmd: 'node scripts/check-plot-kit.mjs', in: 'ui', lane: 'ui' },
  // The fleet cursor (Build 4, TASK-031A): `src/cursor-kit/` is a copy of
  // `Freally Bugs/cursor-kit`, synced, sealed by its manifest, never edited here.
  { name: 'ui: Freally cursor kit', cmd: 'node scripts/check-cursor-kit.mjs', in: 'ui', lane: 'ui' },
  // The fleet's one EULA form (owner, 2026-11-17): `src/eula-kit/` is a copy
  // of `Freally Bugs/eula-kit`, synced, sealed by its manifest, never edited.
  { name: 'ui: Freally EULA kit', cmd: 'node scripts/check-eula-kit.mjs', in: 'ui', lane: 'ui' },
  // The Freally intro (owner, 2026-11-17): `src/intro-kit/` is the engine and
  // Sourcerer's own scene from `Freally Bugs/intro-kit`, synced, sealed, never edited.
  { name: 'ui: Freally intro kit', cmd: 'node scripts/check-intro-kit.mjs', in: 'ui', lane: 'ui' },
  { name: 'ui: svelte-check', cmd: 'pnpm run check', in: 'ui', lane: 'ui' },
  { name: 'ui: vitest unit', cmd: 'pnpm run test:unit', in: 'ui', lane: 'ui' },
  // Last in its lane on purpose: it compiles Rust, so on Windows it would
  // otherwise sit blocked on the cargo lock the Rust lane is holding.
  {
    name: 'ui: tauri build',
    cmd: 'pnpm tauri build --debug --no-bundle',
    in: 'ui',
    lane: 'ui',
    slow: true,
  },

  // ── Rust ─────────────────────────────────────────────────────────────────
  { name: 'rust: fmt', cmd: 'cargo fmt --all -- --check', in: 'root', lane: 'rust' },
  {
    name: 'rust: clippy',
    cmd: 'cargo clippy --workspace --all-targets --locked -- -D warnings',
    in: 'root',
    lane: 'rust',
  },
  // The app shell, which the three above never reach. ⚠ These run for THE
  // LEG'S platform only: the crate is full of `#[cfg(windows)]` and
  // `#[cfg(unix)]` branches under `-D warnings`, so each leg catches what the
  // other cannot see (a variable read only inside a `cfg(windows)` block
  // compiled clean here and failed both other systems, 2026-08-22).
  { name: 'rust: fmt (src-tauri)', cmd: 'cargo fmt -- --check', in: 'tauri', lane: 'rust' },
  {
    name: 'rust: clippy (src-tauri)',
    cmd: 'cargo clippy --all-targets --locked -- -D warnings',
    in: 'tauri',
    lane: 'rust',
  },
  { name: 'rust: test (src-tauri)', cmd: 'cargo test --locked', in: 'tauri', lane: 'rust' },
  {
    name: 'rust: nextest',
    cmd: `cargo nextest run --workspace --locked -E "not (${TIMED})"`,
    in: 'root',
    lane: 'rust',
    needs: 'nextest',
  },
  // nextest runs no doctest.
  { name: 'rust: doctests', cmd: 'cargo test --workspace --doc --locked', in: 'root', lane: 'rust' },
  {
    name: 'rust: xtask i18n-lint',
    cmd: 'cargo run -p xtask --locked -- i18n-lint',
    in: 'root',
    lane: 'rust',
  },
  // Build 5, TASK-018: every crate and package that ships is credited in
  // THIRD-PARTY-NOTICES.md; a dependency added, removed or moved without
  // its credit fails here (`cargo run -p xtask -- third-party-notices`).
  {
    name: 'notices: every dependency credited',
    cmd: 'cargo run -p xtask --locked -- third-party-notices --check',
    in: 'root',
    lane: 'rust',
  },
  // The licence policy and the advisories judge the whole graph for every
  // target at once (and fetch the advisory database): once, on this machine.
  {
    name: 'rust: cargo-deny',
    cmd: 'cargo deny check',
    in: 'root',
    lane: 'rust',
    legs: ['host'],
    needs: 'deny',
  },
  // ⛔ And the app shell's own graph, which the one above never reaches (it
  // is outside the workspace): the app a person installs. Never judged
  // before 2026-11-16, when it carried TLS advisories in the update check's
  // rustls, a zip 4 in the updater plugin, and unmaintained crates.
  {
    name: 'rust: cargo-deny (src-tauri)',
    cmd: 'cargo deny --manifest-path apps/freally-ui/src-tauri/Cargo.toml check',
    in: 'root',
    lane: 'rust',
    legs: ['host'],
    needs: 'deny',
  },
  // The Linux change journal, where only Linux can run it. ⚠ fanotify needs a
  // privilege a container may not have: the script says SKIPPED for that part
  // itself, never silently.
  {
    name: 'linux: journal smoke (inotify, fanotify)',
    cmd: 'bash tests/smoke/phase_03_journal_lin.sh',
    in: 'root',
    lane: 'rust',
    legs: ['linux'],
  },
  {
    name: 'rust: timed budgets',
    cmd: `cargo nextest run --workspace --locked -E "${TIMED}"`,
    in: 'root',
    lane: 'rust',
    timed: true,
    needs: 'nextest',
  },
];

/**
 * The gates for one leg, with `--no-build` applied, or only those named in
 * `--only=<name>,<name>` (a re-run of the red gates by themselves; a closeout
 * runs them all). An unknown name is an error, never an empty run that reads
 * as green.
 */
export function gatesFor(leg, { noBuild = false, only = null } = {}) {
  const gates = GATES.filter((g) => (!g.legs || g.legs.includes(leg)) && !(noBuild && g.slow));
  if (!only) return gates;
  const unknown = only.filter((name) => !gates.some((g) => g.name === name));
  if (unknown.length) {
    throw new Error(
      `no ${leg} gate named ${unknown.map((n) => `"${n}"`).join(', ')}; the gates are: ${gates.map((g) => g.name).join(', ')}`,
    );
  }
  return gates.filter((g) => only.includes(g.name));
}

/**
 * `--only=a,b` from argv, or null. ⚠ A gate's own name may hold a comma
 * (*linux: journal smoke (inotify, fanotify)*): a known name is taken whole —
 * the longest the rest of the value starts with — and only what is not a
 * gate's name is split on commas (an unknown one is `gatesFor`'s to refuse).
 */
export function onlyFrom(argv, names = GATES.map((g) => g.name)) {
  const raw = argv.find((a) => a.startsWith('--only='))?.slice('--only='.length);
  if (raw == null) return null;
  const out = [];
  let rest = raw.trimStart();
  while (rest) {
    const known = names
      .filter((name) => rest === name || rest.startsWith(`${name},`))
      .sort((a, b) => b.length - a.length)[0];
    const piece = known ?? rest.split(',')[0];
    out.push(piece.trim());
    rest = rest.slice(piece.length + 1).trimStart();
  }
  return out.filter(Boolean);
}

/**
 * A gate saying it skipped: `<gate>: SKIPPED` at the start of a line. ⚠ Only
 * that: a tool the gate ran may print its own per-test `SKIPPED`, which is not
 * the gate skipping. Written for both JavaScript and `grep -E`.
 */
export const SKIPPED = /^[A-Za-z0-9_.-]+: SKIPPED/;

/**
 * How a gate that exited 0 is reported: `skip` when it says it skipped
 * something (not a failure, and never a quiet pass), with the lines that say
 * so.
 */
export function passed(output) {
  const notes = output
    .split(/\r?\n/)
    .map((line) => line.trimEnd())
    .filter((line) => SKIPPED.test(line));
  return { status: notes.length ? 'skip' : 'pass', notes };
}

/**
 * A gate's line, as the fleet's CI report reads it (`ci-gates.mjs`): how it
 * went, its name, its time. ⚠ A skipped gate is written the way that tool
 * reads a skip (`skip`, two spaces, the name, two spaces, the time): its
 * `✓`/`✗` form knows only pass and FAIL.
 */
export function gateLine(name, status, secs) {
  if (status === 'skip') return `  skip    ${name.padEnd(24)}  ${secs.toFixed(1)}s`;
  return `  ${status === 'pass' ? '✓ pass' : '✗ FAIL'}  ${name.padEnd(24)} ${secs.toFixed(1)}s`;
}

/** The run's last line, which `ci-gates.mjs` reads as the summary: the count, the minutes, the red. */
export function summaryLine(leg, results, minutes) {
  const red = results.filter((r) => r.status === 'fail').map((r) => r.name);
  const skipped = results.filter((r) => r.status === 'skip').map((r) => r.name);
  return (
    `ci:${leg}: ${results.length - red.length} of ${results.length} gates green · ${minutes.toFixed(1)} min` +
    (skipped.length ? ` · skipped: ${skipped.join(', ')}` : '') +
    (red.length ? ` · red: ${red.join(', ')}` : '')
  );
}

/** A failing test's captured output in `cargo test`'s report. */
const TEST_OUTPUT = /^---- .+ stdout ----$/;

/**
 * ⛔ **What a red gate prints: each failing test's own output, then the last
 * lines** (Flipcopy's, 2026-09-30: a red `cargo test` printed only its last 60
 * lines — the test binaries run after the failure — and never the failing
 * test's panic, which cargo reports far above them). Every `---- <test> stdout
 * ----` block is kept (up to five, forty lines each), then the tail.
 */
export function failureExcerpt(lines, tail = 60) {
  const blocks = [];
  for (let i = 0; i < lines.length && blocks.length < 5; i++) {
    if (!TEST_OUTPUT.test(lines[i])) continue;
    const block = [lines[i]];
    for (let j = i + 1; j < lines.length && block.length < 40; j++) {
      if (TEST_OUTPUT.test(lines[j]) || lines[j] === 'failures:') break;
      block.push(lines[j]);
    }
    blocks.push(block.join('\n'));
  }
  const end = lines.slice(-tail).join('\n');
  return blocks.length ? `${blocks.join('\n\n')}\n\n…\n\n${end}` : end;
}

/** `[cmd, cwd]` inside the container for a gate: its folder under `/build`. */
export const linuxDir = (gate) =>
  ({ root: '/build', ui: '/build/apps/freally-ui', tauri: '/build/apps/freally-ui/src-tauri' })[gate.in];

/**
 * The bash that runs one gate inside the Linux container and reports it as
 * `ci-local.mjs` does: pass or skip with the lines that say what was skipped,
 * or FAIL with each failing test's output and the tail of the gate's. `FAILED`
 * is set when red. The line it prints is the one `ci-gates.mjs` reads.
 */
export function linuxStep(gate, out = '/tmp/out') {
  const secs = '$(( $(date +%s) - start ))';
  const name = gate.name.replace(/'/g, `'\\''`);
  // The same three lines `gateLine` writes.
  const line = (mark) => `printf '  %s  %-24s %s.0s\\n' '${mark}' '${name}' "${secs}"`;
  const skipLine = `printf '  skip    %-24s  %s.0s\\n' '${name}' "${secs}"`;
  return (
    `echo '▶ ${name} …'; start=$(date +%s); ` +
    `if ( cd ${linuxDir(gate)} && ${gate.cmd} ) > ${out} 2>&1; then ` +
    `if grep -qE '${SKIPPED.source}' ${out}; then ${skipLine}; grep -E '${SKIPPED.source}' ${out} | sed 's/^/    /'; SKIPS=$((SKIPS + 1)); ` +
    `else ${line('✓ pass')}; fi; ` +
    `else ${line('✗ FAIL')}; echo "---- ${name} ----"; ${testOutputOf(out)}; tail -60 ${out}; echo "---- end ----"; FAILED=1; RED="$RED, ${name}"; fi`
  );
}

/** [`failureExcerpt`]'s blocks, in awk for the container (up to five, forty lines each), before the tail. */
const testOutputOf = (out) =>
  `awk '/^---- .+ stdout ----$/ { if (n == 5) exit; n++; c = 0; on = 1 } ` +
  `on && /^failures:$/ { on = 0 } on && c < 40 { print; c++ } ` +
  `END { if (n) print "\\n…\\n" }' ${out}`;

/** The vendored crates' stamp — their lockfiles' hash — in the folder and in the volume. */
export const VENDOR_STAMP = '.cargo-lock.sha256';

/**
 * The bash that empties `dir` and loads a tar stream from stdin into it —
 * ⛔ never stamping it, and leaving out any stamp the stream carries
 * (Flipcopy's Phase 6 closeout, 2026-10-17: a run stopped mid-load left half
 * the crates with a stamp that had travelled inside the stream, so the next
 * run skipped the load as done). The stamp is [`stampVolume`]'s, written once
 * both ends of the stream have said it all went.
 */
export const loadVolume = (dir) =>
  `find ${dir} -mindepth 1 -delete && tar -C ${dir} --exclude=${VENDOR_STAMP} -xf -`;

/** The bash that stamps a loaded volume with its lockfiles' hash ([`loadVolume`]). */
export const stampVolume = (dir, stamp) => `echo ${stamp} > ${dir}/${VENDOR_STAMP}`;
