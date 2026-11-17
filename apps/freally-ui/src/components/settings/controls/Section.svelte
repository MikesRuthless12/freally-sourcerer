<script lang="ts">
  interface Props {
    title: string;
    children: import("svelte").Snippet;
  }
  let { title, children }: Props = $props();
</script>

<section class="sect">
  <h3>{title}</h3>
  <div class="body">
    {@render children()}
  </div>
</section>

<style>
  .sect {
    margin-bottom: 18px;
  }
  /* Groups are split by rules, never boxes in boxes (Oscillate's MASTER §2): a 1 px rule with
     its lit edge under it. */
  .sect + :global(.sect) {
    padding-top: 14px;
    border-top: 1px solid var(--border);
    box-shadow: inset 0 1px 0 var(--kit-lit-edge);
  }
  /* The engraved label (MASTER §1). */
  h3 {
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--text-secondary);
    text-shadow: 0 1px 0 var(--kit-lit-edge);
    margin: 0 0 6px;
  }
  .body {
    padding: 4px 0 4px 12px;
    margin-left: 4px;
  }
</style>
