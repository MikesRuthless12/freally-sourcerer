// Build 4 (found by the app leg, 2026-11-17): the audio and video preview
// could not play in the release app. The player reads the file's bytes and
// plays them from a `blob:` URL; the app's Content Security Policy had no
// `media-src`, so media fell back to `default-src`, which names no `blob:`,
// and WebView2 refused it ("violates the following Content Security Policy
// directive"). Pinned here: media from the page itself and its own blobs,
// and from nowhere else.

import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const conf = JSON.parse(readFileSync(resolve("src-tauri/tauri.conf.json"), "utf8")) as {
  app: { security: { csp: string } };
};
const directive = (name: string): string[] | null =>
  conf.app.security.csp
    .split(";")
    .map((part) => part.trim().split(/\s+/))
    .find(([key]) => key === name)
    ?.slice(1) ?? null;

describe("the app's Content Security Policy", () => {
  it("lets the preview play what it has read: media from the page and its own blobs", () => {
    expect(directive("media-src")).toEqual(["'self'", "blob:"]);
  });

  it("still names no remote origin for scripts", () => {
    expect(directive("script-src")).toEqual(["'self'", "'wasm-unsafe-eval'"]);
  });
});
