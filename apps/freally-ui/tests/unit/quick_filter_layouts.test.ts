// SRC-N06, proven for Build 4 TASK-008 and TASK-009: narrowing the quick
// filter to one kind swaps in that kind's columns. Video shows duration,
// resolution and codec; Pictures shows dimensions, megapixels and camera.
// The built-in columns keep their widths; a property column the user had
// widened keeps its width; the setting can turn it off.

import { describe, it, expect, beforeEach, vi } from "vitest";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { typeFilterStore, ALL_TYPE_FILTERS, type TypeFilterId } from "../../src/lib/stores/type_filter.svelte";
import { columnsStore } from "../../src/lib/stores/columns.svelte";

beforeEach(() => {
  // Patch locally rather than through IPC: these tests are about which
  // columns, not the settings round-trip.
  settingsStore.patch = async (p) => {
    Object.assign(settingsStore.state, p);
  };
  settingsStore.state.lens_property = { ...settingsStore.state.lens_property, auto_layouts: true };
  settingsStore.state.active_column_profile = "default";
  settingsStore.state.column_profiles = [
    {
      id: "default",
      name: "Default",
      columns: [
        { id: "name", width_px: 320, visible: true },
        { id: "path", width_px: 410, visible: true },
        { id: "prop:width", width_px: 90, visible: true },
        { id: "prop:duration", width_px: 140, visible: false }
      ]
    }
  ];
  typeFilterStore.selected = new Set(ALL_TYPE_FILTERS);
});

/** Narrow the filter from two kinds to `kind` alone, as a click does. */
async function narrowTo(kind: TypeFilterId) {
  const other: TypeFilterId = kind === "audio" ? "folder" : "audio";
  typeFilterStore.selected = new Set([kind, other]);
  typeFilterStore.toggle(other);
  await vi.waitFor(() => expect([...typeFilterStore.selected]).toEqual([kind]));
}

describe("a quick filter narrowed to one kind", () => {
  it("shows Video's duration, resolution and codec", async () => {
    await narrowTo("video");
    expect(columnsStore.visible).toEqual([
      { id: "name", width_px: 320 },
      { id: "path", width_px: 410 },
      // Kept the width the user gave it, and shown again.
      { id: "prop:duration", width_px: 140 },
      { id: "prop:resolution", width_px: 120 },
      { id: "prop:video-codec", width_px: 120 }
    ]);
    expect(columnsStore.propertyKeys).toEqual(["duration", "resolution", "video-codec"]);
  });

  it("shows Pictures' dimensions, megapixels and camera", async () => {
    await narrowTo("picture");
    expect(columnsStore.propertyKeys).toEqual(["dimensions", "megapixels", "camera-model"]);
  });

  it("shows Audio's artist, title, album and length (Build 6, TASK-035)", async () => {
    await narrowTo("audio");
    expect(columnsStore.propertyKeys).toEqual(["artist", "title", "album", "duration"]);
  });

  it("leaves the columns alone when the setting is off", async () => {
    settingsStore.state.lens_property = { ...settingsStore.state.lens_property, auto_layouts: false };
    await narrowTo("video");
    expect(columnsStore.propertyKeys).toEqual(["width"]);
  });
});
