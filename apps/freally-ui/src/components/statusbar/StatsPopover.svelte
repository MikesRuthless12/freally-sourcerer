<script lang="ts">
  // SRC-N07 — what the status-bar result count opens onto.
  //
  // Everything here is computed daemon-side over the whole result set,
  // not over the page on screen: "how much is this" has to count the
  // half-million files that matched, not the twenty-five rendered.
  import { onMount } from "svelte";
  import * as ipcQuery from "../../lib/ipc/query";
  import { resultsStore, searchRequest } from "../../lib/stores/results.svelte";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { formatBytes, formatCount, formatDateMs } from "../../lib/util/format";
  import { propertyLabel } from "../../lib/properties";
  import { t } from "../../lib/i18n/t";
  import ReportButton from "../common/ReportButton.svelte";
  import BarsScreen from "../plot/BarsScreen.svelte";
  import type { ResultStats } from "../../lib/ipc/types";
  import IconButton from "../kit/IconButton.svelte";

  interface Props {
    source: string;
    onClose: () => void;
  }
  let { source, onClose }: Props = $props();

  let stats = $state<ResultStats | null>(null);
  let error = $state<string | null>(null);

  const sizeFormat = $derived(settingsStore.state.size_format);

  function bytes(n: number): string {
    return formatBytes(n, sizeFormat);
  }

  onMount(() => {
    let cancelled = false;
    void (async () => {
      try {
        // What the search on screen asked, kinds included (found
        // 2026-11-17: without them, the summary counted files the
        // Filters toolbar had left out).
        // With every kind switched off the search finds nothing and asks
        // nothing: that is a summary too, never a wait.
        const request = searchRequest(source);
        const s: ResultStats | null = request
          ? await ipcQuery.stats(request.source, request.opts)
          : { files: 0, folders: 0, total_bytes: 0, by_extension: [], by_kind: [] };
        if (!cancelled && s) stats = s;
      } catch (e) {
        // Saying nothing would read as "this result set has no
        // statistics", which is a different claim from "the daemon did
        // not answer".
        if (!cancelled) error = String(e);
      }
    })();
    return () => {
      cancelled = true;
    };
  });

  function onKey(ev: KeyboardEvent) {
    if (ev.key === "Escape") onClose();
  }

  // THE FLEET DISPLAY — each breakdown is a screen of lying bars on the
  // plot kit: a bar as long as its count's share of the longest, and the
  // exact figure beside it (the count, and for kinds and extensions the
  // bytes those files hold).
  const breakdown = (rows: { key: string; count: number; bytes: number }[]) =>
    rows.map((r) => ({
      label: r.key,
      value: r.count,
      figure: `${formatCount(r.count)} · ${bytes(r.bytes)}`
    }));
</script>

<svelte:window onkeydown={onKey} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="scrim" onclick={onClose}></div>
<div class="popover" role="dialog" aria-label={t("stats-title")} aria-modal="false">
  <header>
    <h2>{t("stats-title")}</h2>
    <IconButton label={t("close")} onclick={onClose} size="sm">{#snippet icon()}<span aria-hidden="true">×</span>{/snippet}</IconButton>
  </header>

  {#if error}
    <p class="error">{t("stats-failed", { error })}<ReportButton message={error} /></p>
  {:else if !stats}
    <p class="loading">{t("stats-loading")}</p>
  {:else}
    {#if stats.truncated}
      <p class="hint">{t("stats-truncated")}</p>
    {/if}

    <dl class="totals">
      <div><dt>{t("stats-files")}</dt><dd>{formatCount(stats.files)}</dd></div>
      <div><dt>{t("stats-folders")}</dt><dd>{formatCount(stats.folders)}</dd></div>
      <div><dt>{t("stats-total-bytes")}</dt><dd>{bytes(stats.total_bytes)}</dd></div>
      {#if stats.duplicates}
        <!-- SRC-N24 (Build 7, TASK-041B): what keeping one of each group frees. -->
        <div data-testid="stats-dupe-groups"><dt>{t("stats-dupe-groups")}</dt><dd>{formatCount(stats.duplicates.groups)}</dd></div>
        <div data-testid="stats-dupe-freed"><dt>{t("stats-dupe-freed")}</dt><dd>{bytes(stats.duplicates.freed)}</dd></div>
      {/if}
    </dl>

    {#if stats.largest || stats.oldest || stats.newest}
      <section>
        <h3>{t("stats-extremes")}</h3>
        <ul class="extremes">
          {#if stats.largest}
            <li>
              <span class="tag">{t("stats-largest")}</span>
              <span class="name" title={stats.largest.path}>{stats.largest.name}</span>
              <span class="value">{bytes(stats.largest.size)}</span>
            </li>
          {/if}
          {#if stats.oldest}
            <li>
              <span class="tag">{t("stats-oldest")}</span>
              <span class="name" title={stats.oldest.path}>{stats.oldest.name}</span>
              <span class="value">{formatDateMs(stats.oldest.modified_ms)}</span>
            </li>
          {/if}
          {#if stats.newest}
            <li>
              <span class="tag">{t("stats-newest")}</span>
              <span class="name" title={stats.newest.path}>{stats.newest.name}</span>
              <span class="value">{formatDateMs(stats.newest.modified_ms)}</span>
            </li>
          {/if}
        </ul>
      </section>
    {/if}

    {#if stats.by_kind.length > 0}
      <section class="drawn">
        <BarsScreen title={t("stats-by-kind")} rows={breakdown(stats.by_kind)} />
      </section>
    {/if}

    {#if stats.by_extension.length > 0}
      <section class="drawn">
        <BarsScreen title={t("stats-by-extension")} rows={breakdown(stats.by_extension)} />
      </section>
    {/if}

    {#each (stats.histograms ?? []).filter((h) => h.buckets.length > 0) as h (h.key)}
      <section class="drawn">
        <BarsScreen
          title={propertyLabel(h.key)}
          rows={h.buckets.map((b) => ({ label: b.label, value: b.count, figure: formatCount(b.count) }))}
        />
      </section>
    {/each}
  {/if}
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 60;
  }
  .popover {
    position: fixed;
    right: 12px;
    bottom: 34px;
    z-index: 61;
    width: 380px;
    max-height: 70vh;
    overflow-y: auto;
    background: var(--color-menu-bg);
    border: 1px solid var(--color-ctl-line);
    border-radius: var(--kit-r-md);
    box-shadow: var(--kit-raise);
    padding: 10px 12px 14px;
    color: var(--text-primary);
    animation: kit-open var(--kit-t-open) var(--kit-ease);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 14px;
  }
  h3 {
    margin: 12px 0 4px;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-secondary);
  }

  .hint,
  .loading,
  .error {
    font-size: 12px;
    color: var(--text-secondary);
    margin: 6px 0;
  }
  .error {
    color: var(--danger);
  }
  .totals {
    display: flex;
    gap: 16px;
    margin: 8px 0 0;
  }
  .totals div {
    display: flex;
    flex-direction: column;
  }
  dt {
    font-size: 11px;
    color: var(--text-secondary);
  }
  dd {
    margin: 0;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .extremes li {
    display: grid;
    grid-template-columns: 64px 1fr auto;
    gap: 8px;
    align-items: baseline;
    font-size: 12px;
    padding: 2px 0;
  }
  .tag {
    color: var(--text-secondary);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* A drawn breakdown: the plot kit's screen, with room above it. */
  .drawn {
    margin-top: 12px;
  }</style>
