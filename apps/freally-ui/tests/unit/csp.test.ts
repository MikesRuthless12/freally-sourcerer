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
  app: { security: { csp: string }; windows: { additionalBrowserArgs?: string }[] };
  plugins: { updater: { endpoints: string[] } };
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

// Build 5, TASK-019: the site says "On its own the app goes online for one
// thing: to ask whether there is a newer version … A bug report is sent only
// when you choose to send one." So the window may reach nothing beyond the
// app itself: the update check runs in the shell (the updater plugin, not
// subject to this policy) against the one endpoint below, and Report, Help,
// the website and Sponsor open the person's own browser.
describe("what the app reaches on its own", () => {
  const OWN = new Set(["'self'", "'unsafe-inline'", "'wasm-unsafe-eval'", "ipc:", "http://ipc.localhost", "data:", "blob:"]);

  it("the window names no remote origin in any directive", () => {
    const remote = conf.app.security.csp
      .split(";")
      .flatMap((part) => part.trim().split(/\s+/).slice(1))
      .filter((source) => source && !OWN.has(source));
    expect(remote).toEqual([]);
  });

  it("the update check asks one endpoint, the signed release manifest", () => {
    expect(conf.plugins.updater.endpoints).toEqual([
      "https://github.com/MikesRuthless12/freally-sourcerer/releases/latest/download/latest.json",
    ]);
  });

  it("no window replaces WebView2's default arguments, which turn SmartScreen's lookups off", () => {
    // wry passes --disable-features=…msSmartScreenProtection unless a window
    // names its own arguments, which would drop it.
    expect(conf.app.windows.filter((w) => w.additionalBrowserArgs !== undefined)).toEqual([]);
  });
});
