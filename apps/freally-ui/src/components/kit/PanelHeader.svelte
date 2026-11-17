<script lang="ts">
  // ⛔ A panel's header (Oscillate's `kit/Panel.tsx`, MASTER §3 rule 4): the title at the start,
  // the panel's switch beside it, its icon actions at the end, on the chassis with a lit edge.
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    /** Beside the title: the panel's tabs or its view switch. */
    children?: Snippet;
    /** At the end: the panel's icon actions (and its main key, where it reads last). */
    actions?: Snippet;
    testId?: string;
  }
  let { title, children, actions, testId }: Props = $props();
</script>

<header class="freally-kit-panel-head" data-testid={testId}>
  <h2 class="freally-kit-panel-title">{title}</h2>
  {@render children?.()}
  {#if actions !== undefined}
    <div class="freally-kit-panel-actions">{@render actions()}</div>
  {/if}
</header>
