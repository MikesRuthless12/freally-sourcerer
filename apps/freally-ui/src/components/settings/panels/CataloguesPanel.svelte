<script lang="ts">
  // Build 13 (TASK-069): Options › Indexes › Catalogues. Every drive Sourcerer has indexed,
  // plugged in or not (SRC-M14): its name, which a person may change and the drive's label then
  // no longer replaces; how many files it holds; and, for a drive not plugged in, Forget, which
  // takes its rows out of the index after asking (the files on the drive are not touched). Each
  // acts at once, as an action inside Settings does.
  import { ask } from "@tauri-apps/plugin-dialog";
  import * as volumes from "../../../lib/ipc/volumes";
  import type { CatalogInfo } from "../../../lib/ipc/types";
  import { settingsStore } from "../../../lib/stores/settings.svelte";
  import { toastStore } from "../../../lib/stores/toast.svelte";
  import { formatBytes, formatDateMs } from "../../../lib/util/format";
  import { t } from "../../../lib/i18n/t";

  let list = $state<CatalogInfo[]>([]);
  let selectedId = $state<string | null>(null);
  let name = $state("");
  let stats = $state<{ files: number; bytes: number } | null>(null);
  let busy = $state(false);
  let selected = $derived(list.find((c) => c.id === selectedId) ?? null);

  async function load() {
    try {
      list = await volumes.catalogs();
    } catch (e) {
      toastStore.error(t("catalogues-failed", { error: String(e) }), e);
    }
  }

  async function choose(c: CatalogInfo) {
    selectedId = c.id;
    name = c.name;
    stats = null;
    try {
      stats = await volumes.catalogStats(c.id);
    } catch (e) {
      toastStore.error(t("catalogues-failed", { error: String(e) }), e);
    }
  }

  async function rename() {
    if (!selected || busy) return;
    busy = true;
    try {
      await volumes.renameCatalog(selected.id, name);
      await load();
    } catch (e) {
      toastStore.error(t("catalogues-failed", { error: String(e) }), e);
    } finally {
      busy = false;
    }
  }

  async function forget() {
    const c = selected;
    if (!c || c.online || busy) return;
    const files = stats?.files ?? 0;
    const size = formatBytes(stats?.bytes ?? 0, settingsStore.state.size_format);
    if (!(await ask(t("catalogues-forget-confirm", { name: c.name, files, size }), { kind: "warning" }))) return;
    busy = true;
    try {
      const done = await volumes.forgetCatalog(c.id);
      toastStore.show(t("catalogues-forgotten", { name: c.name, files: done.forgotten }), "info");
      selectedId = null;
      stats = null;
      await load();
    } catch (e) {
      toastStore.error(t("catalogues-failed", { error: String(e) }), e);
    } finally {
      busy = false;
    }
  }

  $effect(() => {
    void load();
  });
</script>

<h1>{t("settings-node-catalogues")}</h1>
<p class="hint">{t("catalogues-hint")}</p>

<div class="split">
  <div class="clist">
    {#if list.length === 0}
      <p class="muted">{t("catalogues-empty")}</p>
    {:else}
      <ul aria-label={t("settings-node-catalogues")}>
        {#each list as c (c.id)}
          <li>
            <button type="button" class:selected={c.id === selectedId} onclick={() => choose(c)}>
              <span class="cname">{c.name}</span>
              <span class="state" class:online={c.online}>{c.online ? t("catalogues-online") : t("catalogues-offline")}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  {#if selected}
    <div class="cdetail">
      <label class="field">
        <span>{t("catalogues-name")}</span>
        <input type="text" bind:value={name} maxlength="120" />
      </label>
      <button class="freally-textbutton" type="button" onclick={rename} disabled={busy || name.trim() === "" || name.trim() === selected.name}>{t("catalogues-rename")}</button>
      <dl>
        <dt>{t("catalogues-mount")}</dt>
        <dd>{selected.mount_point} · {selected.fs_kind}</dd>
        <dt>{t("catalogues-last-seen")}</dt>
        <dd>{formatDateMs(selected.last_seen_ms)}</dd>
        <dt>{t("catalogues-holds")}</dt>
        <dd>
          {#if stats}
            {t("catalogues-totals", { files: stats.files, size: formatBytes(stats.bytes, settingsStore.state.size_format) })}
          {:else}
            …
          {/if}
        </dd>
      </dl>
      <button class="freally-textbutton" type="button" onclick={forget} disabled={busy || selected.online}>{t("catalogues-forget")}</button>
      {#if selected.online}
        <p class="muted">{t("catalogues-forget-plugged-in")}</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  h1 { margin: 0 0 4px; font-size: 18px; color: var(--text-primary); }
  .hint { margin: 0 0 16px; color: var(--text-secondary); font-size: 12px; line-height: 1.5; }
  .split { display: flex; gap: 18px; align-items: flex-start; }
  .clist { width: 320px; flex-shrink: 0; }
  .clist ul { list-style: none; margin: 0; padding: 0; max-height: 300px; overflow-y: auto; border: 1px solid var(--border); border-radius: 4px; }
  .clist li button { width: 100%; display: flex; justify-content: space-between; gap: 8px; text-align: left; background: none; border: 0; color: var(--text-primary); padding: 6px 8px; cursor: pointer; font: inherit; }
  .clist li button:hover { background: var(--bg-surface); }
  .clist li button.selected { background: var(--accent-cyan); color: var(--bg-canvas); }
  .state { color: var(--text-secondary); font-size: 12px; }
  .state.online { color: var(--color-primary-ink); }
  .cdetail { flex: 1; display: flex; flex-direction: column; gap: 8px; align-items: flex-start; }
  .field { display: flex; flex-direction: column; gap: 4px; width: 100%; max-width: 360px; font-size: 12px; color: var(--text-secondary); }
  .field input { font: inherit; color: var(--text-primary); background: var(--bg-surface); border: 1px solid var(--border); border-radius: 4px; padding: 4px 6px; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 4px 12px; margin: 4px 0; font-size: 13px; }
  dt { color: var(--text-secondary); }
  dd { margin: 0; color: var(--text-primary); }
  .muted { color: var(--text-secondary); font-size: 12px; margin: 0; }
</style>
