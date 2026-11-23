<script lang="ts">
  // Build 9 (TASK-052): Search › Monitor This Search… and the sidebar's
  // Monitors open this dialog: the search on screen watched under a name, the
  // monitors with how many new files each has, Open (what is new, then seen)
  // and Delete. Paused, and none added, while Privacy Mode is on.
  import Modal from "../common/Modal.svelte";
  import IconButton from "../kit/IconButton.svelte";
  import HardButton from "../hardware/HardButton.svelte";
  import { monitorsStore } from "../../lib/stores/monitors.svelte";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { searchRequest } from "../../lib/stores/results.svelte";
  import { formatCount } from "../../lib/util/format";
  import { t } from "../../lib/i18n/t";

  interface Props {
    open: boolean;
    onClose: () => void;
  }
  let { open, onClose }: Props = $props();

  let name = $state("");
  let busy = $state(false);
  const request = $derived(searchRequest(queryStore.source));

  $effect(() => {
    if (open) void monitorsStore.refresh();
  });

  async function add() {
    busy = true;
    if (await monitorsStore.add(name)) name = "";
    busy = false;
  }
</script>

<Modal
  {open}
  {onClose}
  label={t("monitors-title")}
  style="width: 640px; max-height: 80vh; display: flex; flex-direction: column;"
>
  <header>
    <h2>{t("monitors-title")}</h2>
    <IconButton label={t("close")} onclick={onClose}>{#snippet icon()}<span aria-hidden="true">×</span>{/snippet}</IconButton>
  </header>
  <form
    class="add"
    onsubmit={(e) => {
      e.preventDefault();
      void add();
    }}
  >
    <label>
      <span>{t("monitors-add-label")}</span>
      <input type="text" data-testid="monitor-name" bind:value={name} autocomplete="off" />
    </label>
    <HardButton primary type="submit" disabled={busy || !request || !name.trim()}>{t("monitors-add")}</HardButton>
  </form>
  {#if request}
    <p class="search" data-testid="monitor-search">{request.source}</p>
  {/if}
  {#if monitorsStore.refused}
    <p class="refused" role="alert" data-testid="monitor-refused">{monitorsStore.refused}</p>
  {/if}
  <div class="list" data-testid="monitors-list">
    {#if monitorsStore.items.length === 0}
      <div class="empty">{t("monitors-empty")}</div>
    {:else}
      {#each monitorsStore.items as m (m.name)}
        <div class="row">
          <div class="meta">
            <span class="name">{m.name}</span>
            <span class="query">{m.source}</span>
            <span class="when">
              {m.paused ? t("monitors-paused") : t("monitors-new-count", { count: formatCount(m.new) })}
            </span>
          </div>
          <div class="actions">
            <button type="button" class="freally-textbutton" onclick={() => monitorsStore.open(m.name)}>{t("monitors-open")}</button>
            <button type="button" class="freally-textbutton" onclick={() => monitorsStore.remove(m.name)}>{t("action-delete")}</button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
  {#if monitorsStore.opened}
    <section class="opened" data-testid="monitor-opened" aria-label={monitorsStore.opened.monitor.name}>
      <h3>{monitorsStore.opened.monitor.name}</h3>
      {#if monitorsStore.opened.count === 0}
        <p class="empty">{t("monitors-none-new")}</p>
      {:else}
        <h4>{t("monitors-opened", { count: formatCount(monitorsStore.opened.count) })}</h4>
        <ul>
          {#each monitorsStore.opened.new as f (f.path)}
            <li>{f.path}</li>
          {/each}
        </ul>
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
  .add {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    padding: 12px 16px 4px;
  }
  .add label {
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
  .opened {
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
    margin: 6px 0 4px;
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
