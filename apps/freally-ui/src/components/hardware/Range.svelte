<script lang="ts" module>
  import { art, SLIDER } from "./art";

  const { thumb } = SLIDER;
  /** The render's frame, as a share of the pill the thumb's box is: the same for every slider. */
  export const THUMB_SIZE = `${(thumb.w / thumb.pill.w) * 100}% ${(thumb.h / thumb.pill.h) * 100}%`;
  export const THUMB = art(thumb.file);
</script>

<script lang="ts">
  // A horizontal slider — Freally Oscillate's `hardware/Range.tsx` (Freally Flipcopy's `Range`,
  // exactly), ported to Svelte 5 (Build 5.9, TASK-027). A native `<input type="range">`, its keys,
  // its value and its label all the browser's, drawn as hardware: the thumb is the playbook's
  // render (`slider_thumb.webp`); the groove, the lit run up to the thumb and the thumb's shadow
  // are the page's (`.freally-hard-range` in `styles/controls.css`).
  import type { HTMLInputAttributes } from "svelte/elements";

  import { share } from "./art";

  interface Props extends Omit<HTMLInputAttributes, "type" | "value" | "min" | "max" | "class"> {
    value: number;
    min: number;
    max: number;
  }
  let { value, min, max, ...rest }: Props = $props();
</script>

<input
  {...rest}
  type="range"
  {min}
  {max}
  {value}
  class="freally-hard-range"
  style:--range-thumb={THUMB}
  style:--range-thumb-size={THUMB_SIZE}
  style:--range-ratio={share(value, min, max)}
/>
