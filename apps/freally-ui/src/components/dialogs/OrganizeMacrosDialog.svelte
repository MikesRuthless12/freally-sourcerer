<script lang="ts">
  // Build 9 (TASK-050): Search › Organize Macros. A macro is a name a search
  // can use as `name:`, standing for a query; `$1$` in it takes one value.
  // Every change is checked by the shell first (`macros_check`, the query
  // crate's own rules) and kept at once, as Organize Bookmarks keeps its own;
  // a refused one stays in the form with the reason, and nothing changes.
  import Modal from "../common/Modal.svelte";
  import IconButton from "../kit/IconButton.svelte";
  import HardButton from "../hardware/HardButton.svelte";
  import { call } from "../../lib/ipc/client";
  import type { SearchMacro } from "../../lib/ipc/types";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { t } from "../../lib/i18n/t";

  interface Props {
    open: boolean;
    onClose: () => void;
  }
  let { open, onClose }: Props = $props();

  let name = $state("");
  let query = $state("");
  /** The macro being edited, by its name as kept; null while adding one. */
  let editing = $state<string | null>(null);
  let refused = $state("");

  const kept = $derived<SearchMacro[]>(settingsStore.state.macros ?? []);

  async function keep(next: SearchMacro[]): Promise<boolean> {
    try {
      await call("macros_check", { macros: next });
    } catch (e) {
      refused = t("macros-refused", { reason: String(e) });
      return false;
    }
    refused = "";
    await settingsStore.save({ macros: next });
    await settingsStore.applyToDaemon();
    return true;
  }

  async function submit() {
    const entry = { name: name.trim(), query: query.trim() };
    if (!entry.name || !entry.query) return;
    const was = editing;
    const rest = kept.filter((m) => m.name !== was);
    // Emptied at once, so the next one can be typed while this one is kept; a refused one comes
    // back to the form, unless something has been typed there since.
    name = "";
    query = "";
    editing = null;
    if (!(await keep([...rest, entry])) && !name && !query) {
      name = entry.name;
      query = entry.query;
      editing = was;
    }
  }

  function edit(m: SearchMacro) {
    editing = m.name;
    name = m.name;
    query = m.query;
    refused = "";
  }

  async function remove(m: SearchMacro) {
    await keep(kept.filter((k) => k.name !== m.name));
    if (editing === m.name) {
      editing = null;
      name = "";
      query = "";
    }
  }
</script>

<Modal
  {open}
  {onClose}
  label={t("macros-title")}
  style="width: 600px; max-height: 75vh; display: flex; flex-direction: column;"
>
  <header>
    <h2>{t("macros-title")}</h2>
    <IconButton label={t("close")} onclick={onClose}>{#snippet icon()}<span aria-hidden="true">×</span>{/snippet}</IconButton>
  </header>
  <p class="hint">{t("macros-hint")}</p>
  <div class="list" data-testid="macros-list">
    {#if kept.length === 0}
      <div class="empty">{t("macros-empty")}</div>
    {:else}
      {#each kept as m (m.name)}
        <div class="row">
          <div class="meta">
            <span class="name">{m.name}:</span>
            <span class="query">{m.query}</span>
          </div>
          <div class="actions">
            <button type="button" class="freally-textbutton" onclick={() => edit(m)}>{t("macros-edit")}</button>
            <button type="button" class="freally-textbutton" onclick={() => remove(m)}>{t("action-delete")}</button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
  <form
    class="form"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    <label>
      <span>{t("macros-name")}</span>
      <input type="text" data-testid="macro-name" bind:value={name} spellcheck="false" autocomplete="off" />
    </label>
    <label class="grow">
      <span>{t("macros-query")}</span>
      <input type="text" data-testid="macro-query" bind:value={query} spellcheck="false" autocomplete="off" />
    </label>
    <HardButton primary type="submit" disabled={!name.trim() || !query.trim()}>
      {editing === null ? t("macros-add") : t("macros-save")}
    </HardButton>
  </form>
  {#if refused}
    <p class="refused" role="alert" data-testid="macro-refused">{refused}</p>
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
  .hint {
    margin: 0;
    padding: 10px 16px 0;
    font-size: 12px;
    color: var(--text-secondary);
  }
  .list {
    flex: 1;
    overflow-y: auto;
    padding: 8px 0;
  }
  .empty {
    padding: 24px;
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
    font-family: var(--font-mono);
    font-size: 13px;
    color: var(--text-primary);
  }
  .query {
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  .form {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--border);
  }
  .form label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--text-secondary);
  }
  .form .grow {
    flex: 1;
  }
  .form input {
    font-family: var(--font-mono);
  }
  .refused {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    color: var(--color-error);
  }
</style>
