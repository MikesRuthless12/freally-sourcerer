<script lang="ts">
  // Settings ▸ Accessibility (the owner, 2026-12-04: really good accessibility in
  // every app). Kept by Apply or OK like every panel; applied then, and put back
  // on Cancel (lib/stores/accessibility_apply.ts, the UI kit's a11y.js).
  import { settingsStore } from "../../../lib/stores/settings.svelte";
  import { settingsDialog } from "../../../lib/stores/settings_dialog.svelte";
  import Section from "../controls/Section.svelte";
  import Dropdown from "../controls/Dropdown.svelte";
  import { t } from "../../../lib/i18n/t";
  import type { SettingsState } from "../../../lib/ipc/types";
  import { TEXT_SCALES } from "../../../ui-kit/a11y.js";

  function patch<K extends keyof SettingsState>(key: K, value: SettingsState[K]) {
    settingsStore.patch({ [key]: value } as Partial<SettingsState>);
    settingsDialog.markDirty("general.accessibility");
  }
</script>

<h1>{t("settings-node-accessibility")}</h1>
<p class="hint">{t("a11y-hint")}</p>

<Section title={t("settings-node-accessibility")}>
  <Dropdown
    id="a11y-color-vision"
    label={t("a11y-color-vision")}
    value={settingsStore.state.color_vision}
    options={[
      { value: "none", label: t("a11y-color-vision-none") },
      { value: "red-green", label: t("a11y-color-vision-red-green") },
      { value: "blue-yellow", label: t("a11y-color-vision-blue-yellow") },
      { value: "mono", label: t("a11y-color-vision-mono") }
    ]}
    onChange={(v) => patch("color_vision", v)}
  />
  <Dropdown
    id="a11y-contrast"
    label={t("a11y-contrast")}
    value={settingsStore.state.contrast}
    options={[
      { value: "system", label: t("a11y-contrast-system") },
      { value: "normal", label: t("a11y-contrast-normal") },
      { value: "high", label: t("a11y-contrast-high") }
    ]}
    onChange={(v) => patch("contrast", v)}
  />
  <Dropdown
    id="a11y-motion"
    label={t("a11y-motion")}
    value={settingsStore.state.reduce_motion}
    options={[
      { value: "system", label: t("a11y-motion-system") },
      { value: "on", label: t("a11y-motion-on") },
      { value: "off", label: t("a11y-motion-off") }
    ]}
    onChange={(v) => patch("reduce_motion", v)}
  />
  <Dropdown
    id="a11y-text-size"
    label={t("a11y-text-size")}
    value={String(settingsStore.state.text_scale)}
    options={TEXT_SCALES.map((scale) => ({ value: String(scale), label: `${Math.round(scale * 100)} %` }))}
    onChange={(v) => patch("text_scale", Number(v))}
  />
</Section>
