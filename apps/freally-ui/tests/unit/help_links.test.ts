// The Help menu's links (Build 4, TASK-031C). Found 2026-11-16: every one
// pointed at the GitHub wiki of a private repository, which no one but the
// owner can open. They go to the documentation on the public site.

import { describe, expect, it, vi } from "vitest";

const opened: string[] = [];
vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: async (url: string) => {
    opened.push(url);
  }
}));

import { HELP_URLS, openHelp } from "../../src/lib/help_links";

describe("a Help item", () => {
  // ⛔ Found 2026-11-16: Help went through `files_open`, which opens only a
  // file the current search found, so it refused every link and the Help menu
  // opened nothing at all.
  it("opens its page in the browser, through the opener", async () => {
    opened.length = 0;
    await openHelp("help.search_syntax");
    expect(opened).toEqual([HELP_URLS["help.search_syntax"]]);
  });

  it("refuses an item it has no page for", async () => {
    await expect(openHelp("help.nothing")).rejects.toThrow(/no page/);
  });
});

const SITE = "https://freallyproducts.com/freally-sourcerer/";

describe("the Help menu's links", () => {
  it("open the public documentation, never the private repository", () => {
    for (const [id, url] of Object.entries(HELP_URLS)) {
      if (id === "help.sponsor") continue; // the owner's Open decision 18
      expect(url.startsWith(SITE), `${id}: ${url}`).toBe(true);
      expect(url, id).not.toMatch(/github\.com\/MikesRuthless12\/freally-sourcerer/);
    }
  });

  it("each topic opens its own section of the documentation", () => {
    expect(HELP_URLS["help.help"]).toBe(`${SITE}documentation.html`);
    expect(HELP_URLS["help.search_syntax"]).toBe(`${SITE}documentation.html#syntax`);
    expect(HELP_URLS["help.regex_syntax"]).toBe(`${SITE}documentation.html#syntax-modes`);
    expect(HELP_URLS["help.audio_modifier_reference"]).toBe(`${SITE}documentation.html#lenses`);
    expect(HELP_URLS["help.similarity_modifier_reference"]).toBe(`${SITE}documentation.html#lenses`);
    expect(HELP_URLS["help.command_line_options"]).toBe(`${SITE}documentation.html#cli`);
    expect(HELP_URLS["help.website"]).toBe(SITE);
  });
});
