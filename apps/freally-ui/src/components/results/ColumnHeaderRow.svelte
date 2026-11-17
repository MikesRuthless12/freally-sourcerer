<script lang="ts">
  import { untrack } from "svelte";
  import { columnsStore } from "../../lib/stores/columns.svelte";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { resultsStore } from "../../lib/stores/results.svelte";
  import { propertiesByGroup, propertyLabel } from "../../lib/properties";
  import { t } from "../../lib/i18n/t";
  import ColumnHeader from "./ColumnHeader.svelte";

  // SRC-N06 — "add column from the header context menu". A right-click
  // anywhere on the header row opens the registry, grouped the way the
  // settings panel groups it.
  let menu = $state<{ x: number; y: number } | null>(null);
  const groups = propertiesByGroup();
  const shown = $derived(new Set(columnsStore.propertyKeys));

  // Menu geometry, mirrored from the `.menu` rule below, used to keep
  // the thing on screen. The `+` button that opens it is pinned to the
  // right edge of the window (that is how it stays reachable once six
  // default columns fill the header), so an unclamped `left: clientX`
  // put all but a sliver of a 200px-wide menu past the edge, with
  // nothing to scroll it back. A right-click low in a short window did
  // the same downward.
  const MENU_W = 220;
  const MENU_MIN_H = 240;
  const MENU_PAD = 8;

  function openMenu(ev: MouseEvent) {
    ev.preventDefault();
    menu = {
      x: Math.max(MENU_PAD, Math.min(ev.clientX, window.innerWidth - MENU_W - MENU_PAD)),
      y: Math.max(MENU_PAD, Math.min(ev.clientY, window.innerHeight - MENU_MIN_H - MENU_PAD))
    };
  }

  // A toggle, not an add. The × on a column header only reaches the
  // columns that fit on screen — the header row clips at the window
  // edge, and the seventh column of six 100-plus-pixel defaults is
  // often past it. The menu is the route that always works.
  async function pick(key: string) {
    menu = null;
    if (shown.has(key)) {
      await columnsStore.removeProperty(key);
      return;
    }
    await columnsStore.addProperty(key);
  }

  // A property column the rows on screen were asked for without is blank:
  // searched again, it is filled, whatever brought it (this menu, a column
  // shown again, another profile, a kind's automatic layout). Found
  // 2026-11-17: it stayed blank until the next keystroke.
  $effect(() => {
    const keys = columnsStore.propertyKeys;
    untrack(() => {
      if (resultsStore.lacksColumns(keys)) void resultsStore.run(queryStore.source);
    });
  });

  function onWindowKey(ev: KeyboardEvent) {
    if (ev.key === "Escape") menu = null;
  }
</script>

<svelte:window onkeydown={onWindowKey} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="header-row" role="row" oncontextmenu={openMenu}>
  {#each columnsStore.visible as col (col.id)}
    <ColumnHeader id={col.id} width={col.width_px} />
  {/each}
  <button
    type="button"
    class="add-column"
    onclick={(ev) => openMenu(ev as unknown as MouseEvent)}
    aria-label={t("column-add")}
    title={t("column-add")}>+</button
  >
</div>

{#if menu}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scrim" onclick={() => (menu = null)}></div>
  <div
    class="menu"
    role="menu"
    aria-label={t("column-add")}
    style="left: {menu.x}px; top: {menu.y}px;"
  >
    {#each groups as group (group.group)}
      <div class="group" role="presentation">{group.group}</div>
      {#each group.items as spec (spec.key)}
        <button
          type="button"
          role="menuitemcheckbox"
          aria-checked={shown.has(spec.key)}
          class="item"
          class:shown={shown.has(spec.key)}
          onclick={() => pick(spec.key)}
        >
          {propertyLabel(spec.key)}
        </button>
      {/each}
    {/each}
  </div>
{/if}

<style>
  .header-row {
    position: relative;
    display: flex;
    align-items: center;
    height: 28px;
    background: var(--kit-chassis-2);
    border-bottom: 1px solid var(--border);
    overflow: hidden;
  }
  /* Pinned to the right edge rather than placed after the last column:
     the six default columns are 1 240 px wide, so a button that simply
     followed them would sit outside the row's `overflow: hidden` on any
     window narrower than that — present in the DOM, unreachable by
     mouse or keyboard. */
  .add-column {
    position: absolute;
    right: 0;
    top: 0;
    background: transparent;
    border: 0;
    border-left: 1px solid var(--border);
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 14px;
    height: 100%;
    padding: 0 10px;
  }
  .add-column:hover,
  .add-column:focus-visible {
    color: var(--accent-cyan);
    background: var(--bg-surface);
  }
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 40;
  }
  .menu {
    position: fixed;
    z-index: 41;
    max-height: 60vh;
    overflow-y: auto;
    min-width: 200px;
    background: var(--color-menu-bg);
    border: 1px solid var(--color-ctl-line);
    border-radius: var(--kit-r-md);
    padding: 4px 0;
    box-shadow: var(--kit-raise);
    animation: kit-open var(--kit-t-open) var(--kit-ease);
  }
  .group {
    padding: 6px 10px 2px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-secondary);
  }
  .item {
    display: block;
    width: 100%;
    text-align: left;
    background: transparent;
    border: 0;
    color: var(--text-primary);
    font-size: 13px;
    padding: 4px 10px;
    cursor: pointer;
  }
  .item:hover,
  .item:focus-visible {
    background: var(--bg-surface);
  }
  .item.shown {
    color: var(--accent-cyan);
  }
</style>
