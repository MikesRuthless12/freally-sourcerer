<script lang="ts">
  // The icon button: an action, drawn as the kit's cap (Oscillate's `IconButton`).
  import type { ComponentProps } from "svelte";

  import Cap from "./Cap.svelte";

  type Props = Omit<ComponentProps<typeof Cap>, "onPress" | "pressed"> & {
    onclick?: (event: MouseEvent) => void;
  };
  let { onclick, ...rest }: Props = $props();
</script>

<Cap {...rest} onPress={(event) => onclick?.(event)} />
