<script lang="ts">
  // ⛔⛔ THE ON/OFF SWITCH — Freally Oscillate's `controls/Toggle.tsx` (Freally Flipcopy's switch),
  // ported to Svelte 5 (Build 5.9, TASK-029): every setting that is on or off, as Oscillate's
  // Settings have it.
  //
  // ⛔ A real `<button>` with `role="switch"` and `aria-checked`, not a styled box and not a
  // checkbox pretending: its keys, its focus and its announcement are the platform's.
  // ⛔ Not colour alone: on and off differ in the knob's position and in the word pressed into the
  // free side as well as in the track's colour. The pill track and the round knob with its shadow
  // are the playbook's renders (`--hw-art-switch_*`); the word is the page's, in every language.
  // ⚠ A picture of a physical object: on is to the right in every language.
  // ⛔ The why is said WITH the switch: the description drawn beside it and the undrawn hint are
  // both its `aria-describedby`.
  import { t } from "../../lib/i18n/t";
  import { uid } from "../kit/layer";

  interface Props {
    label: string;
    /** The line under the label: where the why goes. */
    description?: string;
    /** The why, for a switch with no room to draw it: said to a reader, shown as the row's tooltip. */
    hint?: string;
    checked: boolean;
    onChange: (checked: boolean) => void;
    disabled?: boolean;
    testId?: string;
    /** The switch's own id, for a row a caller names. */
    id?: string;
  }

  let { label, description, hint, checked, onChange, disabled = false, testId, id }: Props = $props();

  const base = uid("switch");
  const descriptionId = $derived(description ? `${base}-description` : undefined);
  const hintId = $derived(hint ? `${base}-hint` : undefined);
  // ⚠ The drawn line first, then the hint: the order a sighted reader meets them.
  const describedBy = $derived([descriptionId, hintId].filter((part) => part !== undefined).join(" "));
</script>

<label class="freally-toggle-row" title={hint}>
  <span class="freally-toggle-text">
    <span class="freally-toggle-label">{label}</span>
    {#if descriptionId !== undefined}
      <span id={descriptionId} class="freally-toggle-description">{description}</span>
    {/if}
    {#if hintId !== undefined}
      <span id={hintId} class="freally-visually-hidden">{hint}</span>
    {/if}
  </span>

  <button
    type="button"
    role="switch"
    {id}
    aria-checked={checked}
    aria-label={label}
    aria-describedby={describedBy === "" ? undefined : describedBy}
    {disabled}
    data-testid={testId}
    class="freally-toggle"
    onclick={() => {
      // ⛔ Disabled means disabled: Svelte, unlike React, hands a disabled button a dispatched click.
      if (disabled) return;
      onChange(!checked);
    }}
  >
    <span class="freally-toggle-body" aria-hidden="true">
      <!-- both words laid in one place, one shown: the pill is as wide as the longer, so turning
           it never moves anything beside it -->
      <span class="freally-toggle-words">
        <span class="freally-toggle-word" data-shown={checked}>{t("opt-on")}</span>
        <span class="freally-toggle-word" data-shown={!checked}>{t("opt-off")}</span>
      </span>
      <span class="freally-toggle-knob"></span>
    </span>
  </button>
</label>
