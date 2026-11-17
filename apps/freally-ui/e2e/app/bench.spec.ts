import { mkdirSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { expect, invoke, restartApp, RESULTS, search, startedInMs, test } from "./window";

/**
 * The benchmarks (TASK-031C; the owner, 2026-10-24: *"does any benchmarks if it needs to"*), each
 * against its budget on the release app, the way Freally Takelight's `tune:bench` holds its own:
 * start-up to the search bar; the first index of a 10,000-file tree; a keystroke to its answer
 * over that index; filtered searches over it; a changed file reaching the results. Each number is
 * printed with its budget every run, so a slower build shows before it fails.
 *
 * ⚠ The leg's copy is portable and not elevated, so it follows a folder by scans alone (no
 * volume journal: `index_renamed` in the indexer's service): a changed file reaches the results
 * through Rescan Now, and that is what is timed.
 *
 * The tree is the leg's own, made here and taken away at the end: its files out of the index
 * first (deleted and rescanned, which proves a rescan forgets what is gone), then the folder.
 */

/** Each budget, in ms. */
const BUDGET = {
  startup: 15_000,
  firstIndex: 60_000,
  keystroke: 500,
  filtered: 750,
  rescan: 15_000
};

// ⚠ No `srcfx` in any name here, so no other spec's search finds the tree; and no `srcbench`
// in its folders' names, so a search for `srcbench` counts its files alone.
const TREE = resolve(RESULTS, "bench-tree");
const FOLDERS = 100;
const PER_FOLDER = 100;
const FILES = FOLDERS * PER_FOLDER;
const pad = (n: number) => String(n).padStart(3, "0");
const fileName = (folder: number, file: number) => `srcbench-${pad(folder)}-${pad(file)}.dat`;
const ID = "bench-tree-of-the-app-leg";

/** The number the status bar's count says now ("10,000 results"). */
async function countNow(page: Page): Promise<number> {
  const text = (await page.getByTestId("result-count").textContent()) ?? "";
  const first = /\d[\d,]*/.exec(text)?.[0];
  if (!first) throw new Error(`no count in the status bar: "${text}"`);
  return Number(first.replace(/,/g, ""));
}

/** The number the status bar's count says once `query` has been searched. */
async function counted(page: Page, query: string): Promise<number> {
  await search(page, query);
  return countNow(page);
}

/** How long `act` took, in ms. */
async function timed(act: () => Promise<unknown>): Promise<number> {
  const began = performance.now();
  await act();
  return performance.now() - began;
}

const median = (values: number[]) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)]!;

/** Waits until `query` counts `want`, searching again every quarter second; how long it took. */
async function untilCounted(page: Page, query: string, want: number, limit: number): Promise<number> {
  const began = performance.now();
  let last = Number.NaN;
  while (performance.now() - began < limit * 2) {
    last = await counted(page, query);
    if (last === want) return performance.now() - began;
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error(`"${query}" still counted ${last}, not ${want}, after ${Math.round(limit * 2)} ms`);
}

/** One benchmark's line in the run's output, and its budget held (softly: every number is measured). */
function held(what: string, ms: number, budget: number): void {
  console.log(`  bench: ${what}: ${Math.round(ms)} ms (budget ${budget} ms)`);
  expect.soft(ms, `${what}: ${Math.round(ms)} ms, over its ${budget} ms budget`).toBeLessThanOrEqual(budget);
}

test("start-up to the search bar, within its budget @bench-startup", async () => {
  test.setTimeout(180_000);
  const page = await restartApp();
  await expect(page.getByTestId("search-input")).toBeVisible();
  held("start-up to the search bar (the leg's own connection included)", startedInMs(), BUDGET.startup);
});

test("a 10,000-file tree indexed, searched, filtered and rescanned, each within its budget @bench-first-index @bench-keystroke @bench-filtered @bench-rescan", async ({
  window: page
}) => {
  test.setTimeout(420_000);
  rmSync(TREE, { recursive: true, force: true });
  for (let folder = 0; folder < FOLDERS; folder++) {
    const dir = join(TREE, `d${pad(folder)}`);
    mkdirSync(dir, { recursive: true });
    for (let file = 0; file < PER_FOLDER; file++) writeFileSync(join(dir, fileName(folder, file)), "x");
  }
  try {
    // The first index: from the folder added to every file found.
    const added = performance.now();
    await invoke(page, "folders_add", {
      folder: {
        id: ID,
        path: TREE,
        monitor_changes: true,
        buffer_kb: 0,
        rescan_on_full_buffer: true,
        rescan_schedule: { kind: "never" }
      }
    });
    await untilCounted(page, "srcbench", FILES, BUDGET.firstIndex);
    held(`the first index of ${FILES} files`, performance.now() - added, BUDGET.firstIndex);

    // A keystroke to its answer: one file by its whole name, a dozen times over the index.
    const keystrokes: number[] = [];
    for (let i = 0; i < 12; i++) {
      const name = fileName((i * 37) % FOLDERS, (i * 53) % PER_FOLDER).replace(/\.dat$/, "");
      keystrokes.push(await timed(() => search(page, name)));
      expect(await countNow(page), name).toBe(1);
    }
    held("a keystroke to its answer (the median of 12)", median(keystrokes), BUDGET.keystroke);

    // Filtered searches: by extension, by size, by folder; each answer counted.
    const filters: [string, number][] = [
      ["srcbench ext:dat", FILES],
      ["srcbench size:<1kb", FILES],
      ["srcbench path:d042", PER_FOLDER],
      ["srcbench-007 ext:dat", PER_FOLDER],
      ["srcbench path:bench-tree size:<1kb", FILES]
    ];
    const filtered: number[] = [];
    for (const [query, want] of filters) {
      filtered.push(await timed(() => search(page, query)));
      expect(await countNow(page), query).toBe(want);
    }
    held(`a filtered search (the median of ${filters.length})`, median(filtered), BUDGET.filtered);

    // A changed file reaching the results: one added, one deleted, the folder rescanned.
    writeFileSync(join(TREE, "d000", "srcbench-new.dat"), "x");
    unlinkSync(join(TREE, "d000", fileName(0, 0)));
    const rescanned = performance.now();
    await invoke(page, "folders_rescan", { id: ID });
    await untilCounted(page, "srcbench-new", 1, BUDGET.rescan);
    await untilCounted(page, fileName(0, 0).replace(/\.dat$/, ""), 0, BUDGET.rescan);
    held("a changed file reaching the results (Rescan Now)", performance.now() - rescanned, BUDGET.rescan);
  } finally {
    // Out of the index before the folder leaves the list: a removed folder's rows stay
    // (Live-To-Do record 46), and no other spec may find the tree. ⚠ Emptied, its root kept:
    // a rescan spares a root it cannot read, as an unplugged drive's files are kept.
    for (let folder = 0; folder < FOLDERS; folder++)
      rmSync(join(TREE, `d${pad(folder)}`), { recursive: true, force: true });
    const listed = await invoke<{ id: string }[]>(page, "folders_list").catch(() => []);
    if (listed.some((f) => f.id === ID)) {
      await invoke(page, "folders_rescan", { id: ID }).catch(() => undefined);
      await untilCounted(page, "srcbench", 0, 30_000).catch(() => undefined);
      await invoke(page, "folders_remove", { id: ID }).catch(() => undefined);
    }
    rmSync(TREE, { recursive: true, force: true });
  }
  // ⛔ Gone from the results, the leg's own still found.
  expect(await counted(page, "srcbench")).toBe(0);
  expect(await counted(page, "srcfx-notes")).toBe(1);
});
