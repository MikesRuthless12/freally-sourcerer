<script lang="ts">
  // ⛔ A labelled group of controls (Oscillate's `kit/Panel.tsx`): `role="group"`, named by its
  // engraved label.
  import type { Snippet } from "svelte";

  interface Props {
    label: string;
    hideLabel?: boolean;
    children: Snippet;
    testId?: string;
  }
  let { label, hideLabel = false, children, testId }: Props = $props();
</script>

<div role="group" aria-label={label} class="freally-kit-group" data-testid={testId}>
  {#if !hideLabel}
    <span class="freally-kit-eng" aria-hidden="true">{label}</span>
  {/if}
  {@render children()}
</div>
