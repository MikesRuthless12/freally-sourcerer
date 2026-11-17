// The Filters toolbar and the Search menu's kinds (Build 4, found by the app
// leg, 2026-11-17). Pinned here:
//   * the Folder kind asks for folders (`attrib:D`), never `folder:`, which
//     this parser reads as "in a folder named…" and which, empty, matches
//     every file, so any set of kinds that held Folder filtered nothing;
//   * a press that narrows to one kind has its new set in place once it is
//     awaited, so the search that follows asks for that kind (it used to
//     ask for the set before the press, and nothing searched again).

import { beforeEach, describe, expect, it } from "vitest";

import { setIpcMock } from "../../src/lib/ipc/client";
import { ALL_TYPE_FILTERS, typeFilterStore } from "../../src/lib/stores/type_filter.svelte";

beforeEach(() => {
  setIpcMock(async (cmd, args) => (cmd === "settings_set" ? (args as { patch: unknown }).patch : null));
  typeFilterStore.setFromIds([...ALL_TYPE_FILTERS]);
});

describe("the kinds as a query", () => {
  it("asks for folders by their attribute, never with folder:", () => {
    typeFilterStore.setFromIds(["folder"]);
    expect(typeFilterStore.toQueryFragment()).toBe("attrib:D");
    typeFilterStore.setFromIds(["video", "folder"]);
    expect(typeFilterStore.toQueryFragment()).toBe("(video: OR attrib:D)");
    for (const ids of [["folder"], ["audio", "folder"], ALL_TYPE_FILTERS.filter((id) => id !== "audio")]) {
      typeFilterStore.setFromIds(ids);
      expect(typeFilterStore.toQueryFragment()).not.toMatch(/\bfolder:/);
    }
  });
});

describe("a press on a kind", () => {
  it("narrowing to one kind has the new set in place once awaited", async () => {
    typeFilterStore.setFromIds(["picture", "folder"]);
    await typeFilterStore.toggle("folder");
    expect(typeFilterStore.toIds()).toEqual(["picture"]);
    expect(typeFilterStore.toQueryFragment()).toBe("picture:");
  });

  it("any other press has it in place at once", async () => {
    await typeFilterStore.toggle("audio");
    expect(typeFilterStore.has("audio")).toBe(false);
  });
});
