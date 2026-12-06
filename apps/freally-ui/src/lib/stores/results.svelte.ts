// Results store — last query handle + per-lens batches + lens timings.
//
// Phase 12 streaming model: the daemon emits `query:batch` notifications
// per lens (re-emitted as Tauri events by `daemon.rs`) plus a final
// `query:done` notification carrying the lens timings. The store listens
// for both, accumulates batches keyed by handle, and discards anything
// that doesn't match the active handle (defends against a stale
// notification arriving after a newer keystroke).
//
// Sequence-guarded: superseded `run()` calls cancel the prior handle so
// the daemon can drop in-flight work + reclaim memory.

import { similarityLimit } from "../similarity";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import * as ipcQuery from "../ipc/query";
import { t } from "../i18n/t";
import { ask as askDialog } from "@tauri-apps/plugin-dialog";
import { formatBytes, formatCount } from "../util/format";
import { toastStore } from "./toast.svelte";
import type {
  DidYouMean,
  HitGroup,
  LensId,
  LensTimings,
  QueryBatch,
  QueryDone,
  LensTotal,
  QueryHit
} from "../ipc/types";
import { columnsStore } from "./columns.svelte";
import { fileListStore } from "./file_list.svelte";
import { refineStore } from "./refine.svelte";
import { selectionStore } from "./selection.svelte";
import { sortStore } from "./sort.svelte";
import { recentSearchesStore } from "./recent_searches.svelte";
import { settingsStore } from "./settings.svelte";
import { typeFilterStore } from "./type_filter.svelte";
import * as ipcRemote from "../ipc/remote";
import { remoteErrorText, remoteHit, remoteStore } from "./remote.svelte";

/** Lens render order, mirrored from `ResultList`. Held here too so
 *  `visibleHits` walks the lenses in the order they appear on screen —
 *  an export should come out in reading order. */
export const LENS_ORDER: LensId[] = ["filename", "content", "audio", "similarity"];

/**
 * What a search asks the daemon, the same for the search and for its
 * statistics: the person's own term, and the kinds it is narrowed to (the
 * Filters toolbar, the sidebar, the Search menu) apart from it.
 *
 *   - No kind selected: nothing can match; `null`, nothing is asked.
 *   - Every kind and nothing typed: "Everything" mode, a bare `*`
 *     (voidtools-Everything parity).
 *   - Otherwise the term as typed, and the kinds as their own filter.
 *
 * Apart, because the daemon reads Search › Enable Regex into the term
 * alone (found 2026-11-17: glued into the source, the kinds became part
 * of the pattern, and the empty search's `*` failed to compile). Regex is
 * on only when there is a term to read as one.
 */
export function searchRequest(source: string): { source: string; opts: ipcQuery.RunOpts } | null {
  if (typeFilterStore.isNoneSelected()) return null;
  const term = source.trim();
  const filter = typeFilterStore.toQueryFragment();
  const opts = settingsStore.state.search_opts;
  return {
    source: term.length === 0 && filter.length === 0 ? "*" : term,
    opts: {
      filter,
      strict_everything: settingsStore.state.strict_everything_mode,
      // SRC-M23 — the whole toggle set, not just the phonetic one.
      search_opts: { ...opts, enable_regex: (opts?.enable_regex ?? false) && term.length > 0 },
      // SRC-M24 — the daemon sorts too, and `freally search` reads it
      // straight from there, so the toggle has to cross the wire and
      // not just reach the client-side comparator.
      natural_sort: settingsStore.state.natural_sort
    }
  };
}

interface RunningQuery {
  handle: string;
  source: string;
  startedAt: number;
}

class ResultsStore {
  running = $state<RunningQuery | null>(null);
  batches = $state<QueryBatch[]>([]);
  timings = $state<LensTimings | null>(null);
  lastQueryMs = $state(0);
  /** SRC-M11 — set only when a query matched nothing and the daemon
   *  found a plausible correction. Cleared at the start of every run so
   *  a stale suggestion never outlives the search that produced it. */
  didYouMean = $state<DidYouMean | null>(null);
  /** Per-lens match counts from the last `query:done`. Empty until one
   *  arrives, and on a daemon too old to send them. */
  totals = $state<LensTotal[]>([]);
  /** SRC-N22, `dupe:content`: how far the comparing has got, while files
   *  are left to compare. The search asks again until none are. */
  comparing = $state<{ done: number; total: number } | null>(null);
  /** How many searches have finished: the results area carries it, so a
   *  test (or anything else) can wait for the search it started, never
   *  for the list to merely look still. */
  doneCount = $state(0);
  private seq = 0;
  private batchUnlisten: UnlistenFn | null = null;
  private doneUnlisten: UnlistenFn | null = null;
  /** The one registration in flight, which every caller waits for. */
  private listenersReady: Promise<void> | null = null;
  /** `query_run` calls still waiting for their handle, and what the
   *  daemon sent meanwhile. A small index answers in well under a
   *  millisecond, so a query's batches routinely arrive before the reply
   *  that names their handle; dropped as strangers, they showed "No
   *  matches" for a search that matched. */
  private awaitingHandle = 0;
  private early: Array<{ batch: QueryBatch } | { done: QueryDone }> = [];
  /** The property columns the last search asked values for (`null`
   *  before the first search). */
  private askedColumns: string[] | null = null;

  /** Whether a property column in `keys` was not asked for by the search
   *  that filled the rows, so it shows blank: added, shown again, or
   *  brought by another profile or a kind's layout (Build 4 closeout's
   *  code review). Searched again, it is filled. */
  lacksColumns(keys: string[]): boolean {
    const asked = this.askedColumns;
    return asked !== null && keys.some((k) => !asked.includes(k));
  }

  async ensureListeners() {
    // One registration, claimed before awaiting: two `run()` calls can
    // interleave (each awaits `cancelRunning()` first), and both would
    // otherwise register, leaking the first unlisten handle and handling
    // every batch twice. Every caller waits for it: the second returned at
    // once while the first was still registering, and ran its query before
    // anything listened, losing its batches and its done and staying
    // loading (Gemini's review, B-43).
    if (this.batchUnlisten && this.doneUnlisten) return;
    this.listenersReady ??= this.registerListeners().finally(() => {
      this.listenersReady = null;
    });
    await this.listenersReady;
  }

  private async registerListeners() {
    if (!this.batchUnlisten) {
      this.batchUnlisten = await listen<QueryBatch>("query:batch", (e) => {
        if (this.awaitingHandle > 0 && !this.running) this.early.push({ batch: e.payload });
        else this.takeBatch(e.payload);
      });
    }
    if (!this.doneUnlisten) {
      this.doneUnlisten = await listen<QueryDone>("query:done", (e) => {
        if (this.awaitingHandle > 0 && !this.running) this.early.push({ done: e.payload });
        else this.takeDone(e.payload);
      });
    }
  }

  private takeBatch(batch: QueryBatch) {
    const cur = this.running;
    if (!cur || cur.handle !== batch.handle) return;
    // Replace any prior batch for the same lens (handles partial
    // streaming where the daemon emits multiple batches per lens —
    // for Phase 12 each lens emits one batch; keep the contract
    // forward-compatible).
    const next = this.batches.filter((b) => b.lens !== batch.lens);
    next.push(batch);
    this.batches = next;
  }

  private takeDone(done: QueryDone) {
    const cur = this.running;
    if (!cur || cur.handle !== done.handle) return;
    this.timings = done.timings;
    this.lastQueryMs = Math.round(performance.now() - cur.startedAt);
    this.didYouMean = done.did_you_mean ?? null;
    this.totals = done.totals ?? [];
    this.running = null;
    this.doneCount += 1;
    this.compareAgain(cur.source);
    void this.askToRead(cur.source);
  }

  /** Build 9 (TASK-053): the search a checksum may read widely for, once the
   *  person agreed; the passes that carry it on keep the answer. */
  private wideAgreedFor: string | null = null;

  /** A checksum that would read past the bounds reads nothing until the
   *  person agrees; then the same search runs with their yes. */
  private async askToRead(source: string) {
    const total = this.totals.find((t) => t.lens === "filename");
    const files = total?.ask_files ?? 0;
    if (files === 0) return;
    const question = t("checksum-ask", { files: formatCount(files), size: formatBytes(total?.ask_bytes ?? 0) });
    if (!(await askDialog(question, { kind: "warning" }))) return;
    this.wideAgreedFor = source;
    await this.run(source, { again: true });
  }

  /** SRC-N22: a `dupe:content` pass that ran out of time says how many
   *  files it did not reach, and is asked again, which carries on from the
   *  hashes the daemon kept. A pass that made no progress ends it: never a
   *  search that runs forever. */
  private compareAgain(source: string) {
    const total = this.totals.find((t) => t.lens === "filename");
    const left = total?.compare_left ?? 0;
    const before = this.comparing;
    if (left === 0 || (before !== null && left >= before.total - before.done)) {
      this.comparing = null;
      return;
    }
    const all = total?.to_compare ?? left;
    this.comparing = { done: all - left, total: all };
    void this.run(source, { again: true });
  }

  /** Takes what arrived early for `handle` (null: nothing is taken), and
   *  forgets the rest once no `query_run` is still waiting for its own. */
  private adoptEarly(handle: string | null) {
    const mine = this.early.filter((n) => ("batch" in n ? n.batch : n.done).handle === handle);
    this.early =
      this.awaitingHandle > 0
        ? this.early.filter((n) => ("batch" in n ? n.batch : n.done).handle !== handle)
        : [];
    for (const n of mine) {
      if ("batch" in n) this.takeBatch(n.batch);
      else this.takeDone(n.done);
    }
  }

  /** `again`: the same search asked again to carry on comparing contents
   *  (SRC-N22), which keeps what is on screen until its answer comes. */
  async run(source: string, { again = false }: { again?: boolean } = {}) {
    const my = ++this.seq;
    // The property columns on screen, and what the sort reads (Sort by › Length: `duration`).
    const propertyColumns = [...new Set([...columnsStore.propertyKeys, ...sortStore.propertyKeys])];
    this.askedColumns = propertyColumns;
    if (!again) {
      // SRC-M22 — feed the sidebar's Recent list. Fire-and-forget: a
      // settings write must never delay a keystroke-rate search, and a
      // failed one is not worth failing the query over.
      void recentSearchesStore.record(source).catch(() => {});
      this.comparing = null;
      this.totals = [];
    }
    // Drop the previous suggestion before anything else: it belongs to
    // the query being replaced, and leaving it up while the new one
    // runs would offer a correction for a term no longer on screen.
    this.didYouMean = null;
    // SRC-M03: an imported file list catalogues a volume the daemon
    // has never indexed, so it answers its own queries. Cancel any
    // in-flight daemon work first — a stale batch arriving afterwards
    // would overwrite the list's results.
    if (fileListStore.active) {
      await this.cancelRunning();
      if (my !== this.seq) return;
      const hits = fileListStore.search(source);
      this.batches = [{ handle: "file-list", lens: "filename", hits, done: true }];
      selectionStore.clear();
      this.timings = null;
      this.lastQueryMs = 0;
      // Finished, as a daemon search is when its done arrives (found
      // 2026-11-17: a search a file list answered was never counted).
      this.doneCount += 1;
      return;
    }
    // Build 13 (TASK-071): connected to another PC's Sourcerer, the search is that PC's,
    // its rows badged with its name. It is asked the words as typed: its own index, its
    // own settings, names and folders only.
    if (remoteStore.active) {
      await this.cancelRunning();
      if (my !== this.seq) return;
      const pc = remoteStore.active.name;
      const started = performance.now();
      let hits: QueryHit[] = [];
      // The kinds the Filters toolbar narrows to go with the words (the review of Build 13
      // found them ignored); none chosen, nothing is asked.
      const request = searchRequest(source);
      try {
        if (request) {
          const limit = settingsStore.state.default_lens_result_limits.filename;
          const query = [request.opts.filter, request.source].filter((s) => s && s.length > 0).join(" ");
          const found = await ipcRemote.search(query, limit);
          hits = found.rows.map((row) => remoteHit(row, pc));
        }
      } catch (e) {
        if (my !== this.seq) return;
        toastStore.error(t("toast-search-failed", { error: remoteErrorText(e) }), e);
      }
      if (my !== this.seq) return;
      this.batches = [{ handle: "remote", lens: "filename", hits, done: true }];
      selectionStore.clear();
      this.timings = null;
      this.lastQueryMs = Math.round(performance.now() - started);
      this.doneCount += 1;
      return;
    }
    // Cancel + drop the previous in-flight handle so the daemon doesn't
    // grow per-keystroke memory.
    await this.cancelRunning();
    const request = searchRequest(source);
    // A new search forgets the yes; the passes that carry one on keep it.
    if (!again) this.wideAgreedFor = null;
    if (request) request.opts.wide_checksums_ok = this.wideAgreedFor === source;
    if (!request) {
      if (my !== this.seq) return;
      this.batches = [];
      this.timings = null;
      this.lastQueryMs = 0;
      // Nothing to ask, and finished all the same.
      this.doneCount += 1;
      return;
    }
    await this.ensureListeners();
    const t0 = performance.now();
    let handle: string;
    this.awaitingHandle += 1;
    try {
      ({ handle } = await ipcQuery.run(request.source, {
        ...request.opts,
        per_lens_limits: {
          ...settingsStore.state.default_lens_result_limits,
          // Build 7 (TASK-040): nothing asked while the lens is off or hidden.
          similarity: similarityLimit(settingsStore.state)
        },
        // SRC-N06 — only the property columns actually on screen. The
        // daemon reads its property cache for these and nothing else,
        // so the default profile costs exactly what it did before.
        property_columns: propertyColumns
      }));
    } catch (e) {
      // A search that throws leaves the previous batches in place or an
      // empty list, both of which read as "no matches" — the one outcome
      // the user cannot tell apart from a working search that found
      // nothing. Say it failed.
      console.warn("[results] run failed:", e);
      toastStore.error(t("toast-search-failed", { error: String(e) }), e);
      this.awaitingHandle -= 1;
      this.adoptEarly(null);
      return;
    }
    this.awaitingHandle -= 1;
    if (my !== this.seq) {
      this.adoptEarly(null);
      try {
        await ipcQuery.cancel(handle);
      } catch {
        /* best-effort */
      }
      return;
    }
    // Empty the batches as soon as a new query starts so the UI doesn't
    // flash stale results between keystrokes. The selection goes with
    // them: ids from the old result set would keep inflating the
    // status bar's "N selected" against a set that no longer holds
    // them, while the byte total and the copy verbs — which do filter
    // against the current batches — reported something different.
    if (!again) {
      this.batches = [];
      selectionStore.clear();
    }
    this.timings = null;
    this.running = { handle, source, startedAt: t0 };
    this.adoptEarly(handle);
  }

  async cancel() {
    const r = this.running;
    if (!r) return;
    await ipcQuery.cancel(r.handle);
    this.running = null;
  }

  /** Drop the in-flight handle, tolerating a daemon that has already
   *  forgotten it. Clears `running` before awaiting so a late batch
   *  for the old handle is discarded by the listener's guard. */
  private async cancelRunning() {
    const prior = this.running?.handle;
    if (!prior) return;
    this.running = null;
    try {
      await ipcQuery.cancel(prior);
    } catch (e) {
      console.warn("[results] cancel-prior failed:", e);
    }
  }

  /** Every hit currently on screen, across all lenses. The single
   *  answer to "what is the user looking at" — export, select-all, and
   *  the status-bar count all read it, so they cannot disagree.
   *
   *  Goes through `viewForLens`, which is the same function the lens
   *  sections render from: that is what makes "visible" mean visible
   *  rather than "returned by the daemon". Reading the batches directly
   *  would count hits in a lens the user has switched off, and
   *  duplicate-cluster members that grouping dropped. */
  /*
   * `$derived.by`, not a getter. Building this list copies and sorts
   * every lens's hits, and it is read from a lot of places that each
   * assumed they were the only one: the preview pane reads it twice per
   * selection change, Quick Look three times per arrow key, and the
   * status bar on every render. As a getter that was a full rebuild
   * each time; as a `$derived` it is computed once per change to the
   * batches, the sort, or the lens toggles, and every reader after that
   * is a field read.
   */
  visibleHits: QueryHit[] = $derived(
    LENS_ORDER.flatMap((lens) => {
      if (settingsStore.state.lens_visibility[lens] === false) return [];
      const view = this.viewForLens(lens);
      // Sorted the way `LensSection` renders it, so this really is the
      // order on screen — export, select-all, the status-bar count and
      // Quick Look's arrow keys all read this, and before SRC-M22 they
      // disagreed the moment a column sort was active. Grouped
      // (duplicate-cluster) batches keep the daemon's order: re-sorting
      // them would break the clusters apart.
      return view.groups.length > 0 ? view.hits : sortStore.applied(view.hits);
    })
  );

  /** What the search found: every row on screen but You might mean's, which
   *  are names like the search, not finds (Build 7's app leg, 2026-11-22).
   *  The status bar counts these, and Export Results, Select All and Invert
   *  Selection take them: never a near name nobody searched for. */
  foundHits: QueryHit[] = $derived(this.visibleHits.filter((h) => h.lens !== "similarity"));

  /** `file_id` → hit, over the same list. Quick Look walks this per
   *  arrow key and the preview pane per selection change; a linear
   *  `find` over a few hundred hits each time is work neither of them
   *  needs to repeat. */
  #byId: Map<string, QueryHit> = $derived(
    new Map(this.visibleHits.map((h) => [h.file_id, h]))
  );

  /**
   * The on-screen hit with this id, or null.
   *
   * Reads the visible list rather than the raw batches: a row belonging
   * to a lens the user has switched off is not on screen, and nothing
   * should be previewing or Quick Looking it. Three call sites had
   * rolled this by hand and two of them searched the raw batches, so
   * a hidden lens could still drive the preview pane.
   */
  hitById(id: string): QueryHit | null {
    return this.#byId.get(id) ?? null;
  }

  get total(): number {
    return this.visibleHits.length;
  }

  /** What the status bar shows: how many files matched, which is not how
   *  many rows arrived.
   *
   *  A filter over half a million files ships one page of them, so
   *  counting the rows reports the page size — Everything says "531,129
   *  objects" for exactly this query and Freally used to say 1,000.
   *
   *  Falls back to the row count in the three cases where the daemon's
   *  number would be the wrong one to show:
   *
   *  - a refinement is active, so the user narrowed the rows themselves
   *    and expects to see what survived;
   *  - a lens is hidden, so the daemon counted rows that are not on
   *    screen;
   *  - the daemon sent no totals at all, being older than this field.
   */
  get matchTotal(): { count: number; exact: boolean } {
    const hidden = this.batches.some(
      (b) => settingsStore.state.lens_visibility[b.lens] === false
    );
    if (refineStore.active || hidden || this.totals.length === 0) {
      return { count: this.foundHits.length, exact: true };
    }
    let count = 0;
    let exact = true;
    for (const t of this.totals) {
      if (t.lens === "similarity") continue;
      count += t.matched;
      if (t.truncated) exact = false;
    }
    return { count, exact };
  }

  /** Hits the daemon returned, before refinement — but still only for
   *  lenses that are on screen. The refine bar shows both so
   *  "1,204 → 12" reads as a narrowing, not a new search. */
  get totalUnrefined(): number {
    return this.batches.reduce(
      (n, b) => n + (settingsStore.state.lens_visibility[b.lens] === false ? 0 : b.hits.length),
      0
    );
  }

  /** What a lens section should render: hits narrowed by the active
   *  refinement chips, with any duplicate clusters re-offset to match.
   *  Groups are rebuilt rather than passed through because their
   *  `start`/`len` index into the *unrefined* rows — reusing them
   *  after a filter would slice the wrong rows. A cluster that loses
   *  all but one member stops being a duplicate group and is dropped. */
  viewForLens(lens: LensId): { hits: QueryHit[]; groups: HitGroup[] } {
    const batch = this.batches.find((b) => b.lens === lens);
    const hits = batch?.hits ?? [];
    const groups = batch?.groups ?? [];
    if (!refineStore.active) return { hits, groups };
    if (groups.length === 0) {
      return { hits: refineStore.apply(hits), groups: [] };
    }
    const outHits: QueryHit[] = [];
    const outGroups: HitGroup[] = [];
    for (const g of groups) {
      const kept = refineStore.apply(hits.slice(g.start, g.start + g.len));
      if (kept.length < 2) continue;
      outGroups.push({ ...g, start: outHits.length, len: kept.length });
      outHits.push(...kept);
    }
    return { hits: outHits, groups: outGroups };
  }
}

export const resultsStore = new ResultsStore();
