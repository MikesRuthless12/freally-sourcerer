<script lang="ts" module>
  export type LedState = "on" | "off" | "warn" | "stop";
</script>

<script lang="ts">
  // An LED and its word (Oscillate's `kit/Panel.tsx`): ⛔ never the LED alone, colour is never
  // the only signal.
  import type { Snippet } from "svelte";

  interface Props {
    state: LedState;
    children: Snippet;
    testId?: string;
  }
  let { state, children, testId }: Props = $props();
</script>

<span class="freally-kit-led-word" data-lit={state !== "off"} data-state={state} data-testid={testId}>
  <span class="freally-kit-led" data-state={state} aria-hidden="true"></span>{@render children()}
</span>
