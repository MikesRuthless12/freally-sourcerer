#!/usr/bin/env node
// Local CI — every gate on this machine, THE PHASE CLOSEOUT step 4. The list
// is `scripts/lib/gates.mjs`, the same one the Linux leg (`ci-linux.mjs`) runs
// in Docker. CI is local only (the owner, 2026-10-01): nothing runs on GitHub
// on a push.
//
//   Rust: cargo fmt --check · clippy -D warnings · nextest · doctests ·
//         the app shell's own fmt + clippy + test (it is outside the
//         workspace) · xtask i18n-lint · cargo-deny · the timed budgets
//   UI (apps/freally-ui, pnpm): svelte-check · vitest unit · tauri build
//         --debug --no-bundle
//   Site and house rules (Node only): the site kit's build is current · no
//         downloads before 1.0.0 · the contact · zero AI · every script's test
//
// It runs EVERY gate and prints one summary at the end, so a single pass
// surfaces all problems, and exits non-zero if anything failed.
//
// ⛔ Reported gate by gate (the owner, 2026-10-24): each gate says when it
// starts and how it ended, with its time, as it happens, and the last line is
// the count and the minutes (`C:\Users\miken\.claude\ci-gates.mjs` reads them).
//
// The Rust and UI lanes run CONCURRENTLY, each sequential within itself.
// They touch different toolchains and different directories, so there is
// nothing to serialize them for — except the final `tauri build`, which
// compiles Rust and therefore waits for the Rust lane to release the cargo
// lock. Ordering it last in the UI lane is what makes that free.
//
// Not run here: fsbench (macOS and Linux only, 1.5M synthetic files) and the
// FSEvents smoke (macOS only); the Linux journal smoke is the Linux leg's.
//
// Usage:  node scripts/ci-local.mjs [--rust-only] [--ui-only] [--no-build]
//                                   [--install] [--serial] [--only=<a>,<b>]
//   --rust-only  run only the Rust lane
//   --ui-only    run only the UI lane (the site and the house rules with it)
//   --no-build   skip the heavy `tauri build` step (fast inner loop)
//   --install    (re)install UI deps first: pnpm install --frozen-lockfile
//   --serial     run the lanes one after another, their output streamed
//   --only=…     only the gates named, one after another: the red ones of a
//                run, by themselves (a closeout runs them all)
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { failureExcerpt, gateLine, gatesFor, onlyFrom, passed, summaryLine } from "./lib/gates.mjs";
import { onCores } from "./lib/cores.mjs";

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const uiDir = join(repoRoot, "apps", "freally-ui");
const DIRS = { root: repoRoot, ui: uiDir, tauri: join(uiDir, "src-tauri") };
const LABELS = { root: ".", ui: "apps/freally-ui", tauri: "src-tauri" };

const argv = process.argv.slice(2);
const args = new Set(argv);
const rustOnly = args.has("--rust-only");
const uiOnly = args.has("--ui-only");
const noBuild = args.has("--no-build");
const doInstall = args.has("--install");
const serial = args.has("--serial");

let gates;
let only;
try {
  only = onlyFrom(argv);
  gates = gatesFor("host", { noBuild, only });
} catch (error) {
  console.error(`ci:local: ${error.message}`);
  process.exit(2);
}
if (!only) {
  if (rustOnly) gates = gates.filter((g) => g.lane === "rust");
  if (uiOnly) gates = gates.filter((g) => g.lane === "ui");
}
if (doInstall && !rustOnly && !only && existsSync(join(uiDir, "package.json"))) {
  gates.unshift({
    name: "ui: pnpm install",
    cmd: "pnpm install --frozen-lockfile",
    in: "ui",
    lane: "ui"
  });
}
if (gates.length === 0) {
  console.error("ci:local: nothing to run (filtered out).");
  process.exit(1);
}

// Pass the whole probe as one shell string (not an args array) — with
// shell:true an args array triggers a Node deprecation warning and isn't
// escaped anyway.
function have(commandLine) {
  return spawnSync(commandLine, { stdio: "ignore", shell: true }).status === 0;
}
// ⛔ A gate whose tool is not installed is red, and says so: a run that
// quietly skipped one is how a closeout claims a step it did not run.
const TOOLS = { nextest: "cargo nextest --version", deny: "cargo deny --version" };
const installed = Object.fromEntries(
  [...new Set(gates.map((g) => g.needs).filter(Boolean))].map((tool) => [tool, have(TOOLS[tool])])
);

const timed = gates.filter((g) => g.timed);
const rustLane = gates.filter((g) => g.lane === "rust" && !g.timed);
const uiLane = gates.filter((g) => g.lane === "ui" && !g.timed);

console.log("• note: fsbench + FSEvents smoke are macOS/Linux-only — not run here.");
// Concurrent lanes buffer their output and print it as each gate ends, so
// two lanes cannot interleave mid-line into unreadable soup.
const buffered = !serial && !only && rustLane.length > 0 && uiLane.length > 0;
if (buffered) {
  console.log("• lanes: rust ∥ ui — output is buffered per gate (use --serial to stream).");
}

/**
 * A clock-reading gate, on the cores its budgets were set on. ⚠ The owner's
 * heavy runs go on the efficiency cores at below-normal priority, where a
 * budgeted test read 4,431 µs against 4,000 (2026-11-16): the same test on
 * the performance cores at normal priority passes. So a run started that way
 * names the cores the clock is read on (`SOURCERER_CLOCK_AFFINITY`, a hex
 * mask: `FFFF` is threads 0 to 15), and only the timed gate moves there.
 * Unset, or off Windows, the gate runs where the run does.
 */
function onClockCores(cmd) {
  const mask = process.env.SOURCERER_CLOCK_AFFINITY ?? "";
  if (process.platform !== "win32" || !/^[0-9a-fA-F]{1,16}$/.test(mask)) return cmd;
  // ⛔ Through `onCores`, never `start /wait` alone: that always exits 0, and the
  // timed gate could never go red (found 2026-11-16).
  return onCores(cmd, mask, "normal");
}

/** One command: its status and everything it printed; shown as it arrives unless `buffered`. */
function run(cmd, cwd) {
  return new Promise((resolve) => {
    const child = spawn(cmd, { cwd, shell: true });
    let out = "";
    const take = (chunk) => {
      out += chunk;
      if (!buffered) process.stdout.write(chunk);
    };
    child.stdout.on("data", take);
    child.stderr.on("data", take);
    child.on("error", (error) => resolve({ status: 1, out: `${out}\n${error.message}` }));
    child.on("close", (status) => resolve({ status: status ?? 1, out }));
  });
}

async function runLane(steps, results) {
  for (const gate of steps) {
    const { name, cmd } = gate;
    const bar = "─".repeat(Math.max(0, 56 - name.length));
    // Streaming prints the header first; buffered prints it with the
    // output, so two lanes cannot interleave a header away from its log.
    const header = `\n▶ ${name} ${bar}\n  $ ${cmd}  (in ${LABELS[gate.in]})`;
    // Said the moment a gate starts and the moment it ends, whatever the
    // lanes are doing (`ci-gates.mjs watch` reads these two lines).
    console.log(`▶ ${name} …`);
    if (!buffered) console.log(header);
    const started = process.hrtime.bigint();
    const missing = gate.needs && !installed[gate.needs];
    const { status, out } = missing
      ? { status: 1, out: `ci:local: NOT INSTALLED — \`${TOOLS[gate.needs]}\` failed; the gate cannot run\n` }
      : await run(gate.timed ? onClockCores(cmd) : cmd, DIRS[gate.in]);
    const secs = Number((process.hrtime.bigint() - started) / 1_000_000n) / 1000;
    if (buffered || missing) {
      if (buffered) console.log(header);
      if (out) process.stdout.write(out.endsWith("\n") ? out : out + "\n");
    }
    const result = status === 0 ? passed(out).status : "fail";
    console.log(gateLine(name, result, secs));
    results.push({ name, status: result, secs, out });
  }
}

const results = [];
const wall = process.hrtime.bigint();
if (buffered) {
  await Promise.all([runLane(rustLane, results), runLane(uiLane, results)]);
} else {
  await runLane(rustLane, results);
  await runLane(uiLane, results);
}
// After both lanes are done, with nothing else running: under load a
// wall-clock budget measures the load, not the code.
await runLane(timed, results);
const wallSecs = Number((process.hrtime.bigint() - wall) / 1_000_000n) / 1000;

console.log("\n" + "═".repeat(64));
console.log("  Local CI summary");
console.log("═".repeat(64));
for (const r of results) console.log(gateLine(r.name, r.status, r.secs));
console.log("─".repeat(64));
console.log(`  wall clock${" ".repeat(21)}${wallSecs.toFixed(1)}s`);
console.log("═".repeat(64));

// What each red gate said, where it matters: every failing test's own output,
// then its last lines (the gate's whole output is above, in the run).
for (const r of results.filter((x) => x.status === "fail")) {
  console.log(`\n── ${r.name}: red ──\n${failureExcerpt(r.out.trim().split(/\r?\n/))}`);
}
if (noBuild) console.log("\nnote: --no-build skipped the app build. Run without it before a closeout.");

// The run's last line: the count and the minutes.
console.log("\n" + summaryLine("local", results, wallSecs / 60));
process.exit(results.some((r) => r.status === "fail") ? 1 : 0);
