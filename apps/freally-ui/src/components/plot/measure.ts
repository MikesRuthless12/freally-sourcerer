// THE FLEET DISPLAY — where a kit plot's picture is on screen.
//
// The plot kit pads its plot (`.plot`), so the picture is the SVG's content
// box, not its border box: a screen draws one unit a pixel across that box,
// and a press is measured from its edge.

/** The picture's own box inside `frame`: its left edge and its width, in screen pixels. */
export function plotBox(frame: Element | null): { left: number; width: number } | null {
  const svg = frame?.querySelector("svg");
  if (!svg) return null;
  const box = svg.getBoundingClientRect();
  const style = getComputedStyle(svg);
  const left = parseFloat(style.paddingLeft) || 0;
  const right = parseFloat(style.paddingRight) || 0;
  return { left: box.left + left, width: box.width - left - right };
}

/**
 * Follows the picture's width as the screen gives it, in whole pixels.
 *
 * Measured on the next frame, never inside the observer's own callback: a
 * width set there resizes the picture, which resizes the frame within the
 * same frame, and the browser reports "ResizeObserver loop completed with
 * undelivered notifications" (found 2026-11-17 by the app leg, each time the
 * statistics popover opened). A width that has not changed is not set again,
 * so the picture and its frame settle at once.
 */
export function followWidth(frame: Element, set: (width: number) => void): () => void {
  if (typeof ResizeObserver === "undefined") return () => {};
  let last = -1;
  let pending = 0;
  const seen = new ResizeObserver(() => {
    cancelAnimationFrame(pending);
    pending = requestAnimationFrame(() => {
      const width = Math.round(plotBox(frame)?.width ?? 0);
      if (width === last) return;
      last = width;
      set(width);
    });
  });
  seen.observe(frame);
  return () => {
    cancelAnimationFrame(pending);
    seen.disconnect();
  };
}
