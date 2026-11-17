// THE FLEET DISPLAY — the statistics popover's bars, on the plot kit.
//
// How many files of each kind, of each extension, in each bucket of a
// property: counts, drawn as lying bars. Before this they were flat blocks
// 8 px tall in one colour, their counts in the text face. On the pen each
// is an unlit track with a lit run over it, sunk in a glass screen, its
// label and its exact count beside it in the mono face.
//
// What is pinned: a bar is as long as its count's share of the longest
// (the kit's own geometry), a count of nothing has no run, the exact figure
// stays beside every bar, a long label is shortened and never lost, nothing
// is drawn for no rows, and no colour is written out.

import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/svelte";

import BarsScreen, { BARS_FALLBACK_WIDTH } from "../../src/components/plot/BarsScreen.svelte";
import { barsAcross, barsAcrossHeight } from "../../src/plot-kit/core/plot.js";

const KINDS = [
  { label: "image", value: 18_422, figure: "18,422 · 57 GB" },
  { label: "document", value: 11_903, figure: "11,903 · 9.2 GB" },
  { label: "audio", value: 7_310, figure: "7,310 · 54 GB" },
  { label: "archive", value: 1_188, figure: "1,188 · 7.4 GB" }
];

const draw = (rows: typeof KINDS, title = "By kind") => render(BarsScreen, { props: { title, rows } });
const num = (el: Element, name: string) => Number(el.getAttribute(name));

afterEach(cleanup);

describe("the statistics popover's bars", () => {
  it("draws each count as a lit run over its track, as long as its share of the longest", () => {
    const { container } = draw(KINDS);
    expect(container.querySelector("figure.plot-screen")).not.toBeNull();
    expect(container.querySelector(".plot-title")?.textContent?.trim()).toBe("By kind");

    const tracks = [...container.querySelectorAll("rect.plot-track")];
    const runs = [...container.querySelectorAll("rect.plot-run")];
    expect(tracks).toHaveLength(KINDS.length);
    expect(runs).toHaveLength(KINDS.length);

    // The kit's own geometry, from the same counts and the room the picture gives the bars.
    const x0 = num(tracks[0]!, "x");
    const room = num(tracks[0]!, "width");
    const bars = barsAcross(KINDS.map((k) => k.value), x0, room, num(tracks[0]!, "y"), 18_422, num(tracks[0]!, "height"), num(tracks[1]!, "y") - num(tracks[0]!, "y") - num(tracks[0]!, "height"));
    runs.forEach((run, at) => {
      expect(num(run, "x")).toBe(bars[at]!.x);
      expect(num(run, "y")).toBe(bars[at]!.y);
      // Never shorter than it is tall: a small count is still a lit dot.
      expect(num(run, "width")).toBeCloseTo(Math.max(bars[at]!.height, bars[at]!.width), 6);
    });
    // The longest fills its track; the rest are shorter, in the order of their counts.
    expect(num(runs[0]!, "width")).toBeCloseTo(room, 6);
    const widths = runs.map((run) => num(run, "width"));
    expect([...widths].sort((a, b) => b - a)).toEqual(widths);

    // Tall enough for every row, and no taller than the kit says.
    const [, , width, height] = container.querySelector("svg.plot")!.getAttribute("viewBox")!.split(" ").map(Number);
    expect(width).toBe(BARS_FALLBACK_WIDTH);
    expect(height).toBeGreaterThanOrEqual(barsAcrossHeight(KINDS.length, num(tracks[0]!, "height"), 10));
  });

  it("keeps each bar's label and its exact figure beside it, in the mono face", () => {
    const { container } = draw(KINDS);
    const words = [...container.querySelectorAll("text.plot-grid-text")].map((el) => el.textContent);
    for (const kind of KINDS) {
      expect(words).toContain(kind.label);
      expect(words).toContain(kind.figure);
    }
    // And for a reader who cannot see the picture (the kit's plot is hidden
    // from one): the screen named, and the same counts as a list, each row
    // said whole.
    expect(container.querySelector("figure.plot-screen")!.getAttribute("aria-label")).toBe("By kind");
    expect(container.querySelector("svg.plot")!.getAttribute("aria-hidden")).toBe("true");
    const rows = [...container.querySelectorAll("ul.sr-only li")].map((row) => row.textContent);
    expect(rows).toEqual(KINDS.map((k) => `${k.label}: ${k.figure}`));
  });

  it("draws no run for a count of nothing: only what the data says", () => {
    const { container } = draw([
      { label: "landscape", value: 3, figure: "3" },
      { label: "square", value: 0, figure: "0" }
    ]);
    expect(container.querySelectorAll("rect.plot-track")).toHaveLength(2);
    expect(container.querySelectorAll("rect.plot-run")).toHaveLength(1);
  });

  it("shortens a label too long for its place, and never loses it", () => {
    const long = "application/vnd.openxmlformats-officedocument";
    const { container } = draw([
      { label: long, value: 4, figure: "4" },
      { label: "pdf", value: 2, figure: "2" }
    ]);
    const labels = [...container.querySelectorAll("text.plot-grid-text")];
    const cut = labels.find((el) => el.textContent?.includes("…"))!;
    expect(cut).toBeDefined();
    // What is written on the picture: the text itself, not its title's.
    const written = [...cut.childNodes]
      .filter((node) => node.nodeType === Node.TEXT_NODE)
      .map((node) => node.textContent)
      .join("");
    expect(written.endsWith("…")).toBe(true);
    expect(written.length).toBeLessThan(long.length);
    expect(long.startsWith(written.replace("…", ""))).toBe(true);
    // The whole label is there for a pointer and for a screen reader.
    expect(cut.querySelector("title")?.textContent).toBe(long);
    expect(container.querySelector("ul.sr-only li")?.textContent).toBe(`${long}: 4`);
  });

  it("draws nothing at all for no rows", () => {
    const { container } = draw([]);
    expect(container.querySelector(".plot-screen")).toBeNull();
    expect(container.querySelector("svg")).toBeNull();
  });

  it("is made of the kit's own pieces, and writes no colour of its own", () => {
    const source = readFileSync("src/components/plot/BarsScreen.svelte", "utf8");
    for (const piece of ["Screen", "Plot", "BarsAcross"]) expect(source, piece).toMatch(new RegExp(`<${piece}[\\s>]`));
    expect(source).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(source).not.toMatch(/\b(rgb|rgba|hsl|hsla|oklch)\(/);
    expect(source).not.toMatch(/cursor\s*:/);
    expect(source).not.toMatch(/aria-pressed/);
  });
});
