<script lang="ts">
  // Build 10 (TASK-056): a result's picture on its tile, `size` px square. The thumbnail the system
  // draws (on Windows, the one Explorer shows: a picture, a video's frame, a document's page),
  // fitted and never cropped; where it has none (or while it is asked for), the file's type icon.
  // Asked for only once the tile comes near the screen: a search can hold thousands of results.
  import type { QueryHit } from "../../lib/ipc/types";
  import { iconStore } from "../../lib/stores/icon_store.svelte";
  import { thumbStore } from "../../lib/stores/thumbs.svelte";
  import { isFolder } from "../../lib/result_entry";

  interface Props {
    hit: QueryHit;
    size: number;
  }
  let { hit, size }: Props = $props();

  let square = $state<HTMLElement | null>(null);
  let near = $state(typeof IntersectionObserver === "undefined");

  $effect(() => {
    if (!square || near) return;
    const watch = new IntersectionObserver(
      (seen) => {
        if (seen.some((s) => s.isIntersecting)) near = true;
      },
      { rootMargin: "300px" }
    );
    watch.observe(square);
    return () => watch.disconnect();
  });

  const folder = $derived(isFolder(hit));
  // A folder, or a file on a drive that is not plugged in, has no picture to read.
  const picture = $derived(
    near && !folder && !hit.volume_offline ? thumbStore.get(hit.path, size) : null
  );
  const icon = $derived((iconStore.tick, iconStore.get(hit.ext ?? "", folder)));
</script>

<span class="thumb" style="width: {size}px; height: {size}px;" bind:this={square} data-testid="tile-picture">
  {#if picture}
    <img class="picture" src={picture} alt="" draggable="false" />
  {:else if icon}
    <img class="icon" src={icon} alt="" draggable="false" />
  {:else}
    <span class="glyph" aria-hidden="true">{folder ? "📁" : "📄"}</span>
  {/if}
</span>

<style>
  .thumb {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .picture {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    border-radius: 3px;
  }
  /* The type icon at the size the system draws it (32 px), never stretched soft. */
  .icon {
    width: min(32px, 100%);
    height: min(32px, 100%);
    object-fit: contain;
  }
  .glyph {
    font-size: min(28px, calc(var(--tile-size, 48px) * 0.6));
    line-height: 1;
  }
</style>
