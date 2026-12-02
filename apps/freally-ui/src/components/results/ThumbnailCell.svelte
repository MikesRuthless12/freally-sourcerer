<script module lang="ts">
  // One observer for every tile on the page: a search can draw thousands of them.
  const told = new Map<Element, (near: boolean) => void>();
  let watcher: IntersectionObserver | null = null;

  /** Tells `tell` whether `el` is near the screen, each time that changes, until the answer. */
  function watchNear(el: Element, tell: (near: boolean) => void): () => void {
    watcher ??= new IntersectionObserver(
      (seen) => {
        for (const s of seen) told.get(s.target)?.(s.isIntersecting);
      },
      { rootMargin: "300px" }
    );
    told.set(el, tell);
    watcher.observe(el);
    return () => {
      told.delete(el);
      watcher?.unobserve(el);
    };
  }
</script>

<script lang="ts">
  // Build 10 (TASK-056): a result's picture on its tile, `size` px square. The thumbnail the system
  // draws (on Windows, the one Explorer shows: a picture, a video's frame, a document's page),
  // fitted and never cropped; where it has none (or while it is asked for), the file's type icon.
  // Read only while the tile is near the screen: every tile stays drawn, and the pictures kept are
  // the few hundred read most recently (`thumbs.svelte.ts`).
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
  const watched = typeof IntersectionObserver !== "undefined";
  let near = $state(!watched);

  $effect(() => {
    if (!square || !watched) return;
    return watchNear(square, (now) => (near = now));
  });

  const folder = $derived(isFolder(hit));
  // A folder, or a file on a drive that is not plugged in, has no picture to read.
  const wanted = $derived(near && !folder && !hit.volume_offline);
  // Near the screen, the tile holds its picture, so making room never evicts it (B-38).
  $effect(() => {
    if (wanted) return thumbStore.hold(hit.path, size);
  });
  const picture = $derived(wanted ? thumbStore.get(hit.path, size) : null);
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
