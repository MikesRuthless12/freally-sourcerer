// Build 10 (TASK-056): View › Extra Large, Large and Medium Thumbnails draw the results as tiles,
// their pictures sized as Explorer sizes its icons; View › Details draws them as rows.

import type { ThumbSize } from "./ipc/types";

/** A tile's picture, in px, for each Thumbnails size. */
export const TILE_PX = { xl: 256, l: 96, m: 48 } as const satisfies Record<Exclude<ThumbSize, "details">, number>;

/** The picture's size for the view chosen, or null when the results are rows (Details). */
export function tilePx(view: ThumbSize): number | null {
  return view === "details" ? null : TILE_PX[view];
}
