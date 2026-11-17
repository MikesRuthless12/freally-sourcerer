<script lang="ts" module>
  /** A number on the field's step grid from `min`, inside its range. */
  export function settle(value: number, min: number, max: number, step: number): number {
    const stepped = step > 0 ? min + Math.round((value - min) / step) * step : value;
    const decimals = String(step).split(".")[1]?.length ?? 0;
    return Math.min(max, Math.max(min, Number(stepped.toFixed(decimals))));
  }
</script>

<script lang="ts">
  // ⛔⛔ THE KIT'S NUMBER FIELD — Freally Oscillate's `kit/NumberField.tsx` (TASK-437T), ported to
  // Svelte 5 (Build 5.9, TASK-027). Direction C's well, a real `spinbutton`:
  // - its keys: ↑ / ↓ step (with Shift, ten steps), Page Up / Page Down ten, Home / End the ends,
  //   each committing at once; a typed number commits on Enter or on leaving the field, stepped
  //   and clamped, and Escape puts the value back;
  // - mixed: `value: null` is several that differ: the field is empty with the caller's word for
  //   it, said to a screen reader too, and leaving it untouched changes nothing;
  // - ⛔ its keys are its own: they never reach the page's shortcuts;
  // - ⛔ disabled means disabled.
  // ⚠ The text and the value are separate state: `-` on the way to a negative number is not one.
  import { uid } from "./layer";

  interface Props {
    /** Its name, said and shown above it (unless `hideLabel`). */
    label: string;
    hideLabel?: boolean;
    /** The number, or `null` for several that differ. */
    value: number | null;
    min: number;
    max: number;
    step?: number;
    /** Shown after the number: *MB*, *%*, *ms*. */
    unit?: string;
    /** The word for values that differ, shown in the empty field. */
    mixed?: string;
    /** A typed or stepped number, already stepped and clamped. */
    onCommit: (value: number) => void;
    disabled?: boolean;
    /** The status bar's sentence. */
    hint?: string;
    /** The well's width. */
    width?: string;
    testId?: string;
  }

  let { label, hideLabel, value, min, max, step = 1, unit, mixed, onCommit, disabled, hint, width, testId }: Props = $props();

  const id = uid("kit-number");
  const shown = $derived(value === null ? "" : String(value));
  let text = $state("");

  // ⚠ Follows the value when it changes from outside: an undo, another row chosen.
  $effect.pre(() => {
    text = shown;
  });

  function commit(next: number): void {
    if (disabled === true) return;
    const settled = settle(next, min, max, step);
    text = String(settled);
    if (settled !== value) onCommit(settled);
  }

  function commitTyped(): void {
    if (text.trim() === "" || text === shown) {
      text = shown;
      return;
    }
    const typed = Number(text);
    if (!Number.isFinite(typed)) {
      text = shown;
      return;
    }
    commit(typed);
  }

  function onKeyDown(event: KeyboardEvent): void {
    // ⛔ An Escape with nothing to put back is not the field's: it goes on to the dialog.
    if (event.key === "Escape" && text === shown) return;
    // ⛔ The field's keys are the field's: never the page's shortcuts.
    event.stopPropagation();
    event.stopImmediatePropagation();
    if (disabled === true) return;
    const from = value ?? settle(0, min, max, step);
    const by = (steps: number): void => {
      event.preventDefault();
      commit(from + steps * step);
    };
    switch (event.key) {
      case "ArrowUp":
        by(event.shiftKey ? 10 : 1);
        return;
      case "ArrowDown":
        by(event.shiftKey ? -10 : -1);
        return;
      case "PageUp":
        by(10);
        return;
      case "PageDown":
        by(-10);
        return;
      case "Home":
        event.preventDefault();
        commit(min);
        return;
      case "End":
        event.preventDefault();
        commit(max);
        return;
      case "Enter":
        event.preventDefault();
        commitTyped();
        return;
      case "Escape":
        // ⚠ The value back, and the Escape kept from the dialog, because it changed one.
        event.preventDefault();
        text = shown;
        return;
      default:
    }
  }
</script>

<span class="freally-kit-field" data-hint={hint}>
  <label for={id} class="freally-kit-eng" hidden={hideLabel === true}>{label}</label>
  <span class="freally-kit-numwin" data-disabled={disabled === true} style:inline-size={width}>
    <input
      {id}
      type="text"
      inputmode="decimal"
      role="spinbutton"
      class="freally-kit-number"
      aria-label={hideLabel === true ? label : undefined}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={value ?? undefined}
      aria-valuetext={value === null ? mixed : unit === undefined ? String(value) : `${value} ${unit}`}
      placeholder={value === null ? mixed : undefined}
      bind:value={text}
      {disabled}
      data-testid={testId}
      data-mixed={value === null}
      onkeydown={onKeyDown}
      onblur={commitTyped}
    />
    {#if unit !== undefined}
      <span class="freally-kit-number-unit" aria-hidden="true">{unit}</span>
    {/if}
  </span>
</span>
