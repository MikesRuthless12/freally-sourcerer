// THE FLEET DISPLAY — the audio preview's waveform, on the plot kit.
//
// The owner, 2026-11-16: every drawing an app makes from data is drawn with
// one pen (shapes filled with light, lit crisp lines, a calibrated grid, a
// glass screen, nothing drawn before the data arrives), and a waveform is
// drawn in depth: "the waveforms need to look ultra-realistic too though not
// just filled in lines". The pen is the kit's (`src/plot-kit/`, synced, never
// edited), its Svelte pieces included; this pins what Sourcerer draws with
// them:
//
//   * nothing before the peaks arrive: the screen says it is waiting;
//   * three layers from what the analysis measured (each slice's highest and
//     lowest sample and its loudness), the rest matte and the played part lit;
//   * ⛔ the whole track, first slice to last, at any width. Before this the
//     800 peaks were 800 bars at least 1 px wide with a 1 px gap: 1,599 px in
//     a 334 px box, which cut the picture off after the track's first fifth
//     while the played part and a press to seek measured the whole box;
//   * the played part ends exactly where the playhead stands, on a whole
//     pixel, and is drawn again only when the playhead crosses one;
//   * a press seeks to that share of the track;
//   * an old analysis (peaks alone) is drawn the same both ways, with no
//     loudness nobody measured;
//   * every fill names an ink this plot defines, and no colour is written out.

import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";

import WaveScreen, { PLOT_FALLBACK_WIDTH } from "../../src/components/plot/WaveScreen.svelte";
import { clockText, waveLayers } from "../../src/plot-kit/core/plot.js";
import type { Waveform } from "../../src/lib/ipc/media";

const SLICES = 800;
const SVG = "http://www.w3.org/2000/svg";
/** A track-shaped envelope: a band that is not the same above and below, and a loudness inside it. */
function measured(): Waveform {
  const highs: number[] = [];
  const lows: number[] = [];
  const body: number[] = [];
  for (let i = 0; i < SLICES; i++) {
    const level = 0.2 + 0.7 * Math.abs(Math.sin(i / 37));
    highs.push(level);
    lows.push(-level * 0.8);
    body.push(level * 0.5);
  }
  return {
    peaks: highs.slice(),
    highs,
    lows,
    body,
    duration_ms: 213_000,
    codec: "flac",
    sample_rate: 44_100,
    channels: 2,
    lufs_integrated: -14.2
  };
}

const W = PLOT_FALLBACK_WIDTH;
const draw = (props: Record<string, unknown>) =>
  render(WaveScreen, { props: { name: "take 3.flac", position: 0, duration: 213, onSeek: () => {}, ...props } });
/** Every x a path's data visits. */
const xsOf = (d: string) => [...d.matchAll(/[ML](-?[\d.]+) /g)].map(([, x]) => Number(x));
/** A layer's path data: the path itself, not the group that wears the same `data-part`. */
const layerOf = (root: Element, layer: string, part: string) =>
  root.querySelector(`path.plot-wave-${layer}[data-part='${part}']`);

afterEach(cleanup);

describe("the audio preview's waveform", () => {
  it("says it is waiting, and draws nothing, before the peaks arrive", () => {
    const { container } = draw({ waveform: undefined });
    const screen = container.querySelector("figure.plot-screen");
    expect(screen).not.toBeNull();
    expect(screen!.getAttribute("aria-label")).toBe("take 3.flac");
    expect(container.querySelector(".plot-waiting")?.textContent).toBe("Loading…");
    expect(container.querySelectorAll("path")).toHaveLength(0);
    expect(container.querySelector(".plot-playhead")).toBeNull();
    // No figure is shown for a measurement that has not been made.
    expect(container.querySelectorAll(".plot-readout")).toHaveLength(0);
  });

  it("draws three layers from what was measured: the rest matte, the played part lit", () => {
    const wave = measured();
    const { container } = draw({ waveform: wave, position: 81 });
    const svg = container.querySelector("svg.plot")!;
    const [, , width, height] = svg.getAttribute("viewBox")!.split(" ").map(Number);
    expect(width).toBe(W);

    // The kit's own geometry, from the same figures.
    const mid = Number(container.querySelector(".plot-centre")!.getAttribute("y1"));
    const layers = waveLayers(wave.highs!, wave.lows!, 0, W, mid, mid - 4, { body: wave.body });
    expect(layerOf(container, "peak", "rest")!.getAttribute("d")).toBe(layers.peak);
    expect(layerOf(container, "body", "rest")!.getAttribute("d")).toBe(layers.body);
    const edges = [...container.querySelectorAll("path.plot-wave-edge[data-part='rest']")].map((e) =>
      e.getAttribute("d")
    );
    expect(edges).toEqual([layers.top, layers.foot]);

    // The played part: the same three layers again, lit.
    for (const layer of ["peak", "body"]) expect(layerOf(container, layer, "played")).not.toBeNull();
    expect(container.querySelectorAll("path.plot-wave-edge[data-part='played']")).toHaveLength(2);
    expect(height).toBeGreaterThan(mid * 2 - 8);
  });

  it("runs from the track's first slice to its last, whatever the width", () => {
    const { container } = draw({ waveform: measured() });
    const xs = xsOf(layerOf(container, "peak", "rest")!.getAttribute("d")!);
    expect(Math.min(...xs)).toBe(0);
    expect(Math.max(...xs)).toBe(W);
    // Every slice is in the picture: none was left outside the box.
    expect(new Set(xs).size).toBe(SLICES);
  });

  it("ends the played part exactly where the playhead stands, on a whole pixel", () => {
    const { container } = draw({ waveform: measured(), position: 81, duration: 213 });
    const playhead = container.querySelector(".plot-playhead")!;
    const at = Number(playhead.getAttribute("x1"));
    // The playhead's true place is 121.69 px: it stands on the pixel nearest it.
    expect(at).toBe(Math.round((81 / 213) * W));
    expect(Number(playhead.getAttribute("x2"))).toBe(at);
    const xs = xsOf(layerOf(container, "peak", "played")!.getAttribute("d")!);
    expect(Math.min(...xs)).toBe(0);
    expect(Math.max(...xs)).toBeCloseTo(at, 1);
  });

  it("draws the played part again only when the playhead crosses a pixel", async () => {
    // A 213 s track in 320 px: a pixel is two thirds of a second. A sixtieth
    // of a second on, the picture is the same picture.
    const view = draw({ waveform: measured(), position: 81, duration: 213 });
    const before = layerOf(view.container, "peak", "played")!.getAttribute("d");
    await view.rerender({ name: "take 3.flac", waveform: measured(), position: 81 + 1 / 60, duration: 213, onSeek: () => {} });
    expect(layerOf(view.container, "peak", "played")!.getAttribute("d")).toBe(before);
    await view.rerender({ name: "take 3.flac", waveform: measured(), position: 83, duration: 213, onSeek: () => {} });
    expect(layerOf(view.container, "peak", "played")!.getAttribute("d")).not.toBe(before);
  });

  it("draws no played part before the track's length is known", () => {
    const { container } = draw({ waveform: measured(), position: 0, duration: 0 });
    expect(layerOf(container, "peak", "played")).toBeNull();
    expect(layerOf(container, "peak", "rest")).not.toBeNull();
    expect(Number(container.querySelector(".plot-playhead")!.getAttribute("x1"))).toBe(0);
  });

  it("seeks to the share of the track a press lands on", async () => {
    const onSeek = vi.fn();
    const { container } = draw({ waveform: measured(), duration: 200, onSeek });
    const svg = container.querySelector("svg.plot") as SVGSVGElement;
    // The plot's box on screen: 8 px of the kit's padding each side of a 400 px picture.
    svg.getBoundingClientRect = () => ({ left: 100, width: 416, top: 0, height: 96 }) as DOMRect;
    vi.spyOn(window, "getComputedStyle").mockReturnValue({ paddingLeft: "8px", paddingRight: "8px" } as CSSStyleDeclaration);
    const frame = container.querySelector(".wave-frame")!;
    await fireEvent.click(frame, { clientX: 100 + 8 + 100 });
    expect(onSeek).toHaveBeenLastCalledWith(50);
    // A press outside the picture is held to its ends.
    await fireEvent.click(frame, { clientX: 0 });
    expect(onSeek).toHaveBeenLastCalledWith(0);
    await fireEvent.click(frame, { clientX: 9_999 });
    expect(onSeek).toHaveBeenLastCalledWith(200);
    vi.restoreAllMocks();
  });

  it("does not seek in a picture that is still waiting", async () => {
    const onSeek = vi.fn();
    const { container } = draw({ waveform: undefined, duration: 200, onSeek });
    await fireEvent.click(container.querySelector(".wave-frame")!, { clientX: 150 });
    expect(onSeek).not.toHaveBeenCalled();
  });

  it("draws an old analysis (peaks alone) the same both ways, with no loudness nobody measured", () => {
    const wave = measured();
    const old: Waveform = { ...wave, highs: undefined, lows: undefined, body: undefined };
    const { container } = draw({ waveform: old, position: 81 });
    const mid = Number(container.querySelector(".plot-centre")!.getAttribute("y1"));
    const layers = waveLayers(old.peaks, null, 0, W, mid, mid - 4, { body: null });
    expect(layerOf(container, "peak", "rest")!.getAttribute("d")).toBe(layers.peak);
    expect(container.querySelectorAll(".plot-wave-body")).toHaveLength(0);
  });

  it("fills every shape from an ink this plot defines", () => {
    // ⚠ By tag name, not by selector: jsdom's selector engine folds a type
    // selector's case, and `linearGradient` is spelled with a capital.
    const inksOf = (root: Element) =>
      [...root.querySelectorAll("defs > *")].filter((el) => el.tagName === "linearGradient").map((g) => g.id);
    const { container } = draw({ waveform: measured(), position: 81 });
    const defined = new Set(inksOf(container));
    expect(defined.size).toBeGreaterThan(0);
    const fills = [...container.querySelectorAll("[fill]")]
      .map((el) => el.getAttribute("fill")!)
      .filter((fill) => fill.startsWith("url("));
    expect(fills.length).toBeGreaterThan(0);
    for (const fill of fills) expect(defined.has(/url\(#(.+)\)/.exec(fill)![1]!), fill).toBe(true);
    // Two screens on one page never share an ink's id.
    const other = inksOf(draw({ waveform: measured() }).container);
    expect(other.length).toBe(defined.size);
    for (const id of other) expect(defined.has(id), id).toBe(false);
  });

  it("rules the track in minutes and seconds, its figures in the mono face", () => {
    const { container } = draw({ waveform: measured(), duration: 213 });
    const words = [...container.querySelectorAll("text.plot-ruler-text")].map((el) => el.textContent);
    expect(words).toEqual(["0:00", "1:00", "2:00", "3:00"]);
    expect(words).toEqual([0, 60, 120, 180].map((s) => clockText(s)));
    expect(container.querySelectorAll(".plot-ruler-tick").length).toBeGreaterThanOrEqual(words.length);
    expect(container.querySelector(".plot-ruler-base")).not.toBeNull();
    // An upright stands behind the wave at each mark.
    expect(container.querySelectorAll(".plot-grid[data-axis='across'] line")).toHaveLength(words.length);
  });

  it("says what the file is on the screen's head, and the three figures measured", () => {
    const { container } = draw({ waveform: measured() });
    // The kit's tight head (each figure as wide as its own digits) keeps
    // three figures on one line in the narrow preview pane.
    const screen = container.querySelector("figure.plot-screen")!;
    expect(screen.getAttribute("data-fit")).toBe("tight");
    expect(container.querySelector(".plot-title")?.textContent?.trim()).toBe("flac");
    expect(container.querySelector("text.plot-corner-text")).toBeNull();
    const readouts = [...container.querySelectorAll(".plot-readout")].map(
      (r) => `${r.querySelector("dt")!.textContent}=${r.querySelector("dd")!.textContent}`
    );
    expect(readouts).toEqual(["kHz=44.1", "ch=2", "LUFS=−14.2"]);
    // A clip too short to have a loudness shows no figure for it.
    cleanup();
    const quiet = draw({ waveform: { ...measured(), lufs_integrated: null } }).container;
    expect([...quiet.querySelectorAll(".plot-readout dt")].map((d) => d.textContent)).toEqual(["kHz", "ch"]);
    // A rate is said in kilohertz, with the places it has.
    cleanup();
    const rates = [48_000, 22_050, 96_000].map(
      (sample_rate) =>
        draw({ waveform: { ...measured(), sample_rate } }).container.querySelector(".plot-readout dd")!.textContent
    );
    expect(rates).toEqual(["48", "22.05", "96"]);
  });

  it("is made of the kit's own pieces, and writes no colour of its own", () => {
    const source = readFileSync("src/components/plot/WaveScreen.svelte", "utf8");
    // The played share on whole pixels is the kit's rule, not one of its own.
    expect(source).toMatch(/\bonPixels\(/);
    expect(source).not.toMatch(/\* width\) \/ width/);
    // The pen is the kit's: its screen, its plot, its wave, its ruler.
    for (const piece of ["Screen", "Plot", "Inks", "Wave", "Ruler", "Uprights", "Waiting"])
      expect(source, piece).toMatch(new RegExp(`<${piece}[\\s>]`));
    expect(source).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(source).not.toMatch(/\b(rgb|rgba|hsl|hsla|oklch)\(/);
    // The display sets no cursor in a script, and styles no toggle.
    expect(source).not.toMatch(/style\.cursor/);
    expect(source).not.toMatch(/aria-pressed/);
  });
});
