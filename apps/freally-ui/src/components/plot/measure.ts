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
