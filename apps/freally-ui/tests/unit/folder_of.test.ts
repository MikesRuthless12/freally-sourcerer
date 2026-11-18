// Edit › Advanced › Copy Path copies the folder a file is in (Everything's three: the full name,
// the path, the filename). Found 2026-11-18 reviewing TASK-031C: a file at the root of a disk gave
// nothing on macOS and Linux (`/notes.txt` copied an empty line) and `C:` on Windows, which is not
// the root but the drive's current folder.

import { describe, expect, it } from "vitest";

import * as path from "../../src/lib/util/path";

describe("the folder a file is in", () => {
  it("the path up to the last separator, either separator", () => {
    expect(path.folderOf("C:\\Users\\ada\\notes.txt")).toBe("C:\\Users\\ada");
    expect(path.folderOf("/home/ada/notes.txt")).toBe("/home/ada");
    expect(path.folderOf("\\\\server\\share\\notes.txt")).toBe("\\\\server\\share");
  });

  it("the root itself for a file at the root of a disk", () => {
    expect(path.folderOf("/notes.txt")).toBe("/");
    expect(path.folderOf("C:\\notes.txt")).toBe("C:\\");
    expect(path.folderOf("D:/notes.txt")).toBe("D:/");
  });
});
