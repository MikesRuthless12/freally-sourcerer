// ⛔ The hover preview stands still (the owner's word, 2026-12-05, under his rule *Nothing of
// anyone else's*): Apple's US 8,117,548 "Image preview", live until 2027-09-29, claims a preview
// opened by a pointer rollover that shows more of a file's content the longer the pointer stays.
// So until then nothing in the hover square moves or plays because the pointer rests:
//   * a sound or a video plays only when Play inside the square is pressed;
//   * a picture is drawn once, still (an animated GIF, PNG or WebP shows its first frame).
// The preview pane and the Space-key preview open by a selection or a key, never a rollover,
// and are unchanged. After 2027-09-29 the hover preview may play again.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import PeekPlayer from "../../src/components/preview/PeekPlayer.svelte";
import HoverPeek from "../../src/components/preview/HoverPeek.svelte";
import { hoverPeekStore } from "../../src/lib/stores/hover_peek.svelte";

const settle = async () => {
  for (let i = 0; i < 8; i++) await tick();
};

let played = 0;
beforeEach(() => {
  played = 0;
  URL.createObjectURL = vi.fn(() => "blob:peek");
  URL.revokeObjectURL = vi.fn();
  HTMLMediaElement.prototype.play = vi.fn(async () => {
    played += 1;
  });
  setIpcMock(async <T,>(cmd: string): Promise<T> => {
    if (cmd === "media_bytes") return new ArrayBuffer(8) as T;
    if (cmd === "media_waveform") return null as T;
    if (cmd === "files_preview") return { kind: "image", data_url: "data:image/gif;base64,R0lGODlhAQABAAAAACw=" } as T;
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
  hoverPeekStore.close();
});

describe("the hover preview stands still until 2027-09-29", () => {
  it("a sound waits for Play, and plays when it is pressed", async () => {
    const { container } = render(PeekPlayer, { path: "C:\\tone.wav", name: "tone.wav", kind: "audio" });
    await settle();
    const audio = container.querySelector("audio");
    expect(audio).not.toBeNull();
    expect(audio!.autoplay, "never played by the pointer resting").toBe(false);
    expect(played).toBe(0);
    const play = container.querySelector<HTMLButtonElement>('[data-testid="peek-play"]');
    expect(play, "a Play button in the square").not.toBeNull();
    await fireEvent.click(play!);
    expect(played).toBe(1);
  });

  it("a video waits for Play too", async () => {
    const { container } = render(PeekPlayer, { path: "C:\\clip.mp4", name: "clip.mp4", kind: "video" });
    await settle();
    expect(container.querySelector("video")!.autoplay).toBe(false);
    expect(played).toBe(0);
    expect(container.querySelector('[data-testid="peek-play"]')).not.toBeNull();
  });

  it("a picture is drawn still, never as an image that could animate", async () => {
    hoverPeekStore.target = { path: "C:\\spin.gif", name: "spin.gif", ext: "gif" };
    hoverPeekStore.at = { x: 10, y: 10 };
    const { container } = render(HoverPeek);
    await settle();
    const square = container.querySelector('[data-testid="hover-peek"]');
    expect(square?.querySelector("img"), "no <img> that would play an animation").toBeNull();
    expect(square?.querySelector('canvas[data-testid="peek-still"]')).not.toBeNull();
  });
});
