// Gemini's review, B-44 (2026-12-01): with the command list filtered, each
// row's place in the filtered list was used as its place in the whole list,
// so Remove deleted, and typing changed, a different shortcut.

import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));

import KeyboardPanel from "../../src/components/settings/panels/KeyboardPanel.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";
import { settingsStore } from "../../src/lib/stores/settings.svelte";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 5; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

describe("the Keyboard panel's command list, filtered", () => {
  it("removes the row shown, not the one at its place in the whole list", async () => {
    setIpcMock(async () => null);
    await settingsStore.patch({
      keyboard: {
        ...settingsStore.state.keyboard,
        per_action: [
          { command: "edit.copy", binding: "Ctrl+C" },
          { command: "view.details", binding: "Ctrl+6" },
        ],
      },
    });
    mounted = mount(KeyboardPanel, { target: document.body });
    await settle();
    const filter = document.getElementById("kb-filter") as HTMLInputElement;
    filter.value = "view";
    filter.dispatchEvent(new Event("input", { bubbles: true }));
    filter.dispatchEvent(new Event("change", { bubbles: true }));
    await settle();
    const rows = document.querySelectorAll("ul li");
    expect(rows).toHaveLength(1);
    (rows[0].querySelector("button") as HTMLButtonElement).click();
    await settle();
    expect(settingsStore.state.keyboard.per_action.map((c) => c.command)).toEqual(["edit.copy"]);
  });
});
