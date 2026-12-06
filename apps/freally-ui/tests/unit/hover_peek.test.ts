// ⛔ The hover preview (the owner, 2026-11-17): *"when hovering over a file's name for more than 3
// seconds, can you open a square prevoiewer to the right of the mouse that previews the text,
// image, video, whatever it is if it is previewable"*; and on 2026-11-18: 1.5 s on a file's entry,
// a sound or a video playing from the start with its sound, its waveform and timeline, nothing to
// press.
//
// Pinned here, each a way it goes wrong unseen:
//   * it opens at 1 s of rest on an entry (0.25 to 1.5 s in Options), not before, and never for a pointer that left;
//   * it is square, to the right of the pointer, to its left where the window ends, never past an edge;
//   * it stays while the pointer crosses into it, and goes when the pointer leaves both;
//   * it shows text, a picture, or a sound or video playing, and nothing at all for what can't be previewed;
//   * any cell of a result's entry starts it.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { flushSync } from "svelte";

import {
  HOVER_PEEK_MS,
  PEEK_DELAYS_MS,
  PEEK_GAP,
  PEEK_GRACE_MS,
  PEEK_MARGIN,
  PEEK_SIDE,
  hoverPeekStore,
  peekDelayMs,
  placeBeside
} from "../../src/lib/stores/hover_peek.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import type { PreviewPayload, QueryHit } from "../../src/lib/ipc/types";
import HoverPeek from "../../src/components/preview/HoverPeek.svelte";
import ResultRow from "../../src/components/results/ResultRow.svelte";

const notes = { path: "C:\\fx\\srcfx-notes-alpha.txt", name: "srcfx-notes-alpha.txt", ext: "txt" };
const photo = { path: "C:\\fx\\srcfx-wide-photo.png", name: "srcfx-wide-photo.png", ext: "png" };
const VIEW = { width: 1280, height: 800 };

describe("where the square goes", () => {
  it("to the right of the pointer, level with it", () => {
    const at = placeBeside({ x: 300, y: 400 }, VIEW);
    expect(at).toEqual({ side: PEEK_SIDE, left: 300 + PEEK_GAP, top: 400 - PEEK_SIDE / 2 });
  });

  it("to its left where the window ends on the right", () => {
    const at = placeBeside({ x: 1200, y: 400 }, VIEW);
    expect(at.left).toBe(1200 - PEEK_GAP - PEEK_SIDE);
    expect(at.left + at.side).toBeLessThan(1200);
  });

  it("never past the top or the bottom", () => {
    expect(placeBeside({ x: 300, y: 10 }, VIEW).top).toBe(PEEK_MARGIN);
    expect(placeBeside({ x: 300, y: 795 }, VIEW).top).toBe(800 - PEEK_MARGIN - PEEK_SIDE);
  });

  // The owner, 2026-11-18: *"it needs to be like twice the size for the preview because you need to
  // be able to read the text and actually see the image or video or gif playing in real-time"*.
  // "i think the default value should be in the middle with the ability to change it, like 1.00"
  it("opens after a second of rest unless Options says otherwise (the owner, 2026-11-18)", () => {
    expect(HOVER_PEEK_MS).toBe(1000);
  });

  // The owner, 2026-11-18: *"you should also be able to adjust the preview window time in settings
  // from 0.25 seconds to 1.5 seconds before the preview opens in 0.25 second intervals"*.
  it("the wait Options can set: a quarter second to a second and a half, in quarter seconds", () => {
    expect(PEEK_DELAYS_MS).toEqual([250, 500, 750, 1000, 1250, 1500]);
    expect(peekDelayMs(undefined)).toBe(1000);
    expect(peekDelayMs(100)).toBe(250);
    expect(peekDelayMs(9000)).toBe(1500);
    expect(peekDelayMs(600)).toBe(500);
    expect(peekDelayMs(700)).toBe(750);
  });

  it("twice the first square, 640 px, where the window has room", () => {
    expect(PEEK_SIDE).toBe(640);
    expect(placeBeside({ x: 300, y: 400 }, VIEW).side).toBe(640);
  });

  // Found 2026-11-18 in the app leg's photograph: the bar Sourcerer draws is part of the page, and
  // the square near the top slid under it, its name hidden. The square stays below the bar.
  it("never under the title bar the app draws", () => {
    const at = placeBeside({ x: 300, y: 60 }, { ...VIEW, top: 32 });
    expect(at.top).toBe(32 + PEEK_MARGIN);
    const short = placeBeside({ x: 300, y: 60 }, { width: 1280, height: 600, top: 32 });
    expect(short.side).toBe(600 - 32 - 2 * PEEK_MARGIN);
    expect(short.top + short.side).toBeLessThanOrEqual(600 - PEEK_MARGIN);
  });

  it("smaller in a window too small for the whole square, and still square", () => {
    const at = placeBeside({ x: 100, y: 100 }, { width: 900, height: 240 });
    expect(at.side).toBe(240 - 2 * PEEK_MARGIN);
    expect(at.top).toBe(PEEK_MARGIN);
  });
});

describe("when it opens and closes", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    hoverPeekStore.close();
  });
  afterEach(() => {
    hoverPeekStore.close();
    vi.useRealTimers();
  });

  it("after a second of rest on an entry, not before, where the pointer is then", () => {
    hoverPeekStore.rest(notes, 100, 100);
    hoverPeekStore.rest(notes, 140, 110);
    vi.advanceTimersByTime(HOVER_PEEK_MS - 1);
    expect(hoverPeekStore.target).toBeNull();
    vi.advanceTimersByTime(1);
    expect(hoverPeekStore.target?.path).toBe(notes.path);
    expect(hoverPeekStore.at).toEqual({ x: 140, y: 110 });
  });

  // The owner, 2026-11-18: *"there should also be a setting for show no preview, in case the end
  // users don't want it whatsoever"*.
  it("never, with Options' hover preview off", () => {
    const was = settingsStore.state.hover_preview;
    settingsStore.state.hover_preview = false;
    try {
      hoverPeekStore.rest(notes, 100, 100);
      vi.advanceTimersByTime(HOVER_PEEK_MS * 3);
      expect(hoverPeekStore.target).toBeNull();
    } finally {
      settingsStore.state.hover_preview = was;
    }
  });

  it("after the wait Options sets, when it sets one", () => {
    const was = settingsStore.state.hover_preview_delay_ms;
    settingsStore.state.hover_preview_delay_ms = 500;
    try {
      hoverPeekStore.rest(notes, 100, 100);
      vi.advanceTimersByTime(499);
      expect(hoverPeekStore.target).toBeNull();
      vi.advanceTimersByTime(1);
      expect(hoverPeekStore.target?.path).toBe(notes.path);
    } finally {
      settingsStore.state.hover_preview_delay_ms = was;
    }
  });

  it("never, for a pointer that left the name first", () => {
    hoverPeekStore.rest(notes, 100, 100);
    vi.advanceTimersByTime(2000);
    hoverPeekStore.leave();
    vi.advanceTimersByTime(HOVER_PEEK_MS);
    expect(hoverPeekStore.target).toBeNull();
  });

  it("another entry starts its own wait", () => {
    hoverPeekStore.rest(notes, 100, 100);
    vi.advanceTimersByTime(HOVER_PEEK_MS - 500);
    hoverPeekStore.rest(photo, 100, 130);
    vi.advanceTimersByTime(HOVER_PEEK_MS - 500);
    expect(hoverPeekStore.target).toBeNull();
    vi.advanceTimersByTime(500);
    expect(hoverPeekStore.target?.path).toBe(photo.path);
  });

  it("stays while the pointer crosses into the square, and goes when it leaves both", () => {
    hoverPeekStore.rest(notes, 100, 100);
    vi.advanceTimersByTime(HOVER_PEEK_MS);
    hoverPeekStore.leave();
    vi.advanceTimersByTime(PEEK_GRACE_MS - 50);
    hoverPeekStore.keep();
    vi.advanceTimersByTime(PEEK_GRACE_MS * 4);
    expect(hoverPeekStore.target?.path).toBe(notes.path);
    hoverPeekStore.leave();
    vi.advanceTimersByTime(PEEK_GRACE_MS);
    expect(hoverPeekStore.target).toBeNull();
  });
});

describe("what it shows", () => {
  let answer: PreviewPayload;
  const calls: string[] = [];

  beforeEach(() => {
    calls.length = 0;
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      calls.push(cmd);
      if (cmd === "files_preview") return answer as T;
      if (cmd === "media_bytes") return new ArrayBuffer(4) as T;
      if (cmd === "media_waveform") throw new Error("no waveform here");
      return undefined as T;
    });
    hoverPeekStore.close();
  });
  afterEach(() => {
    hoverPeekStore.close();
    setIpcMock(null);
    cleanup();
  });

  async function openOn(target: typeof notes) {
    vi.useFakeTimers();
    hoverPeekStore.rest(target, 200, 300);
    vi.advanceTimersByTime(HOVER_PEEK_MS);
    vi.useRealTimers();
    flushSync();
    await new Promise((r) => setTimeout(r, 0));
    flushSync();
  }

  it("a text file's words, in a square to the right of the pointer", async () => {
    answer = { kind: "text", text: "alpha notes" };
    render(HoverPeek);
    await openOn(notes);
    const square = await screen.findByTestId("hover-peek");
    expect(square.textContent).toContain("alpha notes");
    expect(square.style.width).toBe(square.style.height);
    expect(Number.parseFloat(square.style.left)).toBeGreaterThan(200);
    // A result row is previewed as the search hit it is: the webview no
    // longer names it "chosen" first (S-13).
    expect(calls).toEqual(["files_preview"]);
  });

  // ⛔ Since 2026-12-05 a picture is drawn once onto a canvas, still, never as an image that could
  // animate (Apple's US 8,117,548, live until 2027-09-29; `hover_still.test.ts`). jsdom loads no
  // pictures, so the picture's own load and error are played by a stand-in.
  class StandInImage {
    static made: StandInImage[] = [];
    onload: (() => void) | null = null;
    onerror: (() => void) | null = null;
    naturalWidth = 1200;
    naturalHeight = 800;
    src = "";
    constructor() {
      StandInImage.made.push(this);
    }
  }
  const lastImage = () => StandInImage.made.at(-1)!;

  it("a picture, drawn still from what the preview gave", async () => {
    vi.stubGlobal("Image", StandInImage);
    answer = { kind: "image", data_url: "data:image/png;base64,AAAA" };
    render(HoverPeek);
    await openOn(photo);
    const square = await screen.findByTestId("hover-peek");
    await vi.waitFor(() => expect(lastImage().src).toBe("data:image/png;base64,AAAA"));
    expect(square.querySelector("img")).toBeNull();
    expect(square.querySelector('canvas[data-testid="peek-still"]')).not.toBeNull();
    vi.unstubAllGlobals();
  });

  // ⛔ Found by the owner, 2026-11-18, watching the app leg: a picture that will not draw (the leg's
  // header-only PNG; on a person's disk, a damaged one) showed the browser's broken picture and its
  // name. Unseen until it has drawn, and nothing at all if it never does.
  it("a picture is unseen until it has drawn", async () => {
    vi.stubGlobal("Image", StandInImage);
    answer = { kind: "image", data_url: "data:image/png;base64,AAAA" };
    render(HoverPeek);
    await openOn(photo);
    const square = await screen.findByTestId("hover-peek");
    expect(square.classList.contains("drawing"), "unseen while it draws").toBe(true);
    // jsdom draws nothing: the canvas's own drawing is the browser's.
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    await vi.waitFor(() => expect(lastImage().onload).not.toBeNull());
    lastImage().onload!();
    flushSync();
    expect(square.classList.contains("drawing"), "seen once drawn").toBe(false);
    vi.unstubAllGlobals();
  });

  it("a picture that will not draw opens nothing", async () => {
    vi.stubGlobal("Image", StandInImage);
    answer = { kind: "image", data_url: "data:image/png;base64,AAAA" };
    render(HoverPeek);
    await openOn(photo);
    await screen.findByTestId("hover-peek");
    await vi.waitFor(() => expect(lastImage().onerror).not.toBeNull());
    lastImage().onerror!();
    flushSync();
    expect(screen.queryByTestId("hover-peek")).toBeNull();
    vi.unstubAllGlobals();
  });

  it("a sound or a video gets the square's own player", async () => {
    render(HoverPeek);
    await openOn({ path: "C:\\fx\\srcfx-note-g.mp3", name: "srcfx-note-g.mp3", ext: "mp3" });
    const square = await screen.findByTestId("hover-peek");
    expect(square.querySelector(".peek-player")).not.toBeNull();
    expect(calls).not.toContain("files_preview");
  });

  // The owner, 2026-11-18: a sound or a video in the square *"should just start from the beginning
  // and play"*, *"with sound … unless you specifically ask it not to"*, with *"the waveform and the
  // timeline … but you should not be able to ffwd, rwd, or stop or pause"*, *"the time on the file
  // out of the total"*. ⛔ Since 2026-12-05 (his rule *Nothing of anyone else's*), until 2027-09-29
  // it starts when Play is pressed, never because the pointer rests (Apple's US 8,117,548); the
  // rest holds: from the start, with its sound, once, nothing else to press.
  const clip = { path: "C:\\fx\\srcfx-clip.mp4", name: "srcfx-clip.mp4", ext: "mp4" };
  const tone = { path: "C:\\fx\\srcfx-tone-3s.wav", name: "srcfx-tone-3s.wav", ext: "wav" };
  const wave = {
    peaks: [0.5, 0.8, 0.4],
    highs: [0.5, 0.8, 0.4],
    lows: [-0.5, -0.7, -0.4],
    body: [0.3, 0.5, 0.2],
    duration_ms: 3000,
    codec: "wav",
    sample_rate: 48000,
    channels: 1,
    lufs_integrated: -14
  };
  const answering = (waveform: unknown) =>
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      calls.push(cmd);
      if (cmd === "media_bytes") return new ArrayBuffer(4) as T;
      if (cmd === "media_waveform") return waveform as T;
      return undefined as T;
    });
  /** Play, and nothing else: no seek, stop, pause or slider. */
  const onlyPlay = (square: HTMLElement) => {
    expect(square.querySelectorAll("input, [role=slider], [role=button], .wave-seek")).toHaveLength(0);
    const buttons = [...square.querySelectorAll("button")];
    expect(buttons.map((b) => b.dataset.testid)).toEqual(["peek-play"]);
  };

  it("a video waits for Play, then plays from the start, with its sound, once; the time out of the total", async () => {
    vi.stubGlobal("URL", Object.assign(URL, { createObjectURL: () => "blob:test", revokeObjectURL: () => {} }));
    answering(wave);
    render(HoverPeek);
    await openOn(clip);
    const square = await screen.findByTestId("hover-peek");
    await vi.waitFor(() => expect(square.querySelector("video")).not.toBeNull());
    const video = square.querySelector("video")!;
    expect(video.autoplay, "never played by the pointer resting").toBe(false);
    expect(video.muted, "with its sound").toBe(false);
    expect(video.loop, "once").toBe(false);
    expect(video.controls, "no controls of its own").toBe(false);
    await vi.waitFor(() => expect(square.querySelector(".plot-wave-peak"), "its waveform").not.toBeNull());
    expect(square.querySelector('[data-testid="peek-time"]')?.textContent?.trim()).toMatch(/^0:00 \/ \d+:\d\d$/);
    onlyPlay(square);
    vi.unstubAllGlobals();
  });

  it("a sound waits for Play, with its waveform and the time out of the total", async () => {
    vi.stubGlobal("URL", Object.assign(URL, { createObjectURL: () => "blob:test", revokeObjectURL: () => {} }));
    answering(wave);
    render(HoverPeek);
    await openOn(tone);
    const square = await screen.findByTestId("hover-peek");
    await vi.waitFor(() => expect(square.querySelector("audio")).not.toBeNull());
    const audio = square.querySelector("audio")!;
    expect(audio.autoplay).toBe(false);
    expect(audio.muted).toBe(false);
    expect(audio.loop).toBe(false);
    await vi.waitFor(() => expect(square.querySelector(".plot-wave-peak")).not.toBeNull());
    expect(square.querySelector('[data-testid="peek-time"]')?.textContent?.trim()).toMatch(/^0:00 \/ \d+:\d\d$/);
    onlyPlay(square);
    vi.unstubAllGlobals();
  });

  it("with Options' hover-preview sound off, it plays without sound", async () => {
    vi.stubGlobal("URL", Object.assign(URL, { createObjectURL: () => "blob:test", revokeObjectURL: () => {} }));
    answering(wave);
    const was = settingsStore.state.hover_preview_sound;
    settingsStore.state.hover_preview_sound = false;
    try {
      render(HoverPeek);
      await openOn(tone);
      const square = await screen.findByTestId("hover-peek");
      await vi.waitFor(() => expect(square.querySelector("audio")).not.toBeNull());
      expect(square.querySelector("audio")!.muted).toBe(true);
    } finally {
      settingsStore.state.hover_preview_sound = was;
      vi.unstubAllGlobals();
    }
  });

  it("nothing at all for what can't be previewed", async () => {
    answer = { kind: "unsupported" };
    render(HoverPeek);
    await openOn({ path: "C:\\fx\\srcfx-tool.exe", name: "srcfx-tool.exe", ext: "exe" });
    await new Promise((r) => setTimeout(r, 10));
    expect(screen.queryByTestId("hover-peek")).toBeNull();
  });

  it("a press while the pointer waits on a name stops the wait: a click is not a rest", async () => {
    answer = { kind: "text", text: "alpha notes" };
    render(HoverPeek);
    vi.useFakeTimers();
    hoverPeekStore.rest(notes, 200, 300);
    vi.advanceTimersByTime(1000);
    await fireEvent.pointerDown(document.body);
    vi.advanceTimersByTime(HOVER_PEEK_MS);
    vi.useRealTimers();
    expect(hoverPeekStore.target).toBeNull();
  });

  it("a press anywhere else closes it", async () => {
    answer = { kind: "text", text: "alpha notes" };
    render(HoverPeek);
    await openOn(notes);
    await screen.findByTestId("hover-peek");
    await fireEvent.pointerDown(document.body);
    flushSync();
    expect(screen.queryByTestId("hover-peek")).toBeNull();
  });
});

describe("what starts it", () => {
  const hit: QueryHit = {
    file_id: "1",
    lens: "filename",
    name: notes.name,
    path: notes.path,
    ext: "txt",
    size: 50,
    modified_ms: 0,
    type: "Text",
    score: 1
  };
  afterEach(() => {
    hoverPeekStore.close();
    cleanup();
    vi.restoreAllMocks();
  });

  // The owner, 2026-11-18: *"if you hover over a file's entry for more than 1.5 seconds, then it
  // gets a preview"*: the whole row, every cell of it, not the name alone.
  it("the pointer anywhere on a file's entry, and off it", async () => {
    const rest = vi.spyOn(hoverPeekStore, "rest");
    const leave = vi.spyOn(hoverPeekStore, "leave");
    const { container } = render(ResultRow, { hit });
    const row = container.querySelector('[role="option"]')!;
    const cells = [...container.querySelectorAll(".cell")];
    expect(cells.length).toBeGreaterThan(1);
    for (const cell of cells) {
      rest.mockClear();
      await fireEvent.pointerMove(cell, { clientX: 40, clientY: 12 });
      expect(rest, cell.className).toHaveBeenCalledWith({ path: hit.path, name: hit.name, ext: "txt" }, 40, 12);
    }
    // from one cell to another is still the entry
    await fireEvent.pointerOut(cells[0]!, { relatedTarget: cells[1]! });
    expect(leave).not.toHaveBeenCalled();
    await fireEvent.pointerOut(cells[0]!, { relatedTarget: document.body });
    expect(leave).toHaveBeenCalledTimes(1);
    expect(row.contains(cells[0]!)).toBe(true);
  });
});
