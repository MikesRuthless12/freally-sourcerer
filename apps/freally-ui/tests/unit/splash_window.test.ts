// ⛔⛔ THE FREALLY INTRO KEEPS ONE SCHEDULE (the owner, 2026-11-17; the global rule: "a test pins
// it (its length, its sound covering it, the still under reduced motion)"). Four places count the
// same milliseconds: the scene (from its music), `Splash.svelte`, `window.css` and Rust's
// `SPLASH_MS`. If two disagree the window closes mid-intro or sits on its last frame. And the
// intro starts and ends on the icon exactly as it is, under 12 s.

import { readdirSync, readFileSync } from "node:fs";
import { join, resolve, sep } from "node:path";
import { describe, expect, it } from "vitest";

import { LEAVE_MS as KIT_LEAVE_MS, STILL_MS as KIT_STILL_MS } from "../../src/intro-kit/core/intro.js";
import { LENS, sourcererScene, type IntroMusic } from "../../src/intro-kit/scene-sourcerer/scene.js";

const SRC = resolve("src");
const CSS = readFileSync(join(SRC, "splash", "window.css"), "utf8");
const SVELTE = readFileSync(join(SRC, "splash", "Splash.svelte"), "utf8");
const RUST = readFileSync(resolve("src-tauri", "src", "splash.rs"), "utf8");
const MUSIC = JSON.parse(
  readFileSync(join(SRC, "intro-kit", "scene-sourcerer", "music.json"), "utf8")
) as IntroMusic;
const SOUND = readFileSync(join(SRC, "intro-kit", "scene-sourcerer", "intro.wav"));
const scene = sourcererScene(MUSIC);

const cssMs = (name: string) => Number(new RegExp(`--${name}:\\s*(\\d+)ms`).exec(CSS)?.[1] ?? NaN);
const constant = (name: string) => Number(new RegExp(`const ${name} = (\\d+);`).exec(SVELTE)?.[1] ?? NaN);

/** The sound's length, ms, from its WAV header: the `data` chunk over the byte rate. */
function soundMs(): number {
  let at = 12;
  let rate = 0;
  while (at < SOUND.length - 8) {
    const id = SOUND.toString("latin1", at, at + 4);
    const size = SOUND.readUInt32LE(at + 4);
    if (id === "fmt ") rate = SOUND.readUInt32LE(at + 16);
    if (id === "data") return (size / rate) * 1000;
    at += 8 + size + (size & 1);
  }
  return 0;
}

describe("the Freally intro keeps one schedule", () => {
  it("its length is the scene's, under 12 s, in the page, the stylesheet and Rust", () => {
    const play = constant("PLAY_MS");
    expect(play).toBe(scene.duration);
    expect(play).toBeLessThan(12_000);
    expect(cssMs("play-duration")).toBe(play);
    expect(constant("LEAVE_MS")).toBe(KIT_LEAVE_MS);
    expect(cssMs("leave-duration")).toBe(KIT_LEAVE_MS);
    expect(constant("STILL_MS")).toBe(KIT_STILL_MS);
    const rust = /SPLASH_MS: u64 = (\d+) \+ (\d+);/.exec(RUST);
    expect(rust, "splash.rs declares SPLASH_MS as play + leave").not.toBeNull();
    expect([Number(rust?.[1]), Number(rust?.[2])]).toEqual([play, KIT_LEAVE_MS]);
  });

  // ⛔ The owner's sound (2026-11-17): a dark trap beat on his own 808, every drum from his
  // kit, every part sampled from his library (the samples file is local; no path in the repo).
  it("its sound covers it: his 808 and his kit's drums, every part sampled", () => {
    expect(soundMs()).toBeGreaterThanOrEqual(scene.duration - 50);
    expect(soundMs()).toBeLessThan(12_000);
    const roles = MUSIC.tracks.map((track) => track.sample);
    for (const role of ["808", "hat", "snare", "clap"]) expect(roles).toContain(role);
    expect(MUSIC.tracks.filter((track) => track.sample === undefined)).toEqual([]);
  });

  it("starts and ends on the icon as it is: the lens home, nothing lifted, no field", () => {
    for (const ms of [0, scene.duration]) {
      const frame = scene.frame(ms);
      expect(frame.face.uOff).toEqual([0, 0]);
      expect(frame.face.uLift).toBe(0);
      expect(frame.face.uField).toBe(0);
      expect(frame.bloom ?? 0).toBe(0);
    }
    expect(scene.still).toBe(0);
  });

  // ⛔ No close-up (the owner, 2026-11-17, to every app: "i do not want a closeup, only for the
  // icon to stay the same size"): the icon the same size in the same place, every 25 ms.
  it("the camera stands still from the first frame to the last: no close-up", () => {
    for (let ms = 0; ms <= scene.duration; ms += 25) {
      const { camera } = scene.frame(ms);
      const at = `${ms} ms`;
      expect(camera?.scale ?? 1, at).toBe(1);
      expect(camera?.focus ?? [0.5, 0.5], at).toEqual([0.5, 0.5]);
      expect(camera?.tilt ?? 0, at).toBe(0);
      expect(camera?.shift ?? [0, 0], at).toEqual([0, 0]);
      expect(camera?.edge ?? 0, at).toBe(0);
    }
  });

  it("the lens lands on each find exactly on its beat", () => {
    const beatMs = 60_000 / MUSIC.bpm;
    for (const [i, start] of scene.findStarts.entries()) {
      expect(start).toBeCloseTo(MUSIC.leadInMs + (MUSIC.find ?? [])[i] * beatMs, 6);
      const { center, lift } = scene.lensAt(start);
      expect(lift).toBeGreaterThan(0.9);
      expect(Math.hypot(center[0] - LENS.x, center[1] - LENS.y)).toBeGreaterThan(50);
    }
  });
});

// ⛔⛔ THE INTRO TAKES NO MOUSE (the owner, 2026-11-22: "ensure that the mouse cursor doesn't change
// to the circle with the dot during the intro and that I can still click on other apps while the
// intro is going"). Its window covers the whole monitor, so it lets every click and move through
// to whatever is beneath it, never takes focus, and its page draws no ring. The release app is
// held to it in the app leg's `@intro` (the window under the screen's centre is not the intro's).
describe("the intro takes no mouse", () => {
  it("its window ignores the cursor from the moment it exists, and never takes focus", () => {
    const built = RUST.indexOf("builder.build()");
    const ignored = RUST.indexOf(".set_ignore_cursor_events(true)");
    expect(built).toBeGreaterThan(-1);
    expect(ignored, "set_ignore_cursor_events(true) on the intro's window").toBeGreaterThan(built);
    // before anything else is done with it
    expect(ignored).toBeLessThan(RUST.indexOf(".set_size("));
    expect(RUST).toContain(".focused(false)");
    expect(RUST).toContain(".focusable(false)");
  });

  it("its page mounts no cursor kit: the pointer over it is the system's", () => {
    const entry = readFileSync(join(SRC, "splash", "entry.ts"), "utf8");
    expect(entry).not.toMatch(/cursor-kit|mountCursor/);
  });
});

// ⛔⛔ THE INTRO FIRST, THEN THE APP (the owner, 2026-11-18: "it should be the intro, then the app
// opens, not open the app and the intro at the same time"; "every app should do the same"). The
// app's window is built hidden and shown by `splash::hand_over`, which closes the intro first. A
// door that shows the window without asking the intro (the global hotkey, a link to the app)
// would open the app behind it: each goes through `splash::bring_forward`. The release app is
// held to it in the app leg's `@intro` and `@intro-hotkey`.
describe("the intro first, then the app", () => {
  const shell = resolve("src-tauri", "src");
  const rust = (dir: string): string[] =>
    readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
      entry.isDirectory()
        ? rust(join(dir, entry.name))
        : entry.name.endsWith(".rs")
          ? [join(dir, entry.name)]
          : []
    );

  it("only the intro's own module shows the app's window", () => {
    const shows = rust(shell)
      .filter((file) => !file.endsWith(`${sep}splash.rs`))
      .flatMap((file) =>
        readFileSync(file, "utf8")
          .split(/\r?\n/)
          .flatMap((line, i) =>
            /^\s*\/\//.test(line) || !/\.(show|set_focus|unminimize)\(\)/.test(line)
              ? []
              : [`${file.slice(shell.length + 1)}:${i + 1}`]
          )
      );
    expect(shows).toEqual([]);
  });

  it("the hotkey and a link bring the app forward through the intro", () => {
    for (const door of ["hotkey.rs", "url_protocol.rs"])
      expect(readFileSync(join(shell, door), "utf8"), door).toContain("splash::bring_forward(");
    expect(RUST).toMatch(/pub fn bring_forward[^(]*\([^)]*\)[^{]*\{\s*hand_over\(/);
  });
});
