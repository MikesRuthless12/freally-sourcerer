<script lang="ts">
  // SRC-M18 — inline audio/video playback in the preview pane.
  //
  // The preview pane renders static previews; it never played anything.
  // Auditioning a `lufs:<-14` result meant leaving Freally, which is
  // exactly the workflow the audio lens exists to keep you inside.

  import * as files from "../../lib/ipc/files";
  import * as media from "../../lib/ipc/media";
  import type { Waveform } from "../../lib/ipc/media";
  import { formatBytes, formatClock as clock } from "../../lib/util/format";
  import { t } from "../../lib/i18n/t";
  import WaveScreen from "../plot/WaveScreen.svelte";
  import IconButton from "../kit/IconButton.svelte";
  import Range from "../hardware/Range.svelte";
  import IconToggle from "../kit/IconToggle.svelte";

  interface Props {
    path: string;
    name: string;
    kind: "audio" | "video";
    /** In the hover preview: a video plays at once and loops, its sound at nothing until the
     *  volume is raised (the owner, 2026-11-18: *"playing in real-time"*; a rest never blares). */
    peek?: boolean;
  }
  let { path, name, kind, peek = false }: Props = $props();

  let src = $state<string | null>(null);
  // THE FLEET DISPLAY — three states, and the screen draws each as it is:
  // `undefined` while the analysis is being made (the screen says it is
  // waiting, and draws nothing), the analysis once it answers, and `null`
  // when there is none to be had (no screen at all: a waveform is a nicety).
  let waveform = $state<Waveform | null | undefined>(undefined);
  let error = $state<string | null>(null);
  // `bind:paused` / `bind:currentTime` / `bind:duration` / `bind:volume`
  // keep these in step with the element in both directions, so the
  // transport reads and writes plain variables and there are no
  // state-syncing event handlers to keep matched between the <audio>
  // and <video> branches.
  let paused = $state(true);
  let loop = $state(false);
  let volume = $state(1);
  let position = $state(0);
  let duration = $state(0);

  $effect(() => {
    const target = path;
    let cancelled = false;
    let objectUrl: string | null = null;

    error = null;
    src = null;
    waveform = kind === "audio" ? undefined : null;
    paused = true;
    position = 0;
    duration = 0;
    const watching = peek && kind === "video";
    loop = watching;
    if (watching) volume = 0;

    void (async () => {
      // Started together, not in sequence: the byte read and the
      // waveform decode are independent full passes over the file, and
      // serializing them doubles time-to-first-frame for audio.
      const bytesPromise = media.bytes(target);
      // A waveform is a nicety — failing to draw one must not stop the
      // file playing, so its rejection is swallowed here rather than
      // taken as a load failure below.
      const wavePromise =
        kind === "audio" ? media.waveform(target).catch(() => null) : Promise.resolve(null);

      try {
        const bytes = await bytesPromise;
        if (cancelled) return;
        objectUrl = URL.createObjectURL(new Blob([bytes]));
        src = objectUrl;
      } catch (e) {
        if (!cancelled) error = String(e);
        // Still await the sibling so a rejection cannot surface as an
        // unhandled rejection after this function returns.
        await wavePromise;
        return;
      }
      const w = await wavePromise;
      if (!cancelled) waveform = w;
    })();

    return () => {
      cancelled = true;
      // Revoking is not optional bookkeeping: without it every
      // selection change leaks the whole decoded file, and this pane
      // changes selection on every arrow key.
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  });
</script>

<div class="player" class:peek>
  {#if error}
    <p class="hint">{error}</p>
    <button type="button" class="freally-link" onclick={() => void files.open(path)}>
      {t("media-open-externally")}
    </button>
  {:else if !src}
    <p class="hint">{t("preview-loading")}</p>
  {:else}
    {#if kind === "video"}
      <!-- svelte-ignore a11y_media_has_caption -->
      <video
        {src}
        class="video"
        autoplay={peek}
        bind:paused
        bind:currentTime={position}
        bind:duration
        bind:volume
        {loop}
        aria-label={name}
      ></video>
    {:else}
      <audio
        {src}
        bind:paused
        bind:currentTime={position}
        bind:duration
        bind:volume
        {loop}
        aria-label={name}
      ></audio>

      {#if waveform !== null}
        <!-- The waveform, on the plot kit: the whole track in the screen's
             own width, the played part lit up to the playhead, a press to
             seek. `bind:currentTime` moves `position` about sixty times a
             second while the track plays; the screen moves one attribute
             for it (its played part is cut, not drawn again). -->
        <WaveScreen {name} {waveform} {position} {duration} onSeek={(seconds) => (position = seconds)} />
      {/if}
    {/if}

    <div class="transport">
      <IconButton label={t("media-play-pause")} onclick={() => (paused = !paused)} size="sm">{#snippet icon()}<span aria-hidden="true">{paused ? "▶" : "⏸"}</span>{/snippet}</IconButton>
      <span class="time">{clock(position)}</span>
      <!-- The set's slider (Build 5.9, TASK-029): the rendered thumb, the groove lit to the place. -->
      <Range
        min={0}
        max={duration || 0}
        step="0.01"
        value={position}
        oninput={(e) => (position = Number(e.currentTarget.value))}
        aria-label={t("media-seek")}
        style="flex: 1; min-width: 40px"
      />
      <span class="time">{clock(duration)}</span>
      <IconToggle label={t("media-loop")} on={loop} onChange={(next) => (loop = next)} size="sm">{#snippet icon()}<span aria-hidden="true">↺</span>{/snippet}</IconToggle>
      <Range
        min={0}
        max={1}
        step="0.01"
        value={volume}
        oninput={(e) => (volume = Number(e.currentTarget.value))}
        aria-label={t("media-volume")}
        style="width: 64px"
      />
    </div>
  {/if}
</div>

<style>
  .player {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .hint {
    margin: 0;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .video {
    width: 100%;
    max-height: 240px;
    background: var(--video-ground);
    border-radius: 4px;
  }
  /* In the hover preview the video takes the square, its controls under it. */
  .player.peek {
    flex: 1;
    min-height: 0;
  }
  .player.peek .video {
    flex: 1;
    min-height: 0;
    max-height: none;
    object-fit: contain;
  }
  .transport {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .time {
    color: var(--text-secondary);
    font: 11px/1 var(--font-mono);
    min-width: 34px;
  }
</style>
