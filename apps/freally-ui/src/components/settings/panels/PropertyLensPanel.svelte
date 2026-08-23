<script lang="ts">
  // SRC-N01 — Settings → Lenses → Properties.
  //
  // The per-group toggles are the "per-property index on/off toggles"
  // the roadmap asks for, at the granularity a person actually thinks
  // in: nobody switches off `aspect-ratio` and leaves `width` on, but
  // plenty of people never search fonts.
  import { settingsStore } from "../../../lib/stores/settings.svelte";
  import { settingsDialog } from "../../../lib/stores/settings_dialog.svelte";
  import { t } from "../../../lib/i18n/t";
  import Section from "../controls/Section.svelte";
  import Checkbox from "../controls/Checkbox.svelte";
  import NumberInput from "../controls/NumberInput.svelte";
  import { PROPERTY_GROUPS, PROPERTIES } from "../../../lib/properties";
  import type { PropertyLensSettings } from "../../../lib/ipc/types";

  const lens = $derived(settingsStore.state.lens_property);

  function patch(p: Partial<PropertyLensSettings>) {
    settingsStore.patch({ lens_property: { ...settingsStore.state.lens_property, ...p } });
    settingsDialog.markDirty("lenses.property");
  }

  function groupEnabled(group: string): boolean {
    return !(lens.disabled_groups ?? []).includes(group);
  }

  function setGroup(group: string, enabled: boolean) {
    const off = new Set(lens.disabled_groups ?? []);
    if (enabled) off.delete(group);
    else off.add(group);
    patch({ disabled_groups: [...off] });
  }

  function countOf(group: string): number {
    return PROPERTIES.filter((p) => p.group === group).length;
  }
</script>

<h1>{t("lens-property")}</h1>
<p class="hint">{t("settings-lp-blurb")}</p>

<Section title={t("section-lens")}>
  <Checkbox
    id="lp-en"
    label={t("settings-lp-enable")}
    checked={lens.enabled}
    onChange={(v) => patch({ enabled: v })}
  />
  <NumberInput
    id="lp-budget"
    label={t("settings-lp-budget")}
    min={50}
    max={10000}
    step={50}
    suffix="ms"
    value={lens.budget_ms}
    onChange={(n) => patch({ budget_ms: n })}
  />
</Section>

<Section title={t("section-lp-groups")}>
  {#each PROPERTY_GROUPS as group (group)}
    <Checkbox
      id={`lp-group-${group}`}
      label={`${group} (${countOf(group)})`}
      checked={groupEnabled(group)}
      onChange={(v) => setGroup(group, v)}
    />
  {/each}
</Section>

<Section title={t("section-lp-columns")}>
  <Checkbox
    id="lp-auto-layouts"
    label={t("settings-lp-auto-layouts")}
    checked={lens.auto_layouts}
    onChange={(v) => patch({ auto_layouts: v })}
  />
</Section>

<Section title={t("section-lp-sqlite")}>
  <p class="hint">{t("settings-lp-sqlite-blurb")}</p>
  <Checkbox
    id="lp-sqlite-rows"
    label={t("settings-lp-sqlite-rows")}
    checked={lens.sqlite_row_peek}
    onChange={(v) => patch({ sqlite_row_peek: v })}
  />
</Section>

<style>
  h1 {
    margin: 0 0 4px;
    font-size: 18px;
    color: var(--text-primary);
  }
  .hint {
    margin: 0 0 12px;
    font-size: 12px;
    color: var(--text-secondary);
    max-width: 60ch;
  }
</style>
