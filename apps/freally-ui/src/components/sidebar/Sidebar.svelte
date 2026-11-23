<script lang="ts">
  // SRC-M22 — one-click scoping.
  //
  // Bookmarks, quick filters, volumes and recent searches all existed;
  // each was behind a different dropdown or menu, so scoping a search
  // meant knowing which of four places to look. This puts them in one
  // column of clickable nodes.

  import { annotationsStore } from "../../lib/stores/annotations.svelte";
  import { dialogsStore } from "../../lib/stores/dialogs.svelte";
  import { monitorsStore } from "../../lib/stores/monitors.svelte";
  import { bookmarksStore } from "../../lib/stores/bookmarks.svelte";
  import { typeFilterStore, ALL_TYPE_FILTERS } from "../../lib/stores/type_filter.svelte";
  import type { TypeFilterId } from "../../lib/stores/type_filter.svelte";
  import { volumesStore } from "../../lib/stores/volumes.svelte";
  import { recentSearchesStore } from "../../lib/stores/recent_searches.svelte";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { resultsStore } from "../../lib/stores/results.svelte";
  import { registry } from "../../lib/commands/registry.svelte";
  import type { CommandId } from "../../lib/commands/ids";
  import { t } from "../../lib/i18n/t";
  import type { Bookmark } from "../../lib/ipc/types";

  // Reuses the chip row's existing labels rather than minting parallel
  // keys for the same seven words. `folder` has no `quick-filter-` key
  // because the chip row does not offer it, so it borrows the menu's.
  // The Search menu's own command for the kind, so a press here does what
  // the menu does, searching again included (found 2026-11-17: this press
  // changed the chip and left the results as they were).
  async function toggleKind(id: TypeFilterId) {
    await registry.run(`search.filter.${id}` as CommandId);
  }

  const TYPE_LABEL: Record<TypeFilterId, string> = {
    audio: "quick-filter-audio",
    video: "quick-filter-video",
    picture: "quick-filter-image",
    document: "quick-filter-document",
    executable: "quick-filter-executable",
    compressed: "quick-filter-archive",
    folder: "menu-search-filter-folder"
  };

  /**
   * Bookmarks in the user's drag order.
   *
   * The stored order is a list of ids; anything not in it (a bookmark
   * added since the last drag) is appended in store order rather than
   * dropped, and ids for deleted bookmarks are ignored rather than
   * leaving a hole.
   */
  const orderedBookmarks = $derived.by((): Bookmark[] => {
    const order = settingsStore.state.sidebar_bookmark_order ?? [];
    const byId = new Map(bookmarksStore.items.map((b) => [b.id, b]));
    const out: Bookmark[] = [];
    for (const id of order) {
      const b = byId.get(id);
      if (b) {
        out.push(b);
        byId.delete(id);
      }
    }
    return [...out, ...byId.values()];
  });

  let dragId = $state<string | null>(null);

  // Shared with the bookmarks dropdown: restoring the chip selection
  // before the query runs is load-bearing, and duplicating the flow here
  // silently dropped the saved filters.
  const applyBookmark = (b: Bookmark) => bookmarksStore.apply(b);

  async function applyQuery(q: string) {
    await queryStore.setSource(q);
    await resultsStore.run(q);
  }

  async function applyVolume(label: string) {
    // Quoted because a volume label routinely contains spaces
    // ("Orange WD 4TB") and an unquoted one would parse as two terms.
    const q = `volume:"${label}"`;
    await applyQuery(q);
  }

  function onDragStart(id: string) {
    dragId = id;
  }

  async function onDrop(targetId: string) {
    const from = dragId;
    dragId = null;
    if (!from || from === targetId) return;
    const ids = orderedBookmarks.map((b) => b.id);
    const fromAt = ids.indexOf(from);
    const toAt = ids.indexOf(targetId);
    if (fromAt < 0 || toAt < 0) return;
    ids.splice(toAt, 0, ids.splice(fromAt, 1)[0]);
    await settingsStore.save({ sidebar_bookmark_order: ids });
  }
</script>

<nav class="sidebar" aria-label={t("sidebar-title")} data-testid="sidebar">
  <section>
    <h2>{t("sidebar-bookmarks")}</h2>
    {#if orderedBookmarks.length === 0}
      <p class="empty">{t("sidebar-no-bookmarks")}</p>
    {:else}
      <ul>
        {#each orderedBookmarks as b (b.id)}
          <li
            draggable="true"
            class:dragging={dragId === b.id}
            ondragstart={() => onDragStart(b.id)}
            ondragover={(e) => e.preventDefault()}
            ondrop={(e) => {
              e.preventDefault();
              void onDrop(b.id);
            }}
          >
            <button type="button" onclick={() => applyBookmark(b)} title={b.query}>{b.name}</button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <!-- Build 8 (TASK-046): a collection is a named set of files; a bookmark stays a saved
       search. Opening one searches for its files, so it narrows like any other search. -->
  <section data-testid="sidebar-collections">
    <h2>{t("sidebar-collections")}</h2>
    {#if annotationsStore.collections.length === 0}
      <p class="empty">{t("sidebar-no-collections")}</p>
    {:else}
      <ul>
        {#each annotationsStore.collections as c (c.name)}
          <li class="collection">
            <button type="button" class="open" onclick={() => applyQuery(`collection:"${c.name}"`)} title={c.name}>
              {c.name}<span class="count">{c.count}</span>
            </button>
            <button
              type="button"
              class="icon"
              aria-label={t("sidebar-collection-rename", { name: c.name })}
              title={t("sidebar-collection-rename", { name: c.name })}
              onclick={() => annotationsStore.openRenameCollection(c.name)}>✎</button
            >
            <button
              type="button"
              class="icon"
              aria-label={t("sidebar-collection-delete", { name: c.name })}
              title={t("sidebar-collection-delete", { name: c.name })}
              onclick={() => annotationsStore.deleteCollection(c.name)}>×</button
            >
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <!-- Build 9 (TASK-052): a search the app keeps watching, with how many new files it has
       found since it was last opened. Opening one lists them (the Monitors dialog). -->
  <section data-testid="sidebar-monitors">
    <h2>{t("sidebar-monitors")}</h2>
    {#if monitorsStore.items.length === 0}
      <p class="empty">{t("sidebar-no-monitors")}</p>
    {:else}
      <ul>
        {#each monitorsStore.items as m (m.name)}
          <li class="collection">
            <button
              type="button"
              class="open"
              title={m.name}
              onclick={() => {
                dialogsStore.open("monitors");
                void monitorsStore.open(m.name);
              }}
            >
              {m.name}{#if m.new > 0}<span class="count">{m.new}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section>
    <h2>{t("sidebar-filters")}</h2>
    <ul>
      {#each ALL_TYPE_FILTERS as id (id)}
        <li>
          <button
            type="button"
            aria-pressed={typeFilterStore.has(id)}
            onclick={() => toggleKind(id)}>{t(TYPE_LABEL[id])}</button
          >
        </li>
      {/each}
    </ul>
  </section>

  <section>
    <h2>{t("sidebar-volumes")}</h2>
    {#if volumesStore.list.length === 0}
      <p class="empty">{t("sidebar-no-volumes")}</p>
    {:else}
      <ul>
        {#each volumesStore.list as v (v.id)}
          <li>
            <button type="button" onclick={() => applyVolume(v.label || v.id)} title={v.id}>
              <span class="pip" class:offline={v.status === "offline"}></span>
              {v.label || v.id}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section>
    <h2>{t("sidebar-recent")}</h2>
    {#if recentSearchesStore.items.length === 0}
      <p class="empty">{t("sidebar-no-recent")}</p>
    {:else}
      <ul>
        {#each recentSearchesStore.items as q (q)}
          <li><button type="button" onclick={() => applyQuery(q)} title={q}>{q}</button></li>
        {/each}
      </ul>
      <button type="button" class="freally-textbutton" onclick={() => recentSearchesStore.clear()}>
        {t("sidebar-clear-recent")}
      </button>
    {/if}
  </section>
</nav>

<style>
  .sidebar {
    width: 220px;
    flex-shrink: 0;
    overflow-y: auto;
    padding: 8px 0;
    background: var(--kit-brush), var(--kit-chassis);
    border-right: 1px solid var(--border);
  }
  section {
    padding: 4px 0 10px;
  }
  h2 {
    margin: 0;
    padding: 4px 12px;
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  ul {
    list-style: none;
    margin: 2px 0 0;
    padding: 0;
  }
  li {
    display: block;
  }
  li.dragging {
    opacity: 0.4;
  }
  /* Build 8: a collection's row: its name opens it, then Rename and Delete. */
  li.collection {
    display: flex;
    align-items: center;
  }
  li.collection button.open {
    flex: 1;
    min-width: 0;
  }
  li.collection .count {
    margin-left: auto;
    font-size: 11px;
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }
  li.collection button.icon {
    width: auto;
    flex: none;
    padding: 4px 6px;
    color: var(--text-secondary);
  }
  li.collection button.icon:hover {
    color: var(--text-primary);
  }
  li button {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 4px 12px;
    border: 0;
    background: none;
    color: var(--text-primary);
    font: 12px/1.5 inherit;
    text-align: left;
    cursor: pointer;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* ⛔ The kinds are toggles: the four looks (TASK-031B), on green under the pointer too. */
  li button[aria-pressed] {
    color: var(--color-text-2);
  }
  li button[aria-pressed]:hover:not(:disabled) {
    color: var(--color-text);
  }
  li button[aria-pressed="true"],
  li button[aria-pressed="true"]:hover:not(:disabled) {
    color: var(--color-primary-ink);
    font-weight: 600;
  }
  .pip {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--success);
    flex-shrink: 0;
  }
  .pip.offline {
    background: var(--text-secondary);
  }
  .empty {
    margin: 0;
    padding: 2px 12px;
    color: var(--text-secondary);
    font-size: 11px;
  }

  li button:hover {
    background: var(--color-menu-hover);
  }
</style>
