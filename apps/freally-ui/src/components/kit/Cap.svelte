<script lang="ts">
  // ⛔⛔ THE ICON BUTTON AND THE ICON TOGGLE'S ONE CAP — Freally Oscillate's `kit/IconButton.tsx`
  // (TASK-437B), ported to Svelte 5 (Build 5.9, TASK-027).
  //
  // A real `<button>` drawn as direction C's flush cap: its icon this app's own (a snippet), its
  // accessible name the label, and the same label as its tooltip with the shortcut beside it
  // (`TooltipLayer.svelte`). The toggle wears `aria-pressed` and an LED pip, a hollow ring off, a
  // lit dot on, so its state is shape as well as colour.
  // ⛔ Disabled means disabled: the `disabled` attribute, no hover and no press look, and nothing
  // reaches the handler. The tooltip still shows, and says why when a reason is given.
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  import { tipOf, uid } from "./layer";

  interface Props extends Omit<HTMLButtonAttributes, "children" | "aria-label" | "title" | "onclick"> {
    /** Its name, said and shown. */
    label: string;
    /** Its shortcut, shown beside the name in the tooltip (*F5*, *Ctrl+D*). */
    shortcut?: string;
    /** Its icon, this app's own. */
    icon?: Snippet;
    /** What it does, at more length: its accessible description. */
    description?: string;
    /** Why it is disabled, said in its tooltip while it is. */
    disabledReason?: string;
    /** `sm` in the densest toolbars (28 px); never under the 24 px target. */
    size?: "md" | "sm";
    testId?: string;
    /** A toggle's state; absent on a plain icon button. */
    pressed?: boolean;
    onPress: (event: MouseEvent) => void;
  }

  let {
    label,
    shortcut,
    icon,
    description,
    disabledReason,
    size = "md",
    testId,
    pressed,
    onPress,
    disabled,
    ...rest
  }: Props = $props();

  const describedBy = uid("kit-desc");
</script>

<button
  type="button"
  {...rest}
  {disabled}
  class="freally-kit-cap"
  aria-label={label}
  aria-describedby={description === undefined ? undefined : describedBy}
  aria-pressed={pressed}
  data-tip={tipOf(label, disabled === true, disabledReason)}
  data-tip-key={shortcut}
  data-size={size}
  data-testid={testId}
  onclick={(event) => {
    if (disabled === true) return;
    onPress(event);
  }}
>
  {@render icon?.()}
  {#if description !== undefined}
    <span id={describedBy} class="freally-visually-hidden">{description}</span>
  {/if}
  {#if pressed !== undefined}
    <span class="freally-kit-pip" aria-hidden="true"></span>
  {/if}
</button>
