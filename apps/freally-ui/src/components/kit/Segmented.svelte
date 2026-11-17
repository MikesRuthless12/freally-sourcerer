<script lang="ts" module>
  export interface Segment<T extends string> {
    readonly value: T;
    readonly label: string;
    readonly shortcut?: string;
    readonly disabled?: boolean;
  }
</script>

<script lang="ts" generics="T extends string">
  // ⛔ THE SEGMENTED SWITCH — Freally Oscillate's `kit/Segmented.tsx` (TASK-437B), ported to
  // Svelte 5 (Build 5.9, TASK-027): one of two to five short choices, each worth seeing at once.
  // Caps side by side inside a well; the chosen one raised and green.
  //
  // ⚠ A radio group, as the platform has always said one: `role="radiogroup"`, each choice
  // `role="radio"` with `aria-checked`, one tab stop (the chosen one), and the arrow keys move AND
  // choose (the radio rule); Home and End go to the ends. ⛔ A disabled choice is skipped and takes
  // no press. ▶ This app's segments are words: Oscillate's glyph segments wait for a glyph family.
  import { pageIsRtl } from "./layer";

  interface Props {
    /** The group's accessible name. */
    label: string;
    value: T;
    options: readonly Segment<T>[];
    onChange: (value: T) => void;
    /** The chosen one pressed again. */
    onReselect?: (value: T) => void;
    disabled?: boolean;
    testId?: string;
    /** The status bar's line for it, under the pointer. */
    hint?: string;
    /** Its name engraved over it, as the kit's dropdown wears its own. */
    showLabel?: boolean;
    /** A tooltip for the whole group. */
    tip?: string;
  }

  let { label, value, options, onChange, onReselect, disabled = false, testId, hint, showLabel = false, tip }: Props = $props();

  const buttons: (HTMLButtonElement | null)[] = [];
  const usable = $derived(options.map((option) => !disabled && option.disabled !== true));

  function move(from: number, step: 1 | -1 | "home" | "end") {
    const count = options.length;
    let at = from;
    for (let i = 0; i < count; i += 1) {
      if (step === "home") at = i;
      else if (step === "end") at = count - 1 - i;
      else at = (((at + step) % count) + count) % count;
      if (usable[at] === true) break;
    }
    const option = options[at];
    if (option === undefined || usable[at] !== true) return;
    buttons[at]?.focus();
    if (option.value !== value) onChange(option.value);
  }

  function onKeyDown(event: KeyboardEvent, index: number) {
    const rtl = pageIsRtl();
    const forward = rtl ? "ArrowLeft" : "ArrowRight";
    const back = rtl ? "ArrowRight" : "ArrowLeft";
    let step: 1 | -1 | "home" | "end" | null = null;
    if (event.key === forward || event.key === "ArrowDown") step = 1;
    else if (event.key === back || event.key === "ArrowUp") step = -1;
    else if (event.key === "Home") step = "home";
    else if (event.key === "End") step = "end";
    if (step === null) return;
    event.preventDefault();
    move(index, step);
  }
</script>

{#snippet group()}
  <div
    role="radiogroup"
    aria-label={label}
    aria-disabled={disabled ? true : undefined}
    class="freally-kit-segmented freally-kit-well"
    data-testid={testId}
    data-hint={hint}
    data-tip={tip}
  >
    {#each options as option, index (option.value)}
      {@const chosen = option.value === value}
      <button
        bind:this={buttons[index]}
        type="button"
        role="radio"
        class="freally-kit-segment"
        aria-checked={chosen}
        data-value={option.value}
        data-icon={false}
        data-tip-key={option.shortcut}
        aria-keyshortcuts={option.shortcut}
        data-testid={testId === undefined ? undefined : `${testId}-${option.value}`}
        disabled={usable[index] !== true}
        tabindex={chosen ? 0 : -1}
        onclick={() => {
          if (usable[index] !== true) return;
          if (chosen) onReselect?.(option.value);
          else onChange(option.value);
        }}
        onkeydown={(event) => onKeyDown(event, index)}
      >
        {option.label}
      </button>
    {/each}
  </div>
{/snippet}

{#if showLabel}
  <span class="freally-kit-field">
    <span class="freally-kit-eng" aria-hidden="true">{label}</span>
    {@render group()}
  </span>
{:else}
  {@render group()}
{/if}
