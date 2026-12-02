// Gemini's review, B-37 (2026-12-01): the Volumes panel's auto-include
// switches wrote `extras: { volumes_config }` into the settings. `extras` is
// no key the app accepts (it is flattened into the top level), so that patch
// was refused, and every Apply after it as well, since the page sends its
// whole settings. The choice is a top-level `volumes_config`.

import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: h.invoke }));

import VolumesPanel from "../../src/components/settings/panels/VolumesPanel.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";
import { settingsStore } from "../../src/lib/stores/settings.svelte";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("the Volumes panel's auto-include switches", () => {
  it("set a top-level volumes_config, never an extras key", async () => {
    setIpcMock(async () => null);
    mounted = mount(VolumesPanel, { target: document.body });
    await tick();
    flushSync();
    (document.getElementById("vols-auto-fixed") as HTMLButtonElement).click();
    await tick();
    flushSync();
    const state = settingsStore.state as unknown as Record<string, unknown>;
    expect("extras" in state).toBe(false);
    expect(state.volumes_config).toMatchObject({ auto_include_fixed: false });
  });
});
