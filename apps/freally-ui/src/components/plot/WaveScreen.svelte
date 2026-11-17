<script module lang="ts">
  /** The picture's width before the screen has been measured (and where it never is: a unit test). */
  export const PLOT_FALLBACK_WIDTH = 320;
</script>

<script lang="ts">
  // THE FLEET DISPLAY — a track's waveform, on the Freally plot kit
  // (`src/plot-kit/`: synced from `Freally Bugs/plot-kit`, never edited).
  //
  // The screen, the plot, the inks, the wave, the uprights, the ruler and
  // the waiting words are the kit's own Svelte pieces; this lays them out
  // for a file's preview and gives them what the analysis measured. The
  // wave is drawn in depth, as the owner asked ("the waveforms need to look
  // ultra-realistic too though not just filled in lines"): the band between
  // each slice's lowest and highest sample, the loudness inside it, a lit
  // edge along both; the part not yet played matte, the played part lit,
  // the playhead where it ends.
  //
  // ⛔ Nothing is drawn before the peaks arrive: the screen says it is
  // waiting. And nothing nobody measured: an analysis that knows only the
  // loudest sample of each slice is drawn the same both ways, with no
  // loudness inside it.

  import { Inks, Plot, Ruler, Screen, Uprights, Waiting, Wave, nextInkPrefix } from "../../plot-kit/svelte";
  import { clockAxis, clockText } from "../../plot-kit/core/plot.js";
  import type { Waveform } from "../../lib/ipc/media";
  import { t } from "../../lib/i18n/t";
  import { plotBox } from "./measure";

  interface Props {
    /** The file's name: what the picture is of, said to a screen reader. */
    name: string;
    /** The analysis; `undefined` while it is still being made. */
    waveform: Waveform | undefined;
    /** Where playback stands, and how long the track is, in seconds. */
    position: number;
    duration: number;
    onSeek: (seconds: number) => void;
  }
  let { name, waveform, position, duration, onSeek }: Props = $props();

  // The picture, in its own pixels: the wave between TOP and FOOT round the
  // centre line, the ruler under it.
  const TOP = 4;
  const HALF = 30;
  const MID = TOP + HALF;
  const FOOT = MID + HALF;
  const HEIGHT = FOOT + 20;

  // The inks' ids are page-wide: this plot's own prefix.
  const inks = nextInkPrefix();

  // The picture is as wide as the screen gives it, one unit a pixel, so a
  // figure is its own size and the wave runs edge to edge at any width.
  let frame = $state<HTMLDivElement | null>(null);
  let measured = $state(0);
  $effect(() => {
    if (!frame || typeof ResizeObserver === "undefined") return;
    const seen = new ResizeObserver(() => {
      measured = plotBox(frame)?.width ?? 0;
    });
    seen.observe(frame);
    return () => seen.disconnect();
  });
  const width = $derived(measured > 0 ? Math.round(measured) : PLOT_FALLBACK_WIDTH);

  // What the analysis measured: the band's two edges and the loudness, or
  // (an analysis from before they were measured) the loudest sample alone.
  const band = $derived.by(() => {
    if (!waveform) return null;
    const { highs, lows, body, peaks } = waveform;
    const banded =
      highs !== undefined && lows !== undefined && highs.length === lows.length && highs.length > 0;
    return {
      highs: banded ? highs : peaks,
      lows: banded ? lows : null,
      body: banded && body !== undefined && body.length === highs.length ? body : null
    };
  });

  // ⚠ The played part moves a whole pixel at a time. `position` changes
  // about sixty times a second while the track plays, and the kit's wave
  // draws its played part again each time its share changes: held to the
  // picture's own pixels, that is once for every pixel the playhead
  // crosses (and the playhead stands on a whole pixel, as a 1 px line
  // should).
  const share = $derived(
    duration > 0 ? Math.round(Math.min(1, Math.max(0, position / duration)) * width) / width : 0
  );

  // The ruler: minutes and seconds, each mark with its words.
  const marks = $derived(
    duration > 0
      ? clockAxis(duration, width).marks.map((mark) => ({ ...mark, text: clockText(mark.value) }))
      : []
  );

  /** A figure with a true minus, as the pen writes one. */
  const figure = (value: number, places: number) =>
    `${value < 0 ? "−" : ""}${Math.abs(value).toFixed(places)}`;

  // The head: what the file is (its codec) and the two figures measured.
  // ⚠ One line: the preview pane is narrow, and a third figure (or a longer
  // title) wrapped the head onto a second. The channel count is a small
  // figure in the plot's corner instead.
  const readouts = $derived(
    waveform
      ? [
          { key: "rate", label: "kHz", value: String(waveform.sample_rate / 1000) },
          ...(waveform.lufs_integrated === null
            ? []
            : [{ key: "lufs", label: "LUFS", value: figure(waveform.lufs_integrated, 1) }])
        ]
      : []
  );

  /** A press on the picture: playback goes to that share of the track. */
  function seek(ev: MouseEvent) {
    const box = plotBox(frame);
    if (!(duration > 0) || !band || !box || !(box.width > 0)) return;
    onSeek(Math.min(1, Math.max(0, (ev.clientX - box.left) / box.width)) * duration);
  }
</script>

<Screen title={waveform?.codec ?? ""} label={name} {readouts}>
  <!-- The Seek slider beside the transport is the keyboard's and a screen
       reader's way; a press on the picture is the pointer's. -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="wave-frame" class:wave-seek={band !== null} bind:this={frame} onclick={seek}>
    {#if !band}
      <Waiting {width} height={HEIGHT} words={t("preview-loading")} />
    {:else}
      <Plot {width} height={HEIGHT}>
        <Inks {inks} top={TOP} foot={FOOT} centre={MID} />
        <Uprights xs={marks.map((mark) => mark.x)} x0={0} height={FOOT} />
        <Wave
          highs={band.highs}
          lows={band.lows}
          body={band.body}
          x0={0}
          {width}
          mid={MID}
          half={HALF}
          played={share}
          {inks}
        />
        <g class="wave-corner">
          <text x={width - 2} y={TOP + 9} text-anchor="end" class="plot-corner-text"
            >{waveform?.channels} ch</text
          >
        </g>
        <Ruler {marks} x0={0} y={FOOT} {width} />
      </Plot>
    {/if}
  </div>
</Screen>

<style>
  /* The hand over a picture a press seeks in: asked for here, in a
     stylesheet, where the fleet cursor reads it. */
  .wave-seek {
    cursor: pointer;
  }
</style>
