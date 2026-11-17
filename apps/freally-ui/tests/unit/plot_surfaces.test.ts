// THE FLEET DISPLAY — the two surfaces that draw from data, as the app
// shows them: the audio preview and the statistics popover, each asking the
// backend through the same bridge call the app makes.
//
// `plot_wave.test.ts` and `plot_bars.test.ts` pin the drawings themselves;
// this pins when each is shown: the preview's screen says it is waiting until
// the analysis answers and is not there at all when none can be had; the
// popover draws a screen for each breakdown the daemon sent, and none for an
// empty one.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, waitFor } from "@testing-library/svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import MediaPlayer from "../../src/components/preview/MediaPlayer.svelte";
import StatsPopover from "../../src/components/statusbar/StatsPopover.svelte";

const SLICES = 64;
const analysis = () => {
  const highs = Array.from({ length: SLICES }, (_, i) => 0.2 + 0.6 * Math.abs(Math.sin(i / 5)));
  return {
    peaks: highs,
    highs,
    lows: highs.map((v) => -v * 0.9),
    body: highs.map((v) => v * 0.5),
    duration_ms: 12_000,
    codec: "wav",
    sample_rate: 48_000,
    channels: 1,
    lufs_integrated: -18
  };
};

/** The bridge, answering `answers[cmd]` (a value, a promise or a function). */
function bridge(answers: Record<string, unknown>) {
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    const answer = answers[cmd];
    return (typeof answer === "function" ? (answer as (a?: unknown) => unknown)(args) : answer) as T;
  });
}

beforeEach(() => {
  // jsdom has no object URLs; the player only needs something to give the element.
  vi.stubGlobal("URL", Object.assign(URL, { createObjectURL: () => "blob:test", revokeObjectURL: () => {} }));
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("the audio preview", () => {
  const player = (kind: "audio" | "video" = "audio") =>
    render(MediaPlayer, { props: { path: "C:\\fixtures\\take.wav", name: "take.wav", kind } });

  it("says it is waiting while the analysis is made, then draws what it measured", async () => {
    let answer!: (analysis: unknown) => void;
    bridge({
      media_bytes: new ArrayBuffer(8),
      media_waveform: () => new Promise((made) => (answer = made))
    });
    const { container } = player();
    await waitFor(() => expect(container.querySelector("audio")).not.toBeNull());
    expect(container.querySelector(".plot-waiting")).not.toBeNull();
    expect(container.querySelectorAll("path")).toHaveLength(0);

    answer(analysis());
    await waitFor(() => expect(container.querySelector(".plot-wave-peak")).not.toBeNull());
    expect(container.querySelector(".plot-waiting")).toBeNull();
    expect(container.querySelector(".plot-title")?.textContent?.trim()).toBe("wav");
    const figures = [...container.querySelectorAll(".plot-readout")].map((r) => r.textContent?.replace(/\s+/g, ""));
    expect(figures).toEqual(["kHz48", "ch1", "LUFS−18.0"]);
  });

  it("shows no screen when no waveform can be had: the file still plays", async () => {
    bridge({
      media_bytes: new ArrayBuffer(8),
      media_waveform: () => Promise.reject(new Error("unsupported codec"))
    });
    const { container } = player();
    await waitFor(() => expect(container.querySelector("audio")).not.toBeNull());
    await waitFor(() => expect(container.querySelector(".plot-screen")).toBeNull());
    // The transport is there, with nothing saying it is still waiting.
    expect(container.querySelector(".transport")).not.toBeNull();
    expect(container.querySelector(".plot-waiting")).toBeNull();
  });

  it("asks for no waveform, and draws none, for a video", async () => {
    const asked: string[] = [];
    bridge({
      media_bytes: () => {
        asked.push("media_bytes");
        return new ArrayBuffer(8);
      },
      media_waveform: () => {
        asked.push("media_waveform");
        return analysis();
      }
    });
    const { container } = player("video");
    await waitFor(() => expect(container.querySelector("video")).not.toBeNull());
    expect(container.querySelector(".plot-screen")).toBeNull();
    expect(asked).toEqual(["media_bytes"]);
  });
});

describe("the statistics popover", () => {
  const stats = {
    files: 15,
    folders: 1,
    total_bytes: 923_456_789,
    by_kind: [
      { key: "image", count: 4, bytes: 12_859_524 },
      { key: "document", count: 5, bytes: 2_098_949 }
    ],
    by_extension: [{ key: "jpg", count: 4, bytes: 12_859_524 }],
    largest: null,
    oldest: null,
    newest: null,
    histograms: [
      { key: "orientation", counted: 4, buckets: [{ label: "landscape", count: 3 }, { label: "portrait", count: 1 }] },
      { key: "megapixels", counted: 0, buckets: [] }
    ],
    truncated: false
  };

  it("draws a screen for each breakdown the daemon sent, and none for an empty one", async () => {
    bridge({ query_stats: stats });
    const { container } = render(StatsPopover, { props: { source: "", onClose: () => {} } });
    await waitFor(() => expect(container.querySelector(".plot-screen")).not.toBeNull());

    const titles = [...container.querySelectorAll(".plot-title")].map((el) => el.textContent?.trim());
    expect(titles).toEqual(["By kind", "By extension", "Orientation"]);
    // Each count is a lit run, and its exact figure stands beside it.
    expect(container.querySelectorAll("rect.plot-run")).toHaveLength(2 + 1 + 2);
    const rows = [...container.querySelectorAll("ul.sr-only li")].map((row) => row.textContent);
    expect(rows).toContain("landscape: 3");
    expect(rows.find((row) => row?.startsWith("image: 4 · "))).toBeDefined();
    // The totals above them are figures, as they were.
    expect(container.querySelector("dl.totals")?.textContent).toContain("15");
  });

  it("says every number is a floor when the 200,000-row cap bit (SRC-N07)", async () => {
    bridge({ query_stats: { ...stats, truncated: true } });
    const { container } = render(StatsPopover, { props: { source: "", onClose: () => {} } });
    await waitFor(() => expect(container.querySelector(".hint")).not.toBeNull());
    expect(container.querySelector(".hint")?.textContent).toContain("200,000");
  });

  it("says nothing of a floor when the cap did not bite", async () => {
    bridge({ query_stats: stats });
    const { container } = render(StatsPopover, { props: { source: "", onClose: () => {} } });
    await waitFor(() => expect(container.querySelector("dl.totals")).not.toBeNull());
    expect(container.querySelector(".hint")).toBeNull();
  });

  it("draws nothing while the daemon has not answered: it says it is loading", async () => {
    bridge({ query_stats: () => new Promise(() => {}) });
    const { container } = render(StatsPopover, { props: { source: "", onClose: () => {} } });
    expect(container.querySelector(".loading")).not.toBeNull();
    expect(container.querySelector(".plot-screen")).toBeNull();
    expect(container.querySelector("rect")).toBeNull();
  });
});
