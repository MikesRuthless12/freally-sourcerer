// ⛔ The hover preview (the owner, 2026-11-17): *"when hovering over a file's name for more than 3
// seconds, can you open a square prevoiewer to the right of the mouse that previews the text,
// image, video, whatever it is if it is previewable"*.
//
// Pinned here, each a way it goes wrong unseen:
//   * it opens at 3 s of rest on a name, not before, and never for a pointer that left;
//   * it is square, to the right of the pointer, to its left where the window ends, never past an edge;
//   * it stays while the pointer crosses into it, and goes when the pointer leaves both;
//   * it shows text, a picture, or the media player, and nothing at all for what can't be previewed;
//   * a result row's name starts it, and only the name: no other cell does.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { flushSync } from "svelte";

import {
  HOVER_PEEK_MS,
  PEEK_GAP,
  PEEK_GRACE_MS,
  PEEK_MARGIN,
  PEEK_SIDE,
  hoverPeekStore,
  placeBeside
} from "../../src/lib/stores/hover_peek.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";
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

  it("after 3 seconds of rest on a name, not before, where the pointer is then", () => {
    hoverPeekStore.rest(notes, 100, 100);
    hoverPeekStore.rest(notes, 140, 110);
    vi.advanceTimersByTime(HOVER_PEEK_MS - 1);
    expect(hoverPeekStore.target).toBeNull();
    vi.advanceTimersByTime(1);
    expect(hoverPeekStore.target?.path).toBe(notes.path);
    expect(hoverPeekStore.at).toEqual({ x: 140, y: 110 });
  });

  it("never, for a pointer that left the name first", () => {
    hoverPeekStore.rest(notes, 100, 100);
    vi.advanceTimersByTime(2000);
    hoverPeekStore.leave();
    vi.advanceTimersByTime(HOVER_PEEK_MS);
    expect(hoverPeekStore.target).toBeNull();
  });

  it("another name starts its own 3 seconds", () => {
    hoverPeekStore.rest(notes, 100, 100);
    vi.advanceTimersByTime(2000);
    hoverPeekStore.rest(photo, 100, 130);
    vi.advanceTimersByTime(2000);
    expect(hoverPeekStore.target).toBeNull();
    vi.advanceTimersByTime(1000);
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
    expect(calls).toEqual(["files_whitelist_user_chosen", "files_preview"]);
  });

  it("a picture", async () => {
    answer = { kind: "image", data_url: "data:image/png;base64,AAAA" };
    render(HoverPeek);
    await openOn(photo);
    const square = await screen.findByTestId("hover-peek");
    expect(square.querySelector("img")?.getAttribute("src")).toBe("data:image/png;base64,AAAA");
  });

  it("the media player for audio and video, as the preview pane plays them", async () => {
    render(HoverPeek);
    await openOn({ path: "C:\\fx\\srcfx-note-g.mp3", name: "srcfx-note-g.mp3", ext: "mp3" });
    const square = await screen.findByTestId("hover-peek");
    expect(square.querySelector(".player")).not.toBeNull();
    expect(calls).not.toContain("files_preview");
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

  it("the pointer on a row's name, and off it; no other cell", async () => {
    const rest = vi.spyOn(hoverPeekStore, "rest");
    const leave = vi.spyOn(hoverPeekStore, "leave");
    const { container } = render(ResultRow, { hit });
    const name = container.querySelector(".cell.name")!;
    const others = [...container.querySelectorAll(".cell:not(.name)")];
    expect(others.length).toBeGreaterThan(0);
    await fireEvent.pointerOver(name, { clientX: 40, clientY: 12 });
    expect(rest).toHaveBeenCalledWith({ path: hit.path, name: hit.name, ext: "txt" }, 40, 12);
    // within the name (onto its own icon or a marked word) is still the name
    await fireEvent.pointerOut(name, { relatedTarget: name.firstElementChild ?? name });
    expect(leave).not.toHaveBeenCalled();
    await fireEvent.pointerOut(name, { relatedTarget: others[0] });
    expect(leave).toHaveBeenCalledTimes(1);
    rest.mockClear();
    for (const other of others) {
      await fireEvent.pointerOver(other);
      await fireEvent.pointerMove(other);
    }
    expect(rest).not.toHaveBeenCalled();
  });
});
