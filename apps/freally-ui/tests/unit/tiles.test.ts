// Build 10 (TASK-056): View › Extra Large, Large and Medium Thumbnails draw the results as tiles,
// View › Details as rows. Pinned here:
//   * the three sizes are Explorer's (256, 96 and 48 px), and Details draws rows with their header;
//   * a tile asks the system for its picture once per size, and shows its type's icon where the
//     system has none; a folder asks for none;
//   * a tile behaves as its row: a click selects it, a double click opens it, the right button
//     opens its result menu;
//   * the thumbnails kept stay bounded.

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import type { QueryHit } from "../../src/lib/ipc/types";
import { TILE_PX, tilePx } from "../../src/lib/tiles";
import { THUMBS_KEPT, thumbStore } from "../../src/lib/stores/thumbs.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { selectionStore } from "../../src/lib/stores/selection.svelte";
import { contextMenuStore } from "../../src/lib/stores/context_menu.svelte";
import LensSection from "../../src/components/results/LensSection.svelte";
import ResultTile from "../../src/components/results/ResultTile.svelte";

const PICTURE = "data:image/png;base64,iVBORw0KGgo=";

const hitFor = (id: string, name: string, extra: Partial<QueryHit> = {}): QueryHit => ({
  file_id: id,
  lens: "filename",
  name,
  path: `C:\\fx\\${name}`,
  ext: name.split(".").pop() ?? "",
  size: 10,
  modified_ms: 0,
  type: "File",
  score: 1,
  ...extra
});

let calls: { cmd: string; args: Record<string, unknown> }[] = [];
let pictures: Record<string, string | null> = {};
const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};

beforeEach(() => {
  calls = [];
  pictures = {};
  selectionStore.clear();
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args: args ?? {} });
    if (cmd === "files_thumbnail") return (pictures[String(args?.path)] ?? null) as T;
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
  contextMenuStore.close();
  settingsStore.state = { ...settingsStore.state, thumb_size: "details" };
});

describe("the sizes", () => {
  it("are Explorer's: 256, 96 and 48 px; Details draws rows", () => {
    expect(TILE_PX).toEqual({ xl: 256, l: 96, m: 48 });
    expect(tilePx("xl")).toBe(256);
    expect(tilePx("l")).toBe(96);
    expect(tilePx("m")).toBe(48);
    expect(tilePx("details")).toBeNull();
  });
});

describe("a lens drawn as tiles or rows", () => {
  const hits = [hitFor("1", "srcfx-a.png"), hitFor("2", "srcfx-b.txt")];

  it("Thumbnails draws a tile for each result and no column header", async () => {
    settingsStore.state = { ...settingsStore.state, thumb_size: "l" };
    const { container } = render(LensSection, { lens: "filename", title: "Filename", hits, timingMs: 0 });
    await settle();
    expect(container.querySelectorAll('[role="option"].tile')).toHaveLength(2);
    expect(container.querySelector('[role="option"].row')).toBeNull();
    expect(container.querySelector(".rows")?.getAttribute("data-view")).toBe("l");
    expect(container.querySelector(".header-row")).toBeNull();
  });

  it("Details draws rows", async () => {
    settingsStore.state = { ...settingsStore.state, thumb_size: "details" };
    const { container } = render(LensSection, { lens: "filename", title: "Filename", hits, timingMs: 0 });
    await settle();
    expect(container.querySelectorAll('[role="option"].row')).toHaveLength(2);
    expect(container.querySelector(".header-row")).not.toBeNull();
    expect(container.querySelector(".tile")).toBeNull();
  });
});

describe("a tile's picture", () => {
  it("is the one the system draws, asked for once at the tile's size", async () => {
    const hit = hitFor("10", "srcfx-photo-once.png");
    pictures[hit.path] = PICTURE;
    const { container } = render(ResultTile, { hit, size: TILE_PX.xl });
    await settle();
    render(ResultTile, { hit: { ...hit, file_id: "11" }, size: TILE_PX.xl });
    await settle();
    expect(container.querySelector("img.picture")?.getAttribute("src")).toBe(PICTURE);
    const asked = calls.filter((c) => c.cmd === "files_thumbnail");
    expect(asked).toEqual([{ cmd: "files_thumbnail", args: { path: hit.path, size: 256 } }]);
  });

  it("is the type's icon where the system has none", async () => {
    const hit = hitFor("12", "srcfx-words-none.txt");
    const { container } = render(ResultTile, { hit, size: TILE_PX.m });
    await settle();
    expect(container.querySelector("img.picture")).toBeNull();
    expect(container.querySelector("img.icon, .glyph")).not.toBeNull();
  });

  it("is never asked for a folder", async () => {
    const hit = hitFor("13", "srcfx-folder", { attrs: 0x10, ext: "" });
    render(ResultTile, { hit, size: TILE_PX.l });
    await settle();
    expect(calls.filter((c) => c.cmd === "files_thumbnail")).toEqual([]);
  });

  it("is kept for the most recent few hundred only", async () => {
    for (let i = 0; i < THUMBS_KEPT + 30; i++) thumbStore.get(`C:\\fx\\srcfx-many-${i}.png`, 48);
    await settle();
    const before = calls.length;
    // The first is long gone, so it is asked again; the last is still kept.
    thumbStore.get("C:\\fx\\srcfx-many-0.png", 48);
    thumbStore.get(`C:\\fx\\srcfx-many-${THUMBS_KEPT + 29}.png`, 48);
    await settle();
    expect(calls.slice(before).map((c) => c.args.path)).toEqual(["C:\\fx\\srcfx-many-0.png"]);
  });
});

describe("the pictures kept", () => {
  // Found in Build 10's review: every tile stays drawn (no list is virtual), so a store that let
  // the oldest go even while it was still on screen asked again for it at every answer, forever.
  it("keep the ones still being read, and let the unread go first", async () => {
    const path = (i: number) => `C:\\fx\\srcfx-kept-${i}.png`;
    thumbStore.get(path(0), 96);
    await settle();
    for (let i = 1; i < THUMBS_KEPT + 30; i++) {
      thumbStore.get(path(i), 96);
      // the first stays on screen, read at every answer
      thumbStore.get(path(0), 96);
      if (i % 50 === 0) await settle();
    }
    await settle();
    // Asked for once, never again while it is read; the first of the unread is gone.
    expect(calls.filter((c) => c.args.path === path(0))).toHaveLength(1);
    const before = calls.length;
    thumbStore.get(path(1), 96);
    await settle();
    expect(calls.slice(before).map((c) => c.args.path)).toEqual([path(1)]);
  });
});

describe("a tile behaves as its row", () => {
  const hit = hitFor("20", "srcfx-act.png");

  it("a click selects it, a double click opens it", async () => {
    const { container } = render(ResultTile, { hit, size: TILE_PX.l });
    const tile = container.querySelector('[role="option"]')!;
    await fireEvent.click(tile);
    expect(selectionStore.has("20")).toBe(true);
    expect(tile.getAttribute("aria-selected")).toBe("true");
    await fireEvent.dblClick(tile);
    await settle();
    expect(calls.filter((c) => c.cmd === "files_open")).toEqual([{ cmd: "files_open", args: { path: hit.path } }]);
  });

  it("the right button opens its result menu, on it", async () => {
    const { container } = render(ResultTile, { hit, size: TILE_PX.l });
    await fireEvent.contextMenu(container.querySelector('[role="option"]')!, { clientX: 30, clientY: 40 });
    expect(contextMenuStore.target?.file_id).toBe("20");
    expect(selectionStore.has("20")).toBe(true);
  });
});
