<script lang="ts">
  import { registry } from "../../lib/commands/registry.svelte";
  import type { CommandId } from "../../lib/commands/ids";
  import { typeFilterStore, type TypeFilterId } from "../../lib/stores/type_filter.svelte";
  import { t } from "../../lib/i18n/t";

  interface FilterChip {
    id: TypeFilterId;
    labelKey: string;
    icon: string;
  }

  // PRD §8.28 Search filter set + Freally additions.
  const CHIPS: FilterChip[] = [
    { id: "audio", labelKey: "quick-filter-audio", icon: "♪" },
    { id: "video", labelKey: "quick-filter-video", icon: "▶" },
    { id: "picture", labelKey: "quick-filter-image", icon: "▣" },
    { id: "document", labelKey: "quick-filter-document", icon: "📄" },
    { id: "executable", labelKey: "quick-filter-executable", icon: "▷" },
    { id: "compressed", labelKey: "quick-filter-archive", icon: "🗜" },
    { id: "folder", labelKey: "menu-search-filter-folder", icon: "📁" }
  ];

  // The Search menu's own command for the kind: one handler for the chip,
  // the sidebar and the menu.
  async function toggle(chip: FilterChip) {
    await registry.run(`search.filter.${chip.id}` as CommandId);
  }
</script>

<div class="palette" role="toolbar" aria-label={t("menu-view-filters")}>
  {#each CHIPS as chip (chip.id)}
    <button
      type="button"
      class="chip"
      aria-pressed={typeFilterStore.has(chip.id)}
      onclick={() => toggle(chip)}
    >
      <span class="icon" aria-hidden="true">{chip.icon}</span>
      <span>{t(chip.labelKey)}</span>
    </button>
  {/each}
</div>

<style>
  .palette {
    display: flex;
    gap: 6px;
    padding: 6px 12px;
    background: var(--kit-chassis-2);
    border-bottom: 1px solid var(--border);
    overflow-x: auto;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 10px;
    background: var(--bg-surface-2);
    border: 1px solid var(--border);
    border-radius: 999px;
    color: var(--color-text-2);
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
  }
  .chip:hover:not(:disabled) {
    color: var(--color-text);
  }
  /* ⛔ The toggles' four looks (TASK-031B): on is green, under the pointer too. */
  .chip[aria-pressed="true"],
  .chip[aria-pressed="true"]:hover:not(:disabled) {
    background: color-mix(in srgb, var(--color-primary) 18%, transparent);
    border-color: var(--color-primary-ink);
    color: var(--color-primary-ink);
  }
  .icon {
    font-size: 11px;
  }
</style>
