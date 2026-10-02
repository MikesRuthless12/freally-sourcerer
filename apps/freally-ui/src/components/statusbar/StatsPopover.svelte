<script lang="ts">
  // SRC-N07 — what the status-bar result count opens onto.
  //
  // Everything here is computed daemon-side over the whole result set,
  // not over the page on screen: "how much is this" has to count the
  // half-million files that matched, not the twenty-five rendered.
  import { onMount } from "svelte";
  import * as ipcQuery from "../../lib/ipc/query";
  import { resultsStore } from "../../lib/stores/results.svelte";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { formatBytes, formatCount, formatDateMs } from "../../lib/util/format";
  import { propertyLabel } from "../../lib/properties";
  import { t } from "../../lib/i18n/t";
  import ReportButton from "../common/ReportButton.svelte";
  import type { ResultStats } from "../../lib/ipc/types";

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
        const s = await ipcQuery.stats(source, {
          strict_everything: settingsStore.state.strict_everything_mode,
          search_opts: settingsStore.state.search_opts,
          natural_sort: settingsStore.state.natural_sort
        });
        if (!cancelled) stats = s;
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

  /** Bar width as a percentage of the biggest count in a series. */
  function pct(count: number, max: number): number {
    return max > 0 ? Math.max(2, Math.round((count / max) * 100)) : 0;
  }
</script>

<svelte:window onkeydown={onKey} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="scrim" onclick={onClose}></div>
<div class="popover" role="dialog" aria-label={t("stats-title")} aria-modal="false">
  <header>
    <h2>{t("stats-title")}</h2>
    <button type="button" class="close" onclick={onClose} aria-label={t("close")}>×</button>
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
      <section>
        <h3>{t("stats-by-kind")}</h3>
        {@render breakdown(stats.by_kind)}
      </section>
    {/if}

    {#if stats.by_extension.length > 0}
      <section>
        <h3>{t("stats-by-extension")}</h3>
        {@render breakdown(stats.by_extension)}
      </section>
    {/if}

    {#each stats.histograms ?? [] as h (h.key)}
      <section>
        <h3>{propertyLabel(h.key)}</h3>
        <ul class="bars">
          {#each h.buckets as b (b.label)}
            <li>
              <span class="bar-label">{b.label}</span>
              <span
                class="bar"
                style="width: {pct(b.count, Math.max(...h.buckets.map((x) => x.count)))}%"
              ></span>
              <span class="bar-count">{formatCount(b.count)}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {/if}
</div>

{#snippet breakdown(rows: { key: string; count: number; bytes: number }[])}
  <ul class="bars">
    {#each rows as r (r.key)}
      <li>
        <span class="bar-label">{r.key}</span>
        <span class="bar" style="width: {pct(r.count, Math.max(...rows.map((x) => x.count)))}%"
        ></span>
        <span class="bar-count">{formatCount(r.count)} · {bytes(r.bytes)}</span>
      </li>
    {/each}
  </ul>
{/snippet}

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
    background: var(--bg-surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 10px 30px rgb(0 0 0 / 40%);
    padding: 10px 12px 14px;
    color: var(--text-primary);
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
  .close {
    background: transparent;
    border: 0;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 16px;
    line-height: 1;
  }
  .close:hover {
    color: var(--accent-cyan);
  }
  .hint,
  .loading,
  .error {
    font-size: 12px;
    color: var(--text-secondary);
    margin: 6px 0;
  }
  .error {
    color: var(--accent-red, #e06c75);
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
  .bars li {
    display: grid;
    grid-template-columns: 90px 1fr auto;
    gap: 8px;
    align-items: center;
    font-size: 12px;
    padding: 1px 0;
  }
  .bar-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-secondary);
  }
  .bar {
    display: block;
    height: 8px;
    background: var(--accent-cyan);
    border-radius: 2px;
    min-width: 2px;
  }
  .bar-count {
    color: var(--text-secondary);
    white-space: nowrap;
  }
</style>
