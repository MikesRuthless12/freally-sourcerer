<script lang="ts" module>
  export interface Readout {
    readonly label: string;
    readonly value: string;
    readonly testId?: string;
  }
</script>

<script lang="ts">
  // ⛔ A display strip (Oscillate's `kit/Panel.tsx`): each figure under its label, in a recessed
  // window, tabular digits.
  interface Props {
    readouts: readonly Readout[];
    /** What the strip shows, said once for all of it. */
    label: string;
    testId?: string;
  }
  let { readouts, label, testId }: Props = $props();
</script>

<div class="freally-kit-display" role="group" aria-label={label} data-testid={testId}>
  {#each readouts as readout (readout.label)}
    <div class="freally-kit-display-cell">
      <span class="freally-kit-display-label">{readout.label}</span>
      <span class="freally-kit-display-value" data-testid={readout.testId}>{readout.value}</span>
    </div>
  {/each}
</div>
