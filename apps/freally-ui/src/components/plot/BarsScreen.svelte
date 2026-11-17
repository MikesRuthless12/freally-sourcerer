<script module lang="ts">
  /** The picture's width before the screen has been measured (and where it never is: a unit test). */
  export const BARS_FALLBACK_WIDTH = 320;
</script>

<script lang="ts">
  // THE FLEET DISPLAY — counts as lying bars, on the Freally plot kit
  // (`src/plot-kit/`: synced from `Freally Bugs/plot-kit`, never edited).
  //
  // The screen, the plot and the bars (an unlit track with a lit run over
  // it, as long as the count's share of the longest) are the kit's own
  // Svelte pieces. What the kit has no piece for is this app's: each bar's
  // label before it and its exact figure after it, written in the pen's
  // mono face. The bar is for the eye; the figure is the count.
  //
  // ⛔ Only what the data says: a count of nothing has no run, and no rows
  // at all draw nothing at all.

  import { BarsAcross, Plot, Screen, barsAcrossHeight } from "../../plot-kit/svelte";
  import { plotBox } from "./measure";

  interface Row {
    label: string;
    /** What the bar is as long as. */
    value: number;
    /** The exact figure, as the app says it. */
    figure: string;
  }
  interface Props {
    title: string;
    rows: Row[];
  }
  let { title, rows }: Props = $props();

  // The picture, in its own pixels.
  const ROW = 12;
  const GAP = 10;
  const PAD = 6;
  // ⚠ Room under the last row: the screen's glass gathers a shade at its
  // foot, and the last count is a figure to read, not to dim.
  const FOOT_ROOM = 10;
  /** A character of the mono face at the size the pen writes figures in. */
  const CHAR = 7.3;
  /** The most room a label is given before it is shortened. */
  const MOST_LABEL = 14;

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
  const width = $derived(measured > 0 ? Math.round(measured) : BARS_FALLBACK_WIDTH);

  /** A label in the room it has: shortened with an ellipsis, the whole kept in its title. */
  const fitted = (label: string) =>
    label.length > MOST_LABEL ? `${label.slice(0, MOST_LABEL - 1)}…` : label;

  // The labels' gutter and the figures' column are as wide as their longest
  // word; the bars take the room between.
  const gutter = $derived(
    Math.ceil(Math.max(...rows.map((row) => fitted(row.label).length), 3) * CHAR) + 12
  );
  const figures = $derived(Math.ceil(Math.max(...rows.map((row) => row.figure.length), 1) * CHAR) + 10);
  const room = $derived(Math.max(24, width - gutter - figures));
  const most = $derived(Math.max(...rows.map((row) => row.value), 0));
  const height = $derived(barsAcrossHeight(rows.length, ROW, GAP) + PAD * 2 + FOOT_ROOM);
  /** Where a row's words stand: on its bar's own line. */
  const wordsY = (at: number) => PAD + at * (ROW + GAP) + ROW - 2;
</script>

{#if rows.length > 0}
  <div bind:this={frame}>
    <Screen {title} label={title}>
      <Plot {width} {height}>
        <BarsAcross values={rows.map((row) => row.value)} x0={gutter} width={room} top={PAD} {most} row={ROW} gap={GAP} />
        <g class="bars-words">
          {#each rows as row, at (at)}
            <text x={gutter - 10} y={wordsY(at)} text-anchor="end" class="plot-grid-text"
              >{fitted(row.label)}{#if fitted(row.label) !== row.label}<title>{row.label}</title>{/if}</text
            >
            <text x={width} y={wordsY(at)} text-anchor="end" class="plot-grid-text">{row.figure}</text>
          {/each}
        </g>
      </Plot>
      <!-- The picture is the eye's; this is the same counts for a reader
           who cannot see it, each row said whole. -->
      <ul class="sr-only">
        {#each rows as row, at (at)}
          <li>{row.label}: {row.figure}</li>
        {/each}
      </ul>
    </Screen>
  </div>
{/if}