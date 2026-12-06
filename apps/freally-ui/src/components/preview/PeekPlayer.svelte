<script lang="ts">
  // ⛔ THE HOVER PREVIEW'S PLAYER (the owner, 2026-11-18): a sound or a video in the square
  // *"should just start from the beginning and play the video/sound bite"*, *"with sound … unless
  // you specifically ask it not to"* (Options › View › Hover preview plays sound), with *"the
  // waveform and the timeline for the sound or video file, but you should not be able to ffwd,
  // rwd, or stop or pause"*: *"with the time on the file out of the total"*.
  //
  // So: no controls of the element's own; it plays once from the start; the waveform (the plot
  // kit's screen, which seeks nowhere here) and a timeline that moves on its own.
  //
  // ⛔ Until 2027-09-29 it waits for Play (the owner's word of 2026-12-05, his rule *Nothing of
  // anyone else's*): Apple's US 8,117,548 claims a rollover preview that shows more of a file the
  // longer the pointer stays, so nothing here plays because the pointer rests. One button, Play;
  // still no seek, stop or pause (`hover_still.test.ts`).
  import * as media from "../../lib/ipc/media";
  import type { Waveform } from "../../lib/ipc/media";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { formatClock as clock } from "../../lib/util/format";
  import { t } from "../../lib/i18n/t";
  import WaveScreen from "../plot/WaveScreen.svelte";

  interface Props {
    path: string;
    name: string;
    kind: "audio" | "video";
  }
  let { path, name, kind }: Props = $props();

  let src = $state<string | null>(null);
  // `undefined` while the analysis is made, `null` when there is none (no screen then).
  let waveform = $state<Waveform | null | undefined>(undefined);
  let error = $state<string | null>(null);
  let position = $state(0);
  let duration = $state(0);
  let player = $state<HTMLMediaElement | null>(null);
  let started = $state(false);
  const muted = $derived(settingsStore.state.hover_preview_sound === false);
  // The analysis knows the length before the element has read it.
  const total = $derived(duration > 0 ? duration : (waveform?.duration_ms ?? 0) / 1000);

  $effect(() => {
    const target = path;
    let cancelled = false;
    let objectUrl: string | null = null;
    src = null;
    error = null;
    waveform = undefined;
    position = 0;
    duration = 0;
    started = false;
    // A video's sound track draws its waveform too; none, and the timeline stands alone.
    const wave = media.waveform(target).catch(() => null);
    void (async () => {
      try {
        const bytes = await media.bytes(target);
        if (cancelled) return;
        objectUrl = URL.createObjectURL(new Blob([bytes]));
        src = objectUrl;
      } catch (e) {
        if (!cancelled) error = String(e);
      }
      const w = await wave;
      if (!cancelled) waveform = w;
    })();
    return () => {
      cancelled = true;
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  });
</script>

<div class="peek-player" class:video={kind === "video"}>
  {#if error}
    <p class="hint">{error}</p>
  {:else if !src}
    <p class="hint">{t("preview-loading")}</p>
  {:else if kind === "video"}
    <!-- svelte-ignore a11y_media_has_caption -->
    <video {src} class="video" bind:this={player} {muted} bind:currentTime={position} bind:duration aria-label={name}
    ></video>
  {:else}
    <audio {src} bind:this={player} {muted} bind:currentTime={position} bind:duration aria-label={name}></audio>
  {/if}
  {#if src && !error && !started}
    <button type="button" class="freally-textbutton play" data-testid="peek-play"
      onclick={() => {
        started = true;
        void player?.play();
      }}>{t("peek-play")}</button>
  {/if}
  {#if !error && waveform !== null}
    <WaveScreen {name} {waveform} {position} duration={total} />
  {/if}
  {#if !error}
    <div class="timeline" aria-hidden="true">
      <div class="played" style="width: {total > 0 ? Math.min(100, (position / total) * 100) : 0}%"></div>
    </div>
    <p class="time" data-testid="peek-time">{clock(position)} / {clock(total)}</p>
  {/if}
</div>

<style>
  .peek-player {
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex: 1;
    min-height: 0;
  }
  .play {
    flex: none;
    align-self: flex-start;
  }
  .hint {
    margin: 0;
    color: var(--text-secondary);
    font-size: 13px;
  }
  .video {
    flex: 1;
    min-height: 0;
    width: 100%;
    object-fit: contain;
    background: var(--video-ground);
    border-radius: 4px;
  }
  .timeline {
    flex: none;
    height: 4px;
    border-radius: 2px;
    background: var(--color-ctl-line);
    overflow: hidden;
  }
  .played {
    height: 100%;
    background: var(--color-primary);
  }
  .time {
    flex: none;
    margin: 0;
    font-family: var(--font-mono);
    font-size: 13px;
    color: var(--text-primary);
    font-variant-numeric: tabular-nums;
  }
</style>
