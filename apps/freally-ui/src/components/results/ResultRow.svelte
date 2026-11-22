<script lang="ts">
  import type { ColumnId, QueryHit } from "../../lib/ipc/types";
  import { selectionStore } from "../../lib/stores/selection.svelte";
  import { contextMenuStore } from "../../lib/stores/context_menu.svelte";
  import { columnsStore } from "../../lib/stores/columns.svelte";
  import { propertyByKey, propertyKeyOf } from "../../lib/properties";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { iconStore } from "../../lib/stores/icon_store.svelte";
  import { registry } from "../../lib/commands/registry.svelte";
  import * as files from "../../lib/ipc/files";
  import { formatBytes, formatClock, formatDateMs } from "../../lib/util/format";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { hoverPeekStore } from "../../lib/stores/hover_peek.svelte";
  import { matchSegments, termsFromTokens } from "../../lib/util/match_marks";
  import { t } from "../../lib/i18n/t";

  interface Props {
    hit: QueryHit;
  }
  let { hit }: Props = $props();

  const selected = $derived(selectionStore.has(hit.file_id));
  const cols = $derived(columnsStore.visible);
  const heightVar = $derived(
    settingsStore.state.row_density === "comfortable"
      ? "var(--row-height-comfortable)"
      : "var(--row-height-compact)"
  );
  const isDir = $derived(((hit.attrs ?? 0) & 0x10) !== 0);
  // Touch iconStore.tick so this $derived re-runs when icons resolve.
  const iconUrl = $derived(
    (iconStore.tick, iconStore.get(hit.ext ?? "", isDir))
  );
  const iconFallback = $derived(isDir ? "📁" : "📄");

  // View → Display format → Size format. Read once per row rather than
  // per cell, and used by both the Size column and SRC-N06's
  // byte-valued property columns so the two agree.
  const sizeFormat = $derived(settingsStore.state.size_format);

  function cellText(id: ColumnId): string {
    // SRC-N06. A property column reads the value the daemon sent for it;
    // a row with no such property renders empty rather than "undefined",
    // because "this file has no camera model" is the common case, not an
    // error.
    const propKey = propertyKeyOf(id);
    if (propKey !== null) {
      const value = hit.props?.[propKey];
      if (value === undefined) return "";
      if (typeof value === "boolean") return value ? t("yes") : t("no");
      if (typeof value === "number") return formatPropertyNumber(propKey, value);
      return value;
    }
    switch (id) {
      case "name": return hit.name;
      case "path": return hit.path;
      // Honors View → Display format → Size format, via `sizeFormat`.
      case "size": return formatBytes(hit.size, sizeFormat);
      case "modified": return formatDateMs(hit.modified_ms);
      case "type": return hit.type;
      case "ext": return hit.ext;
      default: return "";
    }
  }

  // Property numbers, rendered the way the property means them: a byte
  // count as bytes, a date as a date, a duration as a clock, everything
  // else as a plain number.
  //
  // The two by-key cases are the exceptions the registry cannot express
  // — it carries a `kind`, not a unit — and they are listed here rather
  // than guessed at. A new byte- or seconds-valued property needs a line
  // added, which is a thing a reviewer can see.
  function formatPropertyNumber(key: string, value: number): string {
    const spec = propertyByKey(key);
    if (spec?.kind === "date") return formatDateMs(value * 1000);
    // The user's chosen size format, the same as the Size column above —
    // GiB in one column and GB in the next would be the app disagreeing
    // with itself on one screen.
    if (key === "uncompressed-size") return formatBytes(value, sizeFormat);
    if (key === "duration") return formatClock(value);
    // A float with a long tail is noise in a 120px column.
    return Number.isInteger(value) ? String(value) : value.toFixed(2);
  }
  // The literal terms the user typed, for bolding them inside the row.
  //
  // Derived once per row from the shared parse report rather than per
  // cell: the report changes on a keystroke, not on a row, and every
  // visible row wants the same answer.
  const terms = $derived(termsFromTokens(queryStore.report?.tokens));
  // Only the two text columns are worth marking. Bolding a fragment of a
  // formatted size or date would mark a coincidence — `report` cannot
  // appear in `1.2 MB`, but a term like `2024` very much can, and it
  // would not be why the row matched.
  function marks(id: ColumnId, text: string) {
    return id === "name" || id === "path"
      ? matchSegments(text, terms)
      : [{ text, hit: false }];
  }

  // View → Rendering → Show tooltips: when enabled, hovering a row
  // surfaces the full path (the same string the Path column truncates).
  const showTooltips = $derived(
    (settingsStore.state as unknown as { show_tooltips?: boolean }).show_tooltips !== false,
  );

  function onClick(ev: MouseEvent) {
    console.log("[row] click", { name: hit.name, ext: hit.ext, size: hit.size, path: hit.path });
    if (ev.metaKey || ev.ctrlKey) {
      selectionStore.toggle(hit.file_id);
    } else {
      selectionStore.clear();
      selectionStore.toggle(hit.file_id);
    }
  }

  async function onDoubleClick() {
    await files.open(hit.path);
  }

  function onContextMenu(ev: MouseEvent) {
    ev.preventDefault();
    // Right-clicking outside the current selection retargets it, the
    // way every file manager behaves — otherwise the verbs would act on
    // rows the user can't see they picked.
    if (!selectionStore.has(hit.file_id)) {
      selectionStore.clear();
      selectionStore.toggle(hit.file_id);
    }
    contextMenuStore.openAt(ev, hit);
  }

  // The hover preview: the pointer resting on the file's entry, any cell of its row, opens a
  // square beside it after a second and a half (the owner, 2026-11-18: "if you hover over a
  // file's entry for more than 1.5 seconds, then it gets a preview"). A folder, or a file on a
  // drive that is not plugged in, has nothing to read.
  const peekable = $derived(!isDir && !hit.volume_offline);
  function onPointerOnEntry(ev: PointerEvent) {
    if (!peekable) return;
    hoverPeekStore.rest({ path: hit.path, name: hit.name, ext: hit.ext ?? "" }, ev.clientX, ev.clientY);
  }
  function onPointerOut(ev: PointerEvent) {
    const row = ev.currentTarget as Element;
    if (peekable && !row.contains(ev.relatedTarget as Node | null)) hoverPeekStore.leave();
  }

  async function onKey(ev: KeyboardEvent) {
    if (ev.key === "Enter") {
      if (ev.metaKey || ev.ctrlKey) await files.reveal(hit.path);
      else await files.open(hit.path);
    } else if (ev.key === "c" && (ev.metaKey || ev.ctrlKey)) {
      ev.preventDefault();
      // Route through the registry so the per-control wiring test covers
      // this path the same way as the Edit menu.
      await registry.run("edit.advanced.copy_filename");
    }
  }
</script>

<button
  type="button"
  class="row {hit.lens}"
  class:selected
  role="option"
  aria-selected={selected}
  title={showTooltips ? hit.path : undefined}
  style="height: {heightVar};"
  onclick={onClick}
  ondblclick={onDoubleClick}
  oncontextmenu={onContextMenu}
  onkeydown={onKey}
  onpointerover={onPointerOnEntry}
  onpointermove={onPointerOnEntry}
  onpointerout={onPointerOut}
>
  {#each cols as col (col.id)}
    <span class="cell {col.id}" style="width: {col.width_px}px;">
      {#if col.id === "name"}
        {#if iconUrl}
          <img class="row-icon" src={iconUrl} alt="" aria-hidden="true" />
        {:else}
          <span class="row-icon fallback" aria-hidden="true">{iconFallback}</span>
        {/if}
      {/if}
      {#each marks(col.id, cellText(col.id)) as seg, i (i)}{#if seg.hit}<mark
            class="match">{seg.text}</mark>{:else}{seg.text}{/if}{/each}
      {#if col.id === "name" && hit.volume_offline}
        <!-- SRC-M14: the drive this file lives on is not plugged in.
             Shown on the name cell because that is the one column the
             user cannot switch off. -->
        <span class="offline-badge" title={t("results-offline-badge-title")}>
          {t("results-offline-badge", { name: hit.volume_label ?? "" })}
        </span>
      {/if}
      {#if col.id === "name" && hit.lens === "similarity" && settingsStore.state.show_minhash_similarity_score}
        <!-- Build 7 (TASK-040): how alike the names are, 0 to 1 (Options › View). -->
        <span class="similarity-badge" data-testid="similarity-score">
          {t("results-similarity-score", {
            score: hit.score.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })
          })}
        </span>
      {/if}
    </span>
  {/each}
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    width: 100%;
    padding: 0;
    /* Per-state Fonts & Colors overrides fall back to the theme tokens
     * so users only deviate where they set a custom value. */
    background: var(--row-normal-bg, transparent);
    border: 0;
    border-bottom: 1px solid var(--border);
    color: var(--row-normal-fg, var(--text-primary));
    font-weight: var(--row-normal-weight, normal);
    font-style: var(--row-normal-style, normal);
    text-align: left;
    cursor: default;
    font-size: 13px;
    border-radius: 0;
  }
  .offline-badge,
  .similarity-badge {
    margin-left: 8px;
    padding: 0 6px;
    border-radius: 9px;
    font-size: 10px;
    white-space: nowrap;
    background: rgba(127, 127, 127, 0.2);
    color: var(--text-secondary);
  }
  /* The run of characters the user typed.
     `<mark>` for the semantics — a screen reader announces it as marked
     text, which is exactly what it is — but none of the default styling.
     The browser default is a yellow block that fights every theme and
     turns a list of fifty rows into a highlighter accident; weight is
     what the eye needs here, and `inherit` on colour and background keeps
     the mark legible on a selected or hovered row instead of punching a
     light rectangle through it. */
  .row :global(mark.match) {
    background: transparent;
    color: inherit;
    font-weight: 700;
  }
  .row:hover {
    background: var(--row-highlighted-bg, var(--bg-surface-2));
    color: var(--row-highlighted-fg, var(--text-primary));
    font-weight: var(--row-highlighted-weight, normal);
    font-style: var(--row-highlighted-style, normal);
  }
  .row.selected {
    background: var(
      --row-selected-bg,
      color-mix(in srgb, var(--accent-cyan) 18%, transparent)
    );
    color: var(--row-selected-fg, var(--text-primary));
    font-weight: var(--row-selected-weight, normal);
    font-style: var(--row-selected-style, normal);
  }
  .row.selected:hover {
    background: var(
      --row-selected-highlighted-bg,
      color-mix(in srgb, var(--accent-cyan) 26%, transparent)
    );
    color: var(--row-selected-highlighted-fg, var(--text-primary));
    font-weight: var(--row-selected-highlighted-weight, normal);
    font-style: var(--row-selected-highlighted-style, normal);
  }
  .cell {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0 8px;
    flex-shrink: 0;
    box-sizing: border-box;
  }
  .row-icon {
    display: inline-block;
    width: 16px;
    height: 16px;
    margin-right: 6px;
    vertical-align: middle;
    object-fit: contain;
  }
  .row-icon.fallback {
    text-align: center;
    line-height: 16px;
    font-size: 12px;
  }
  .cell.path {
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .cell.size,
  .cell.modified {
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }
</style>
