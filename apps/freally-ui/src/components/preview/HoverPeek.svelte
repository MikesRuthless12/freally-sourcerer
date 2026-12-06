<script lang="ts">
  // ⛔ THE HOVER PREVIEW (the owner, 2026-11-17 and -18): the square beside the pointer once it has
  // rested on a result's entry for a second and a half (`hover_peek.svelte.ts` says when, and where).
  //
  // Not a third preview: it asks `files.preview`, as the preview pane and Quick Look do, so a
  // format that shows in one shows here. A sound or a video plays in a player of its own
  // (`PeekPlayer.svelte`): from the start, with sound, nothing to press. What can't be previewed
  // opens nothing at all: no square that only says so.
  import { PEEK_SIDE, hoverPeekStore, placeBeside } from "../../lib/stores/hover_peek.svelte";
  import * as files from "../../lib/ipc/files";
  import { mediaKind } from "../../lib/ipc/media";
  import { t } from "../../lib/i18n/t";
  import type { PreviewPayload } from "../../lib/ipc/types";
  import PeekPlayer from "./PeekPlayer.svelte";

  let payload = $state<PreviewPayload | null>(null);
  let square = $state<HTMLElement | null>(null);
  // A picture is unseen until it has drawn, and opens nothing if it never does (found by the owner,
  // 2026-11-18: a picture that would not decode showed the browser's broken picture and its name).
  let drawn = $state(false);
  let broken = $state(false);

  const target = $derived(hoverPeekStore.target);
  const media = $derived(target ? mediaKind(target.ext) : null);
  // Below the title bar the app draws: it is part of the page, and above everything in it.
  const place = $derived(
    hoverPeekStore.at
      ? placeBeside(hoverPeekStore.at, {
          width: innerWidth,
          height: innerHeight,
          top: document.querySelector('[data-testid="titlebar"]')?.getBoundingClientRect().bottom ?? 0
        })
      : null
  );
  // ⛔ A picture is drawn once onto a canvas, still (an animated GIF, PNG or WebP shows its first
  // frame), never as an image that plays: Apple's US 8,117,548 (live until 2027-09-29) claims a
  // rollover preview showing more of a file the longer the pointer stays (the owner's word,
  // 2026-12-05; `hover_still.test.ts`).
  let still = $state<HTMLCanvasElement | null>(null);
  $effect(() => {
    const url = picture;
    const canvas = still;
    if (!url || !canvas) return;
    const img = new Image();
    img.onload = () => {
      const most = PEEK_SIDE * (globalThis.devicePixelRatio || 1);
      const scale = Math.min(1, most / Math.max(img.naturalWidth, img.naturalHeight, 1));
      canvas.width = Math.max(1, Math.round(img.naturalWidth * scale));
      canvas.height = Math.max(1, Math.round(img.naturalHeight * scale));
      canvas.getContext("2d")?.drawImage(img, 0, 0, canvas.width, canvas.height);
      drawn = true;
    };
    img.onerror = () => (broken = true);
    img.src = url;
    return () => {
      img.onload = null;
      img.onerror = null;
    };
  });
  const text = $derived(payload?.kind === "text" && payload.text ? payload.text : null);
  const picture = $derived(payload?.kind === "image" && payload.data_url ? payload.data_url : null);

  // The file's preview, asked once it opens. The trust the pane takes from a click, taken here from
  // three seconds of rest on the name: the person chose this row.
  $effect(() => {
    const shown = target;
    payload = null;
    drawn = false;
    broken = false;
    if (!shown || mediaKind(shown.ext)) return;
    let cancelled = false;
    void (async () => {
      try {
        const answer = await files.preview(shown.path);
        if (!cancelled) payload = answer;
      } catch {
        // nothing to show, and the square stays closed
      }
    })();
    return () => {
      cancelled = true;
    };
  });

  // A press or the wheel anywhere but the square, any key, or the window losing focus: closed now,
  // and a wait still running stopped too. A click on a name is not a rest: the square never pops
  // up three seconds after someone clicked a row and kept the mouse still.
  $effect(() => {
    const outside = (e: Event) => {
      if (!(square && e.target instanceof Node && square.contains(e.target))) hoverPeekStore.close();
    };
    const close = () => hoverPeekStore.close();
    addEventListener("pointerdown", outside, true);
    addEventListener("wheel", outside, { capture: true, passive: true });
    addEventListener("keydown", close, true);
    addEventListener("blur", close);
    return () => {
      removeEventListener("pointerdown", outside, true);
      removeEventListener("wheel", outside, { capture: true });
      removeEventListener("keydown", close, true);
      removeEventListener("blur", close);
    };
  });
</script>

{#if target && place && (media || text !== null || (picture !== null && !broken))}
  <aside
    bind:this={square}
    class="peek"
    class:drawing={picture !== null && !drawn}
    aria-label={t("hover-preview-label", { name: target.name })}
    data-testid="hover-peek"
    style="left: {place.left}px; top: {place.top}px; width: {place.side}px; height: {place.side}px;"
    onpointerenter={() => hoverPeekStore.keep()}
    onpointerleave={() => hoverPeekStore.leave()}
  >
    <div class="name" title={target.path}>{target.name}</div>
    <div class="body">
      {#if media}
        <PeekPlayer path={target.path} name={target.name} kind={media} />
      {:else if text !== null}
        <pre class="text">{text}</pre>
      {:else if picture !== null}
        <canvas bind:this={still} data-testid="peek-still" role="img" aria-label={target.name}></canvas>
      {/if}
    </div>
  </aside>
{/if}

<style>
  /* Quick Look's glass, at a peek's size; above the results, below every dialog. */
  .peek {
    position: fixed;
    z-index: 55;
    display: flex;
    flex-direction: column;
    background: var(--glass-bg);
    border: 1px solid var(--glass-edge);
    border-radius: var(--kit-r-lg);
    box-shadow: var(--kit-raise);
    overflow: hidden;
    -webkit-backdrop-filter: var(--glass-blur);
    backdrop-filter: var(--glass-blur);
    animation: kit-open var(--kit-t-open) var(--kit-ease);
  }
  .peek.drawing {
    visibility: hidden;
  }
  .name {
    flex: none;
    padding: 6px 10px;
    background: var(--kit-chassis-2);
    border-bottom: 1px solid var(--border);
    color: var(--text-primary);
    font-size: 14px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .body {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    padding: 10px;
    display: flex;
    flex-direction: column;
  }
  .text {
    margin: 0;
    font-family: var(--font-mono);
    font-size: 14px;
    line-height: 1.5;
    color: var(--text-primary);
    white-space: pre-wrap;
    word-break: break-word;
    overflow: hidden;
  }
  canvas {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    margin: auto;
    display: block;
  }
</style>
