<script lang="ts">
  // An Options row that is on or off. ⛔ Drawn as the hardware set's on/off switch (Build 5.9,
  // TASK-029), as Oscillate's Settings draw theirs: `hardware/Switch.svelte`. The name stays, so the
  // 112 rows that use it say what they did.
  import Switch from "../../hardware/Switch.svelte";

  interface Props {
    label: string;
    checked: boolean;
    onChange: (next: boolean) => void;
    disabled?: boolean;
    id?: string;
    description?: string;
  }
  let { label, checked, onChange, disabled = false, id, description }: Props = $props();
</script>

<Switch {label} {checked} {onChange} {disabled} {id} {description} />
