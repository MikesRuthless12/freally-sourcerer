import { expect, found, test } from "./window";

/**
 * The search bar over the leg's own folder: what a query finds, by name, by
 * modifier, and through each lens — on the real indexer, the real query
 * engine, the real extractors. Every query here names `srcfx-` so it answers
 * only from the leg's files.
 */

test("a file is found by part of its name @search-name", async ({ window: page }) => {
  expect(await found(page, "srcfx-notes")).toEqual(["srcfx-notes-alpha.txt"]);
  // and the count in the status bar says so
  await expect(page.getByTestId("result-count")).toContainText("1");
});

test("a modifier narrows by extension @search-modifier", async ({ window: page }) => {
  expect(await found(page, "srcfx ext:png")).toEqual(["srcfx-tall-photo.png", "srcfx-wide-photo.png"]);
});

test("the audio lens answers length: from the sound itself @audio-lens", async ({ window: page }) => {
  // The tones by name: the leg's song (Build 6) and sample pad are short too.
  expect(await found(page, "srcfx-tone length:>3:00")).toEqual(["srcfx-tone-long.wav"]);
  expect(await found(page, "srcfx-tone length:<0:10")).toEqual(["srcfx-tone-3s.wav"]);
});

test("the property lens answers width: and orientation: from the picture's header @property-lens", async ({
  window: page
}) => {
  expect(await found(page, "srcfx width:>1500")).toEqual(["srcfx-wide-photo.png"]);
  expect(await found(page, "srcfx orientation:portrait")).toEqual(["srcfx-tall-photo.png"]);
});

test("a document's headers answer author:, title: and page-count: (PDF and Word) @property-documents", async ({
  window: page
}) => {
  // Build 5, TASK-013: the PDF's `/Info` and the Word file's core.xml and
  // app.xml, read without a page rendered.
  expect(await found(page, "srcfx author:lovelace")).toEqual(["srcfx-engine-notes.docx", "srcfx-engine-notes.pdf"]);
  expect(await found(page, "srcfx page-count:2")).toEqual(["srcfx-engine-notes.pdf"]);
  expect(await found(page, "srcfx page-count:>3")).toEqual(["srcfx-engine-notes.docx"]);
  expect(await found(page, "srcfx title:analytical")).toEqual(["srcfx-engine-notes.pdf"]);
});

test("a program's headers answer binary-type: and signature: @property-programs", async ({ window: page }) => {
  // Build 5, TASK-014: the machine type from the PE header; no signature
  // in either, so neither is ever called `valid`.
  expect(await found(page, "srcfx binary-type:arm64")).toEqual(["srcfx-arm-tool.exe"]);
  expect(await found(page, "srcfx binary-type:x64")).toEqual(["srcfx-x64-tool.exe"]);
  expect(await found(page, "srcfx signature:unsigned")).toEqual(["srcfx-arm-tool.exe", "srcfx-x64-tool.exe"]);
  expect(await found(page, "srcfx signature:valid")).toEqual([]);
});

test("an archive's directory and a shortcut's target answer entry-count: and broken-link: @property-archives", async ({
  window: page
}) => {
  // Build 5, TASK-015: counted from the zip's directory, nothing extracted;
  // the launcher's program is a local path that is not there.
  expect(await found(page, "srcfx entry-count:3")).toEqual(["srcfx-bundle.zip"]);
  expect(await found(page, "srcfx encrypted-archive:false")).toEqual(["srcfx-bundle.zip"]);
  expect(await found(page, "srcfx broken-link:")).toEqual(["srcfx-old-launcher.desktop"]);
});

test("a message's headers answer from: and attachment-count: @property-mail", async ({ window: page }) => {
  // Build 5, TASK-016: the headers and the attachment's part, its bytes
  // never decoded. (`author:` stays the documents': the message is not one.)
  expect(await found(page, "srcfx from:lovelace")).toEqual(["srcfx-engine-letter.eml"]);
  expect(await found(page, "srcfx attachment-count:1")).toEqual(["srcfx-engine-letter.eml"]);
});

test("a song's tags answer artist:, album:, title:, genre:, year: and track: @property-music", async ({
  window: page
}) => {
  // Build 6, TASK-034: an MP3's ID3 tag, read from the header, never decoded.
  const song = ["srcfx-note-g.mp3"];
  expect(await found(page, "srcfx artist:lovelace")).toEqual(song);
  expect(await found(page, "srcfx album:analytical")).toEqual(song);
  // A quoted value keeps its space (found by the task's own test).
  expect(await found(page, 'srcfx title:"note g"')).toEqual(song);
  // ID3v1's numbered genre, (17), reads as its name.
  expect(await found(page, "srcfx genre:rock")).toEqual(song);
  expect(await found(page, "srcfx year:1843")).toEqual(song);
  expect(await found(page, "srcfx track:7")).toEqual(song);
  expect(await found(page, "srcfx composer:babbage")).toEqual(song);
  expect(await found(page, "srcfx artist:babbage")).toEqual([]);
});

test("what the audio lens measures answers peak: and channels:, the header bit-depth: @audio-peak-channels", async ({
  window: page
}) => {
  // Build 6, TASK-036A: both tones are mono at half scale (about -6 dBFS);
  // the 3 s one is 16-bit, the long one 8-bit.
  const tones = ["srcfx-tone-3s.wav", "srcfx-tone-long.wav"];
  expect((await found(page, "srcfx-tone channels:1")).sort()).toEqual(tones);
  expect(await found(page, "srcfx-tone channels:2")).toEqual([]);
  expect((await found(page, "srcfx-tone peak:<-3")).sort()).toEqual(tones);
  expect(await found(page, "srcfx-tone peak:>-3")).toEqual([]);
  expect(await found(page, "srcfx-tone bit-depth:16")).toEqual(["srcfx-tone-3s.wav"]);
  expect(await found(page, "srcfx-tone bit-depth:8")).toEqual(["srcfx-tone-long.wav"]);
});

test("a sample pack's chunks answer loop:, root-note:, tempo: and beats: @property-sample-pack", async ({
  window: page
}) => {
  // Build 6, TASK-036B: a WAV's `smpl` and `acid` chunks, after its audio.
  const pad = ["srcfx-pad-loop.wav"];
  expect(await found(page, "srcfx loop:yes")).toEqual(pad);
  // ⛔ and the status bar counts that one row, never every `srcfx` name (found 2026-11-18 filming
  // the syntax clip: one row and "21 results")
  await expect(page.getByTestId("result-count")).toHaveText(/(?<!\d)1\W* result\b/);
  expect(await found(page, "srcfx root-note:c4")).toEqual(pad);
  expect(await found(page, "srcfx tempo:128")).toEqual(pad);
  expect(await found(page, "srcfx beats:8")).toEqual(pad);
  // The plain tones carry no chunk, so they are neither loops nor one-shots.
  expect(await found(page, "srcfx loop:no")).toEqual([]);
});

test("a video's duration answers property:duration @video-duration", async ({ window: page }) => {
  // twelve seconds: under a minute, and not over one
  expect(await found(page, "srcfx ext:mp4 property:duration<60")).toEqual(["srcfx-clip.mp4"]);
  expect(await found(page, "srcfx ext:mp4 property:duration>60")).toEqual([]);
});
