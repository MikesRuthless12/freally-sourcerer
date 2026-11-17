<script lang="ts">
  // The icon toggle: on or off, drawn as the kit's cap with its LED pip (Oscillate's
  // `IconToggle`). Its four looks (gray, white under the pointer, green on) are `kit.css`'s.
  import type { ComponentProps } from "svelte";

  import Cap from "./Cap.svelte";

  type Props = Omit<ComponentProps<typeof Cap>, "onPress" | "pressed"> & {
    on: boolean;
    onChange: (on: boolean) => void;
  };
  let { on, onChange, ...rest }: Props = $props();
</script>

<Cap {...rest} pressed={on} onPress={() => onChange(!on)} />
