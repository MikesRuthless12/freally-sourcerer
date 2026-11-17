// THE FLEET DISPLAY: a plot's screen follows the width it is given (found
// 2026-11-17 by the app leg). Measured inside the observer's own callback, the
// new width resized the picture, which resized the frame in the same frame,
// and the browser reported "ResizeObserver loop completed with undelivered
// notifications" each time the statistics popover opened. Pinned here: the
// width is measured on the next frame, never inside the callback, and a width
// that has not changed is not set again.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { followWidth } from "../../src/components/plot/measure";

let observed: (() => void) | null = null;
let frames: Array<() => void> = [];

beforeEach(() => {
  observed = null;
  frames = [];
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(callback: () => void) {
        observed = callback;
      }
      observe() {}
      disconnect() {
        observed = null;
      }
    }
  );
  vi.stubGlobal("requestAnimationFrame", (fn: () => void) => frames.push(fn));
  vi.stubGlobal("cancelAnimationFrame", (id: number) => {
    if (id > 0) frames[id - 1] = () => {};
  });
});

afterEach(() => vi.unstubAllGlobals());

/** A frame holding an SVG `width` pixels wide, without padding. */
function frameOf(width: () => number): HTMLDivElement {
  const frame = document.createElement("div");
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.getBoundingClientRect = () => ({ left: 0, width: width() }) as DOMRect;
  frame.appendChild(svg);
  return frame;
}

describe("followWidth", () => {
  it("measures on the next frame, never inside the observer's callback", () => {
    const set = vi.fn();
    followWidth(frameOf(() => 412.4), set);
    observed!();
    expect(set).not.toHaveBeenCalled();
    frames.forEach((run) => run());
    expect(set).toHaveBeenCalledWith(412);
  });

  it("does not set a width again that has not changed", () => {
    let width = 300;
    const set = vi.fn();
    followWidth(frameOf(() => width), set);
    observed!();
    frames.splice(0).forEach((run) => run());
    observed!();
    frames.splice(0).forEach((run) => run());
    expect(set).toHaveBeenCalledTimes(1);
    width = 360;
    observed!();
    frames.splice(0).forEach((run) => run());
    expect(set).toHaveBeenLastCalledWith(360);
  });

  it("stops when it is let go", () => {
    const set = vi.fn();
    const stop = followWidth(frameOf(() => 200), set);
    observed!();
    stop();
    frames.forEach((run) => run());
    expect(set).not.toHaveBeenCalled();
  });
});
