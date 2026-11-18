// ⛔ THE HOVER PREVIEW (the owner, 2026-11-17): *"when hovering over a file's name for more than 3
// seconds, can you open a square prevoiewer to the right of the mouse that previews the text,
// image, video, whatever it is if it is previewable"*.
//
// The pointer resting on a result's name for `HOVER_PEEK_MS` opens a square beside it, to the
// right of the pointer (to its left where the window ends), showing the file as the preview pane
// would. It stays while the pointer is on the name or in the square itself (so a video can be
// played), and goes when the pointer leaves both, after a moment to cross the gap between them.
// A press, a key or the wheel anywhere else closes it at once (`HoverPeek.svelte`).

/** How long the pointer rests on a name before the square opens, ms. */
export const HOVER_PEEK_MS = 3000;

/** The square's side, CSS px, when the window has room for it: big enough to read the words and to
 *  watch a picture, a video or a GIF play (the owner, 2026-11-18: *"twice the size"*). */
export const PEEK_SIDE = 640;

/** Between the pointer and the square, and between the square and the window's edges, CSS px. */
export const PEEK_GAP = 16;
export const PEEK_MARGIN = 8;

/** The time the pointer has to cross from the name into the square, ms. */
export const PEEK_GRACE_MS = 250;

export interface Point {
  x: number;
  y: number;
}

/** The file a name stands for. */
export interface PeekTarget {
  path: string;
  name: string;
  ext: string;
}

/**
 * Where the square goes for a pointer at `pointer` in a window of `view`: its side, and its top
 * left corner. To the right of the pointer, or to its left when the right has no room; level with
 * the pointer, and never past an edge. A window too small for the full square gets a smaller one.
 */
export function placeBeside(
  pointer: Point,
  // `top`: where the page below the title bar the app draws begins (found 2026-11-18: the square
  // near the top slid under the bar, its name hidden).
  view: { width: number; height: number; top?: number },
  side = PEEK_SIDE
): { side: number; left: number; top: number } {
  const ceiling = (view.top ?? 0) + PEEK_MARGIN;
  const s = Math.max(0, Math.min(side, view.width - 2 * PEEK_MARGIN, view.height - ceiling - PEEK_MARGIN));
  const right = pointer.x + PEEK_GAP;
  const left = right + s <= view.width - PEEK_MARGIN ? right : Math.max(PEEK_MARGIN, pointer.x - PEEK_GAP - s);
  const top = Math.min(Math.max(ceiling, pointer.y - s / 2), view.height - PEEK_MARGIN - s);
  return { side: s, left, top };
}

class HoverPeekStore {
  /** The file the square shows, once it is open. */
  target = $state<PeekTarget | null>(null);
  /** Where the pointer was when it opened. */
  at = $state<Point | null>(null);

  private waiting: PeekTarget | null = null;
  private last: Point = { x: 0, y: 0 };
  private timer: ReturnType<typeof setTimeout> | undefined;
  private closing: ReturnType<typeof setTimeout> | undefined;

  /**
   * The pointer is on `target`'s name, at (`x`, `y`). The first time, the wait starts; moving on
   * the same name only says where the pointer is now. Another name starts its own wait.
   */
  rest(target: PeekTarget, x: number, y: number): void {
    clearTimeout(this.closing);
    this.last = { x, y };
    if (this.target?.path === target.path || this.waiting?.path === target.path) return;
    this.close();
    this.waiting = target;
    this.timer = setTimeout(() => {
      this.target = this.waiting;
      this.at = this.last;
      this.waiting = null;
    }, HOVER_PEEK_MS);
  }

  /** The pointer left the name, or the square: it closes unless the pointer reaches the other. */
  leave(): void {
    clearTimeout(this.timer);
    this.waiting = null;
    clearTimeout(this.closing);
    this.closing = setTimeout(() => this.close(), PEEK_GRACE_MS);
  }

  /** The pointer reached the square: it stays. */
  keep(): void {
    clearTimeout(this.closing);
  }

  /** Closed now, and any wait forgotten. */
  close(): void {
    clearTimeout(this.timer);
    clearTimeout(this.closing);
    this.waiting = null;
    this.target = null;
    this.at = null;
  }
}

export const hoverPeekStore = new HoverPeekStore();
