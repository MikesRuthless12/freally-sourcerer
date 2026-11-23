// Build 10 (TASK-056): the thumbnails the system draws for the results' tiles (View › Extra Large,
// Large and Medium Thumbnails). Each file is asked for once per size; the answer (a picture, or
// none, when the tile shows its type's icon) is kept for the few hundred read most recently,
// since one Extra Large thumbnail can weigh a hundred kilobytes.

import * as files from "../ipc/files";

/** How many answers are kept: well past a screen of Medium tiles, light enough at Extra Large. */
export const THUMBS_KEPT = 400;

class ThumbStore {
  private kept = new Map<string, string | null>();
  private asking = new Set<string>();
  // Bumped when an answer arrives, so a tile reading `get` in a `$derived` draws it.
  tick = $state(0);

  /** The thumbnail for `path` at `size`, or null: none yet (asked now), or none at all. */
  get(path: string, size: number): string | null {
    void this.tick;
    const key = `${size}|${path}`;
    if (this.kept.has(key)) {
      // Read again: kept as the newest, so what goes first is what no tile has read for longest
      // (every tile stays drawn; letting one on screen go would ask for it again at every answer).
      const url = this.kept.get(key) ?? null;
      this.kept.delete(key);
      this.kept.set(key, url);
      return url;
    }
    if (!this.asking.has(key)) {
      this.asking.add(key);
      files
        .thumbnail(path, size)
        .catch(() => null)
        .then((url) => {
          this.asking.delete(key);
          this.kept.set(key, url);
          for (const oldest of this.kept.keys()) {
            if (this.kept.size <= THUMBS_KEPT) break;
            this.kept.delete(oldest);
          }
          this.tick += 1;
        });
    }
    return null;
  }
}

export const thumbStore = new ThumbStore();
