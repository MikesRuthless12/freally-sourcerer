<script lang="ts">
  import { indexStateStore } from "../../lib/stores/index_state.svelte";
  import { resultsStore } from "../../lib/stores/results.svelte";
  import { queryStore } from "../../lib/stores/query.svelte";
  import StatsPopover from "./StatsPopover.svelte";
  import { selectionStore } from "../../lib/stores/selection.svelte";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { menuHoverStore } from "../../lib/stores/menu_hover.svelte";
  import { fileListStore } from "../../lib/stores/file_list.svelte";
  import { remoteStore } from "../../lib/stores/remote.svelte";
  import { themeStore } from "../../lib/stores/theme.svelte";
  import { formatBytes, formatCount } from "../../lib/util/format";
  import { dialogsStore } from "../../lib/stores/dialogs.svelte";
  import * as indexApi from "../../lib/ipc/index_api";
  import { t } from "../../lib/i18n/t";

  const matchCount = $derived(resultsStore.matchTotal.count);
  const matchExact = $derived(resultsStore.matchTotal.exact);

  // SRC-N07. The popover summarises the query that produced what is on
  // screen, so it reads the *running* source rather than the search
  // box, which may already hold the next keystroke.
  let statsOpen = $state(false);
  const statsSource = $derived(resultsStore.running?.source ?? queryStore.source);

  const phaseLabel = $derived.by(() => {
    const s = indexStateStore.state;
    switch (s.phase) {
      case "indexed": return t("status-indexed", { count: formatCount(s.files_total) });
      case "indexing": return t("status-indexing", { done: formatCount(s.files_indexed), total: formatCount(s.files_total) });
      case "paused": return t("status-paused");
      case "error": return t("status-error");
    }
  });

  const idleHint = $derived(`${t("status-ready")} · ${formatCount(indexStateStore.state.files_total)} ${t("statusbar-indexed-suffix")}`);

  // SRC-M21 — how many folders the scanner could not read. Polled once
  // when the index settles rather than on a timer: it only changes when
  // a scan runs, and a status bar has no business making an IPC call on
  // every repaint.
  let permissionBadge = $state(0);
  let lastPolledPhase: string | null = null;
  $effect(() => {
    const phase = indexStateStore.state.phase;
    if (phase === "indexing") {
      // Re-poll once the next scan settles.
      lastPolledPhase = null;
      return;
    }
    // `indexStateStore` reassigns the whole state object on every poll
    // (1 s while indexing, 5 s once settled), so this effect re-runs
    // even when nothing it reads changed. Without this guard the badge
    // issues an IPC round-trip every five seconds forever, and each one
    // clones the whole ledger under a mutex and re-serializes it — for
    // a number that only changes when a scan runs.
    if (phase === lastPolledPhase) return;
    lastPolledPhase = phase;
    let cancelled = false;
    void (async () => {
      try {
        const r = await indexApi.permissions();
        if (!cancelled) permissionBadge = r.denied;
      } catch {
        // The daemon may still be booting. Leaving the badge hidden is
        // the right failure: claiming "0 skipped" would be a lie.
      }
    })();
    return () => {
      cancelled = true;
    };
  });
</script>

{#if settingsStore.state.show_status_bar}
  <footer class="statusbar" role="status" aria-live="polite">
    <span class="seg pip {indexStateStore.state.phase}" title={t("statusbar-hotkey-hint", { hotkey: settingsStore.state.hotkey })}>
      <span class="dot"></span>
      <span>{phaseLabel}</span>
    </span>

    <!-- SRC-N07 — the count is the door to the statistics popover.
         A button rather than a span because it is one: clicking it opens
         a dialog, and a keyboard user has to be able to reach it. -->
    <button
      type="button"
      class="seg count"
      data-testid="result-count"
      disabled={remoteStore.active !== null}
      onclick={() => (statsOpen = remoteStore.active ? false : !statsOpen)}
      aria-haspopup="dialog"
      aria-expanded={statsOpen}
      title={t("stats-open-hint")}
    >
      <!-- How many files matched, not how many rows arrived. A filter over
           half a million files ships one page of them, so counting the
           rows would report the page size. `exact` is false when the
           search stopped at its candidate ceiling, and the trailing `+`
           is what stops a floor from reading as a total. -->
      {matchCount === 1
        ? t("status-result-count-one", { count: formatCount(matchCount) })
        : t("status-result-count-many", {
            count: matchExact ? formatCount(matchCount) : `${formatCount(matchCount)}+`
          })}
      {#if selectionStore.count > 0}
        {t("status-selection", { count: formatCount(selectionStore.count) })}
      {/if}
    </button>

    <!-- Build 13: the statistics count this PC's index, so none while another PC is searched. -->
    {#if statsOpen && !remoteStore.active}
      <StatsPopover source={statsSource} onClose={() => (statsOpen = false)} />
    {/if}

    {#if resultsStore.comparing}
      <!-- SRC-N22: `dupe:content` asks again until every file that shares a size has been
           compared; how far it has got, in words, never a spinner (nothing moves while idle). -->
      <span class="seg comparing" data-testid="comparing">
        {t("status-comparing-contents", {
          done: formatCount(resultsStore.comparing.done),
          total: formatCount(resultsStore.comparing.total)
        })}
      </span>
    {/if}

    {#if settingsStore.state.show_size_in_status_bar && selectionStore.count > 0}
      <span class="seg size">{t("status-selection-size", { size: formatBytes(selectionStore.bytes) })}</span>
    {/if}

    {#if resultsStore.lastQueryMs > 0}
      <span class="seg timing">{t("status-query-timing", { ms: resultsStore.lastQueryMs })}</span>
    {/if}

    {#if settingsStore.state.show_timing_badges && resultsStore.timings}
      <span class="seg lens-timings">
        {t("lens-filename")} {Math.round(resultsStore.timings.filename_ms)} ms
        · {t("lens-content")} {Math.round(resultsStore.timings.content_ms)} ms
        · {t("lens-audio")} {Math.round(resultsStore.timings.audio_ms)} ms
        · {t("lens-similarity")} {Math.round(resultsStore.timings.similarity_ms)} ms
      </span>
    {/if}

    <span class="seg endpoint">
      {#if fileListStore.active}
        {t("status-file-list", { name: fileListStore.label })}
      {:else if remoteStore.active}
        <!-- Build 13 (TASK-071): the other PC this window searches. -->
        <span data-testid="status-remote">{t("status-endpoint-remote", { name: remoteStore.active.name })}</span>
      {:else}
        {t("status-endpoint-local")}
      {/if}
    </span>

    {#if fileListStore.truncated}
      <span class="seg truncated">{t("status-file-list-truncated")}</span>
    {/if}

    <!-- SRC-M21 — the discoverability half. The report is reachable
         from Tools, but nobody opens a menu to check for a problem they
         do not know they have; a subtree that could not be read looks
         exactly like a subtree that was empty. Shown only when there is
         something to say. -->
    {#if permissionBadge > 0}
      <button
        type="button"
        class="seg denied"
        data-testid="permissions-badge"
        title={t("permissions-title")}
        onclick={() => dialogsStore.open("permission_health")}
      >
        {t("status-paths-skipped", { count: permissionBadge })}
      </button>
    {/if}

    <span class="seg hover-hint grow">{menuHoverStore.hint ?? idleHint}</span>

    <button
      type="button"
      class="theme-pip"
      aria-label={t("statusbar-cycle-theme")}
      title={`${t("settings-ui-theme")}: ${t(`theme-${themeStore.choice}`)}`}
      onclick={() => {
        themeStore.cycle();
        void settingsStore.save({ theme: themeStore.choice });
      }}
    >
      {themeStore.choice === "dark" ? "🌙" : themeStore.choice === "light" ? "☀" : "◐"}
    </button>
  </footer>
{/if}

<style>
  .statusbar {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 24px;
    padding: 0 8px;
    background: var(--kit-chassis-2);
    border-top: 1px solid var(--border);
    font-size: 12px;
    color: var(--text-secondary);
    user-select: none;
    box-shadow: inset 0 1px 0 var(--kit-lit-edge);
    font-variant-numeric: tabular-nums;
  }
  .seg {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }
  .pip .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  .pip.indexed .dot { background: var(--success); }
  .pip.indexing .dot { background: var(--warning); animation: pulse 1.2s ease-in-out infinite; }
  .pip.paused .dot { background: var(--text-secondary); }
  .pip.error .dot { background: var(--danger); }
  @keyframes pulse {
    0%, 100% { opacity: 0.4; }
    50% { opacity: 1; }
  }
  .grow {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* SRC-N07: the count reads as text until you hover it, because it is
     text that happens to open something — an underline on every search
     would be noise on the one segment that is always there. */
  .seg.count {
    border: 0;
    background: none;
    padding: 0;
    font: inherit;
    color: inherit;
    cursor: pointer;
  }
  .seg.count:hover,
  .seg.count:focus-visible {
    color: var(--accent-cyan);
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }
  .seg.denied {
    border: 0;
    background: none;
    padding: 0;
    font: inherit;
    color: var(--warning);
    cursor: pointer;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }
  .seg.denied:hover {
    color: var(--danger);
  }
  .theme-pip {
    background: transparent;
    border: 0;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 14px;
    padding: 0 4px;
  }
  .theme-pip:hover {
    color: var(--text-primary);
  }
</style>
