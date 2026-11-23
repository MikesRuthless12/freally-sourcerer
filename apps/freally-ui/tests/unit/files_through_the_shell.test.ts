// ⛔ Every file the interface writes or reads goes through the shell, which opens the dialog
// itself and touches only the path it watched the person pick (`file_lists.rs`, `text_files.rs`).
// Found 2026-11-23 by Build 8's app leg: Options › Backup's exports and imports and File Lists'
// new list called the fs plugin, which the app's capability never allowed, so on the release app
// each said "Command plugin:fs|write_text_file not allowed by ACL" and did nothing.

import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = resolve("src");

function files(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory()
      ? files(join(dir, entry.name))
      : /\.(ts|svelte)$/.test(entry.name)
        ? [join(dir, entry.name)]
        : []
  );
}

describe("files through the shell", () => {
  it("no page calls the fs plugin", () => {
    const callers = files(SRC)
      .filter((file) => readFileSync(file, "utf8").includes("@tauri-apps/plugin-fs"))
      .map((file) => file.slice(SRC.length + 1));
    expect(callers).toEqual([]);
  });
});
