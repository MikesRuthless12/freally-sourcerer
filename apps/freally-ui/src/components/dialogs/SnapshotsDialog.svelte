<script lang="ts">
  // Build 9 (TASK-051): snapshots. File › Save Snapshot… and Search › Snapshots…
  // open this one dialog: the search on screen saved under a name (asked as the
  // search itself is, `searchRequest`), the snapshots kept, and Compare with
  // Now: what was added, what is gone and what changed since. The indexer
  // keeps them and refuses what it must (Privacy Mode); the reason is shown.
  import Modal from "../common/Modal.svelte";
  import IconButton from "../kit/IconButton.svelte";
  import HardButton from "../hardware/HardButton.svelte";
  import * as snapshots from "../../lib/ipc/snapshots";
  import type { SnapshotComparison, SnapshotInfo } from "../../lib/ipc/snapshots";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { searchRequest } from "../../lib/stores/results.svelte";
  import { formatCount, formatDateMs } from "../../lib/util/format";
  import { t } from "../../lib/i18n/t";

  interface Props {
    open: boolean;
    onClose: () => void;
  }
  let { open, onClose }: Props = $props();

  let kept = $state<SnapshotInfo[]>([]);
  let name = $state("");
  let refused = $state("");
  let compared = $state<SnapshotComparison | null>(null);
  let busy = $state(false);

  const request = $derived(searchRequest(queryStore.source));

  async function reload() {
    try {
      kept = await snapshots.list();
    } catch (e) {
      refused = t("snapshots-refused", { reason: String(e) });
    }
  }

  $effect(() => {
    if (open) {
      compared = null;
      refused = "";
      void reload();
    }
  });

  async function save() {
    if (!request || !name.trim()) return;
    busy = true;
    try {
      await snapshots.take(name.trim(), request.source, request.opts);
      name = "";
      refused = "";
      await reload();
    } catch (e) {
      refused = t("snapshots-refused", { reason: String(e) });
    } finally {
      busy = false;
    }
  }

  async function compare(s: SnapshotInfo) {
    busy = true;
    try {
      compared = await snapshots.compare(s.name);
      refused = "";
    } catch (e) {
      refused = t("snapshots-refused", { reason: String(e) });
    } finally {
      busy = false;
    }
  }

  async function remove(s: SnapshotInfo) {
    try {
      await snapshots.remove(s.name);
      if (compared?.snapshot.name === s.name) compared = null;
      await reload();
    } catch (e) {
      refused = t("snapshots-refused", { reason: String(e) });
    }
  }

  const sections = $derived(
    compared
      ? ([
          ["added", "snapshots-added", compared.added, compared.counts.added],
          ["gone", "snapshots-gone", compared.gone, compared.counts.gone],
          ["changed", "snapshots-changed", compared.changed, compared.counts.changed]
        ] as const)
      : []
  );
</script>

<Modal
  {open}
  {onClose}
  label={t("snapshots-title")}
  style="width: 680px; max-height: 80vh; display: flex; flex-direction: column;"
>
  <header>
    <h2>{t("snapshots-title")}</h2>
    <IconButton label={t("close")} onclick={onClose}>{#snippet icon()}<span aria-hidden="true">×</span>{/snippet}</IconButton>
  </header>
  <form
    class="save"
    onsubmit={(e) => {
      e.preventDefault();
      void save();
    }}
  >
    <label>
      <span>{t("snapshots-save-label")}</span>
      <input type="text" data-testid="snapshot-name" bind:value={name} autocomplete="off" />
    </label>
    <HardButton primary type="submit" disabled={busy || !request || !name.trim()}>{t("snapshots-save")}</HardButton>
  </form>
  {#if request}
    <p class="search" data-testid="snapshot-search">{request.source}</p>
  {/if}
  {#if refused}
    <p class="refused" role="alert" data-testid="snapshot-refused">{refused}</p>
  {/if}
  <div class="list" data-testid="snapshots-list">
    {#if kept.length === 0}
      <div class="empty">{t("snapshots-empty")}</div>
    {:else}
      {#each kept as s (s.name)}
        <div class="row">
          <div class="meta">
            <span class="name">{s.name}</span>
            <span class="query">{s.source}</span>
            <span class="when">{t("snapshots-meta", { count: formatCount(s.count), date: formatDateMs(s.taken_ms) })}</span>
          </div>
          <div class="actions">
            <button type="button" class="freally-textbutton" disabled={busy} onclick={() => compare(s)}>{t("snapshots-compare")}</button>
            <button type="button" class="freally-textbutton" onclick={() => remove(s)}>{t("action-delete")}</button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
  {#if compared}
    <section class="compared" data-testid="snapshot-compared" aria-label={t("snapshots-since", { name: compared.snapshot.name })}>
      <h3>{t("snapshots-since", { name: compared.snapshot.name })}</h3>
      {#if compared.counts.added + compared.counts.gone + compared.counts.changed === 0}
        <p class="empty">{t("snapshots-unchanged")}</p>
      {:else}
        {#each sections as [id, key, files, count] (id)}
          {#if count > 0}
            <h4 data-testid={`snapshot-${id}`}>{t(key, { count: formatCount(count) })}</h4>
            <ul>
              {#each files as f (f.path)}
                <li>{f.path}</li>
              {/each}
            </ul>
          {/if}
        {/each}
      {/if}
    </section>
  {/if}
</Modal>

<style>
  header {
    display: flex;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
  }
  h2 {
    flex: 1;
    margin: 0;
    font-size: 14px;
    color: var(--text-primary);
  }
  .save {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    padding: 12px 16px 4px;
  }
  .save label {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--text-secondary);
  }
  .search,
  .query {
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .search {
    margin: 0;
    padding: 0 16px 8px;
  }
  .refused {
    margin: 0;
    padding: 0 16px 8px;
    font-size: 12px;
    color: var(--color-error);
  }
  .list {
    overflow-y: auto;
    max-height: 30vh;
    padding: 4px 0;
    border-top: 1px solid var(--border);
  }
  .empty {
    padding: 16px;
    text-align: center;
    color: var(--text-secondary);
    font-size: 13px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 16px;
  }
  .row:hover {
    background: var(--bg-surface-2);
  }
  .meta {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .name {
    font-size: 13px;
    color: var(--text-primary);
  }
  .when {
    font-size: 11px;
    color: var(--text-secondary);
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  .compared {
    flex: 1;
    overflow-y: auto;
    padding: 8px 16px 12px;
    border-top: 1px solid var(--border);
  }
  h3 {
    margin: 0 0 6px;
    font-size: 13px;
    color: var(--text-primary);
  }
  h4 {
    margin: 10px 0 4px;
    font-size: 12px;
    color: var(--text-secondary);
  }
  ul {
    margin: 0;
    padding: 0 0 0 16px;
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-primary);
  }
</style>
