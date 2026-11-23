<script lang="ts">
  // Build 10 (TASK-056): one result as a tile (View › Extra Large, Large and Medium Thumbnails):
  // its picture, then its name with the words searched for in bold. It behaves as its row does
  // (`result_entry.ts`): a click selects it, a double click opens it, the right button opens its
  // result menu, and a rest on it opens the hover preview.
  import type { QueryHit } from "../../lib/ipc/types";
  import ThumbnailCell from "./ThumbnailCell.svelte";
  import { selectionStore } from "../../lib/stores/selection.svelte";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { entryHandlers } from "../../lib/result_entry";
  import { matchSegments, termsFromTokens } from "../../lib/util/match_marks";
  import { t } from "../../lib/i18n/t";

  interface Props {
    hit: QueryHit;
    /** The picture's size in px (`TILE_PX`). */
    size: number;
  }
  let { hit, size }: Props = $props();

  const entry = entryHandlers(() => hit);
  const selected = $derived(selectionStore.has(hit.file_id));
  const name = $derived(matchSegments(hit.name, termsFromTokens(queryStore.report?.tokens)));
  const showTooltips = $derived(
    (settingsStore.state as unknown as { show_tooltips?: boolean }).show_tooltips !== false
  );
</script>

<button
  type="button"
  class="tile {hit.lens}"
  class:selected
  class:small={size < 96}
  role="option"
  aria-selected={selected}
  title={showTooltips ? hit.path : undefined}
  style="--tile-size: {size}px;"
  {...entry}
>
  <ThumbnailCell {hit} {size} />
  <span class="name"
    >{#each name as seg, i (i)}{#if seg.hit}<mark class="match">{seg.text}</mark>{:else}{seg.text}{/if}{/each}</span
  >
  {#if hit.volume_offline}
    <span class="offline-badge" title={t("results-offline-badge-title")}>
      {t("results-offline-badge", { name: hit.volume_label ?? "" })}
    </span>
  {/if}
</button>

<style>
  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    width: calc(var(--tile-size) + 24px);
    min-width: 88px;
    padding: 10px 8px 8px;
    box-sizing: border-box;
    background: var(--row-normal-bg, transparent);
    border: 1px solid transparent;
    border-radius: 6px;
    color: var(--row-normal-fg, var(--text-primary));
    font-weight: var(--row-normal-weight, normal);
    font-style: var(--row-normal-style, normal);
    font-size: 12px;
    text-align: center;
    cursor: default;
  }
  .tile:hover {
    background: var(--row-highlighted-bg, var(--bg-surface-2));
    color: var(--row-highlighted-fg, var(--text-primary));
  }
  .tile.selected {
    background: var(--row-selected-bg, color-mix(in srgb, var(--accent-cyan) 18%, transparent));
    border-color: color-mix(in srgb, var(--accent-cyan) 45%, transparent);
    color: var(--row-selected-fg, var(--text-primary));
  }
  .tile.selected:hover {
    background: var(--row-selected-highlighted-bg, color-mix(in srgb, var(--accent-cyan) 26%, transparent));
  }
  /* Two lines of the name under a picture, one under a Medium one; the whole of it in the
     tooltip. */
  .name {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    width: 100%;
    overflow-wrap: anywhere;
    line-height: 1.3;
  }
  .tile.small .name {
    -webkit-line-clamp: 1;
    line-clamp: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
    display: block;
  }
  .tile :global(mark.match) {
    background: transparent;
    color: inherit;
    font-weight: 700;
  }
  .offline-badge {
    padding: 0 6px;
    border-radius: 9px;
    font-size: 10px;
    white-space: nowrap;
    background: rgba(127, 127, 127, 0.2);
    color: var(--text-secondary);
  }
</style>
