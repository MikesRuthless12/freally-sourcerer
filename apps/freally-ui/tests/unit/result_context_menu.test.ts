// The result menu acts on the row it was opened on (found 2026-11-17 by the
// app leg, TASK-031C): each action closed the menu first and only then read
// the row from the menu's own state, by which time it was gone, so Open,
// Reveal, View hits and Copy contents failed on a row that no longer was,
// and Copy as file and Copy path list copied an empty list. Pinned: every
// action reaches the bridge with the row's own path.

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import type { QueryHit } from "../../src/lib/ipc/types";
import { contextMenuStore } from "../../src/lib/stores/context_menu.svelte";
import ResultContextMenu from "../../src/components/results/ResultContextMenu.svelte";

const PATH = "C:\\srcfx\\srcfx-notes-alpha.txt";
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

beforeEach(() => {
  calls = [];
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args: args ?? {} });
    if (cmd === "open_with_candidates") return [] as T;
    if (cmd === "content_document") return { lines: [], hits: [], extractor: "plain", truncated: false } as T;
    return null as T;
  });
});

afterEach(() => {
  contextMenuStore.close();
  cleanup();
});

async function press(label: string) {
  contextMenuStore.openAt(new MouseEvent("contextmenu", { clientX: 10, clientY: 10 }), HIT);
  render(ResultContextMenu);
  await tick();
  await fireEvent.click(screen.getByRole("menuitem", { name: label }));
  for (let i = 0; i < 5; i++) await tick();
}

const called = (cmd: string) => calls.find((c) => c.cmd === cmd)?.args;

describe("the result menu", () => {
  it.each([
    ["Open", "files_open", { path: PATH }],
    ["Reveal in file manager", "files_reveal", { path: PATH }],
    ["View hits in context", "content_document", { path: PATH }],
    ["Copy contents", "copy_file_contents", { path: PATH }],
    ["Copy as file", "copy_files_as_objects", { paths: [PATH] }],
    ["One per line", "copy_path_list", { paths: [PATH], style: "lines" }]
  ])("%s reaches the bridge with the row it was opened on", async (label, cmd, args) => {
    await press(label);
    expect(called(cmd)).toMatchObject(args);
  });
});
