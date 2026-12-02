// Gemini's review, B-40 (2026-12-01): every key pressed with focus inside the
// Quick Look panel was stopped there, so Space, Escape and the arrows never
// reached the window's Quick Look handler once a control inside had been
// clicked. Its own keys go on; the rest stay with the panel.

import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));

import QuickLook from "../../src/components/preview/QuickLook.svelte";
import { quickLookStore } from "../../src/lib/stores/quicklook.svelte";
import { resultsStore } from "../../src/lib/stores/results.svelte";
import type { QueryBatch } from "../../src/lib/ipc/types";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  quickLookStore.close();
  document.body.replaceChildren();
});

describe("Quick Look's keys", () => {
  it("reach the window from inside the panel; other keys stay in it", async () => {
    const batch: QueryBatch = {
      handle: "h",
      lens: "filename",
      hits: [
        {
          file_id: "a",
          lens: "filename",
          name: "alpha.txt",
          path: "/p/alpha.txt",
          ext: "txt",
          size: 1,
          modified_ms: 0,
          type: "TXT",
          score: 1,
        },
      ],
      done: true,
    };
    resultsStore.batches = [batch];
    quickLookStore.toggle();
    mounted = mount(QuickLook, { target: document.body });
    await tick();
    flushSync();

    const heard: string[] = [];
    const listen = (ev: KeyboardEvent) => heard.push(ev.key);
    window.addEventListener("keydown", listen);
    try {
      const panel = document.querySelector(".panel") as HTMLElement;
      for (const key of ["Escape", " ", "ArrowDown", "a"]) {
        panel.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
      }
    } finally {
      window.removeEventListener("keydown", listen);
    }
    expect(heard).toEqual(["Escape", " ", "ArrowDown"]);
  });
});
