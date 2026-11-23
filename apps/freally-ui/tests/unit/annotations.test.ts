// Build 8 (TASK-044 to TASK-046): tags, notes and collections in the app.
// Pinned here: the words a person types become the right request (tags split
// at commas, each once), each dialog saves only on OK and starts from what the
// files carry, the result menu opens them on the row it was opened on, a
// collection is offered and removed from there, the sidebar opens a
// collection by searching for its files, and an edit searches again only when
// the search on screen asks about tags, notes or collections.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

vi.mock("@tauri-apps/plugin-dialog", () => ({ ask: vi.fn(async () => true) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

import { setIpcMock } from "../../src/lib/ipc/client";
import type { QueryHit } from "../../src/lib/ipc/types";
import {
  annotationsStore,
  asksAboutAnnotations,
  parseTags
} from "../../src/lib/stores/annotations.svelte";
import { contextMenuStore } from "../../src/lib/stores/context_menu.svelte";
import { queryStore } from "../../src/lib/stores/query.svelte";
import AnnotationDialogs from "../../src/components/dialogs/AnnotationDialogs.svelte";
import ResultContextMenu from "../../src/components/results/ResultContextMenu.svelte";
import Sidebar from "../../src/components/sidebar/Sidebar.svelte";

const PATH = "C:\\srcfx\\srcfx-notes-alpha.txt";
const OTHER = "C:\\srcfx\\srcfx-yearly-report-2026.md";
const HIT: QueryHit = {
  file_id: "f1",
  lens: "filename",
  name: "srcfx-notes-alpha.txt",
  path: PATH,
  ext: "txt",
  size: 50,
  modified_ms: 0,
  type: "Text Document",
  score: 1
};

let calls: { cmd: string; args: Record<string, unknown> }[] = [];
const called = (cmd: string) => calls.filter((c) => c.cmd === cmd).map((c) => c.args);
const settle = async () => {
  for (let i = 0; i < 8; i++) await tick();
};

beforeEach(() => {
  calls = [];
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args: args ?? {} });
    if (cmd === "open_with_candidates") return [] as T;
    if (cmd === "query_run") return { handle: "h" } as T;
    if (cmd === "annotations_get") {
      const paths = (args?.paths as string[]) ?? [];
      return {
        files: paths.map((p) => ({
          path: p,
          tags: p === PATH ? ["Work"] : [],
          note: p === PATH ? "Call the bank." : "",
          collections: p === PATH ? ["Taxes"] : []
        })),
        tags: [{ tag: "Work", count: 1 }],
        collections: [{ name: "Taxes", count: 1 }]
      } as T;
    }
    return null as T;
  });
});

afterEach(() => {
  annotationsStore.close();
  contextMenuStore.close();
  cleanup();
});

describe("what a person types", () => {
  it("tags split at commas, trimmed, each once without regard to case", () => {
    expect(parseTags(" work, Urgent ,,work , WORK, later ")).toEqual(["work", "Urgent", "later"]);
    expect(parseTags("   ")).toEqual([]);
  });

  it("a search asks about annotations only through the three modifiers", () => {
    expect(asksAboutAnnotations("tag:work")).toBe(true);
    expect(asksAboutAnnotations("report !note:bank")).toBe(true);
    expect(asksAboutAnnotations('ext:pdf collection:"Taxes 2026"')).toBe(true);
    expect(asksAboutAnnotations("vintage report")).toBe(false);
    expect(asksAboutAnnotations("hashtag:x")).toBe(false);
  });
});

describe("the dialogs save only on OK, from what the files carry", () => {
  it("Tags: new ones added, a carried one taken away", async () => {
    render(AnnotationDialogs);
    await annotationsStore.openTags([PATH, OTHER]);
    await settle();
    const dialog = screen.getByTestId("tags-dialog");
    expect(dialog.textContent).toContain("Work");
    expect(dialog.textContent).toContain("1/2");
    await fireEvent.input(screen.getByTestId("tags-input"), { target: { value: "urgent, later" } });
    await fireEvent.click(screen.getByRole("button", { name: /^Take ⁨?Work⁩? away$/ }));
    expect(called("annotations_tags")).toEqual([]);
    await fireEvent.click(screen.getByRole("button", { name: "OK" }));
    await settle();
    expect(called("annotations_tags")).toEqual([
      { paths: [PATH, OTHER], add: ["urgent", "later"], remove: ["work"] }
    ]);
    expect(annotationsStore.editing).toBeNull();
  });

  it("Cancel saves nothing", async () => {
    render(AnnotationDialogs);
    await annotationsStore.openTags([PATH]);
    await settle();
    await fireEvent.input(screen.getByTestId("tags-input"), { target: { value: "urgent" } });
    await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await settle();
    expect(called("annotations_tags")).toEqual([]);
    expect(annotationsStore.editing).toBeNull();
  });

  it("Note: opens on the file's note and saves the new one", async () => {
    render(AnnotationDialogs);
    await annotationsStore.openNote(PATH, "srcfx-notes-alpha.txt");
    await settle();
    const box = screen.getByTestId("note-input") as HTMLTextAreaElement;
    expect(box.value).toBe("Call the bank.");
    await fireEvent.input(box, { target: { value: "Call the bank on Monday." } });
    await fireEvent.click(screen.getByRole("button", { name: "OK" }));
    await settle();
    expect(called("annotations_note")).toEqual([{ path: PATH, note: "Call the bank on Monday." }]);
  });

  it("a collection's name with a double quote is refused before it is sent", async () => {
    render(AnnotationDialogs);
    annotationsStore.openNewCollection([PATH]);
    await settle();
    await fireEvent.input(screen.getByTestId("collection-name"), { target: { value: 'the "best"' } });
    await settle();
    expect(screen.getByRole("alert").textContent).toContain("double quote");
    expect((screen.getByRole("button", { name: "OK" }) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.input(screen.getByTestId("collection-name"), { target: { value: "Taxes 2026" } });
    await fireEvent.click(screen.getByRole("button", { name: "OK" }));
    await settle();
    expect(called("collections_add")).toEqual([{ name: "Taxes 2026", paths: [PATH] }]);
  });
});

describe("the result menu", () => {
  async function open() {
    cleanup();
    await annotationsStore.refresh();
    contextMenuStore.openAt(new MouseEvent("contextmenu", { clientX: 10, clientY: 10 }), HIT);
    render(ResultContextMenu);
    render(AnnotationDialogs);
    await settle();
  }

  it("Tags… and Note… open on the row it was opened on", async () => {
    await open();
    await fireEvent.click(screen.getByRole("menuitem", { name: "Tags…" }));
    await settle();
    expect(annotationsStore.editing).toMatchObject({ kind: "tags", paths: [PATH] });
    annotationsStore.close();
    await open();
    await fireEvent.click(screen.getByRole("menuitem", { name: "Note…" }));
    await settle();
    expect(annotationsStore.editing).toMatchObject({ kind: "note", path: PATH });
  });

  it("offers each collection, and takes the file out of the ones it is in", async () => {
    await open();
    const add = screen.getByRole("group", { name: "Add to collection" });
    await fireEvent.click(add.querySelector("button") as HTMLButtonElement);
    await settle();
    expect(called("collections_add")).toEqual([{ name: "Taxes", paths: [PATH] }]);
    await open();
    const remove = screen.getByRole("group", { name: "Remove from collection" });
    await fireEvent.click(remove.querySelector("button") as HTMLButtonElement);
    await settle();
    expect(called("collections_remove")).toEqual([{ name: "Taxes", paths: [PATH] }]);
  });
});

describe("the sidebar's collections", () => {
  it("open a collection by searching for its files", async () => {
    await annotationsStore.refresh();
    render(Sidebar);
    await settle();
    const section = screen.getByTestId("sidebar-collections");
    await fireEvent.click(section.querySelector("button.open") as HTMLButtonElement);
    await settle();
    expect(queryStore.source).toBe('collection:"Taxes"');
  });

  it("delete one after asking", async () => {
    await annotationsStore.refresh();
    render(Sidebar);
    await settle();
    await fireEvent.click(screen.getByRole("button", { name: /^Delete ⁨?Taxes⁩?$/ }));
    await settle();
    expect(called("collections_delete")).toEqual([{ name: "Taxes" }]);
  });
});

describe("an edit searches again only when the search asks about annotations", () => {
  it.each([
    ["tag:work", 1],
    ["vintage report", 0]
  ])("%s: %i searches", async (source, searches) => {
    await queryStore.setSource(source);
    calls = [];
    await annotationsStore.editTags([PATH], ["urgent"], []);
    expect(called("query_run").length).toBe(searches);
  });
});
