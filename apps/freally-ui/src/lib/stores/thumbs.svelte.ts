// Build 10 (TASK-056): the thumbnails the system draws for the results' tiles (View › Extra Large,
// Large and Medium Thumbnails). Each file is asked for once per size; the answer (a picture, or
// none, when the tile shows its type's icon) is kept for the few hundred read most recently,
// since one Extra Large thumbnail can weigh a hundred kilobytes.

import { SvelteMap } from "svelte/reactivity";
import * as files from "../ipc/files";

/** How many answers are kept: well past a screen of Medium tiles, light enough at Extra Large. */
export const THUMBS_KEPT = 400;

class ThumbStore {
  // Reactive per key: an answer redraws the tile that asked, not every tile.
  private kept = new SvelteMap<string, string | null>();
  /** The answers in the order last read, oldest first. Plain, so a read reorders it without
   *  redrawing anything: what goes first is what no tile has read for longest. */
  private recent = new Map<string, true>();
  private asking = new Set<string>();
  /** The pictures tiles near the screen are showing, and how many tiles show each. */
  private held = new Map<string, number>();

  /**
   * A tile near the screen shows `path` at `size`: its answer is kept while it does. Returns the
   * release. With more tiles near the screen than the store keeps, every answer evicted a picture
   * a tile was still showing; that tile asked for it again, its answer evicted another, and the
   * asking never stopped (Gemini's review, B-38).
   */
  hold(path: string, size: number): () => void {
    const key = `${size}|${path}`;
    this.held.set(key, (this.held.get(key) ?? 0) + 1);
    return () => {
      const left = (this.held.get(key) ?? 1) - 1;
      if (left > 0) this.held.set(key, left);
      else this.held.delete(key);
    };
  }

  /** The thumbnail for `path` at `size`, or null: none yet (asked now), or none at all. */
  get(path: string, size: number): string | null {
    const key = `${size}|${path}`;
    if (this.kept.has(key)) {
      this.recent.delete(key);
      this.recent.set(key, true);
      return this.kept.get(key) ?? null;
    }
    if (!this.asking.has(key)) {
      this.asking.add(key);
      files
        .thumbnail(path, size)
        .catch(() => null)
        .then((url) => {
          this.asking.delete(key);
          this.kept.set(key, url);
          this.recent.set(key, true);
          this.evict();
        });
    }
    return null;
  }

  /** Down to the count kept, the least recently read first, never a picture a tile near the
   *  screen holds. */
  private evict() {
    for (const key of this.recent.keys()) {
      if (this.kept.size <= THUMBS_KEPT) break;
      if (this.held.has(key)) continue;
      this.kept.delete(key);
      this.recent.delete(key);
    }
  }
}

export const thumbStore = new ThumbStore();
