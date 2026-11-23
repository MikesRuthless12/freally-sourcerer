// Build 10 (TASK-056): File › New Search Window opens windows labelled `search-1`, `search-2`, …;
// the first window (`main`) keeps the global hotkey and `freally://` links. Pinned here: the role
// read from a label, and `main` wherever no window can be asked.

import { describe, expect, it } from "vitest";

import { SEARCH_WINDOW_PREFIX, roleOf, windowRole } from "../../src/lib/window_role";

describe("which window a page is in", () => {
  it("a search window by its label, every other window the first", () => {
    expect(SEARCH_WINDOW_PREFIX).toBe("search-");
    expect(roleOf("search-1")).toBe("search");
    expect(roleOf("search-12")).toBe("search");
    expect(roleOf("main")).toBe("main");
    expect(roleOf("splash")).toBe("main");
  });

  it("the first, where no window can be asked", () => {
    expect(windowRole()).toBe("main");
  });
});
