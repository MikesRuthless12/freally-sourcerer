// ⛔ The playbook's hardware, in Svelte 5 (Build 5.9, TASK-027): each control stays the native thing
// underneath (its role, its keys, its value), drawn with the renders. Ported input for input from
// Freally Oscillate's `src/components/hardware/hardware.test.tsx` and `art.test.ts`, for the pieces
// this app draws: the command key and the slider, and every layer's token in both themes.

import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet, flushSync } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import dark from "../../public/ui/hardware/dark/hardware.json";
import light from "../../public/ui/hardware/light/hardware.json";
import manifest from "../../public/ui/hardware/manifest.json";
import { art, artProperty, BUTTON, FRAME_MS, rowPosition, share, SLIDER } from "../../src/components/hardware/art";
import HardButton from "../../src/components/hardware/HardButton.svelte";
import Range from "../../src/components/hardware/Range.svelte";
import { theme } from "./tokens.parse";

/** Under reduced motion or not, as the OS says. */
function motion(reduced: boolean) {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: reduced && query.includes("prefers-reduced-motion"),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {}
  }));
}

const label = (words: string) => createRawSnippet(() => ({ render: () => `<span>${words}</span>` }));
const key = () => screen.getByTestId("key");
const frame = () => key().getAttribute("data-frame");
/** Time passing, and what it changed drawn. */
const after = (ms: number) => {
  vi.advanceTimersByTime(ms);
  flushSync();
};

describe("the command key", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    motion(false);
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("is a real button: it clicks and takes the keyboard", async () => {
    const onclick = vi.fn();
    render(HardButton, { props: { "data-testid": "key", onclick, children: label("Send") } });
    const button = screen.getByRole("button", { name: "Send" });
    await fireEvent.click(button);
    expect(onclick).toHaveBeenCalledTimes(1);
    expect(button.tagName).toBe("BUTTON");
    expect(button.getAttribute("type")).toBe("button");
  });

  it("⛔ is one key: one class, whatever a caller would add", () => {
    render(HardButton, { props: { "data-testid": "key", children: label("Send") } });
    expect(key().className).toBe("freally-hard-button");
  });

  it("keeps a caller's own test id and attributes", () => {
    render(HardButton, { props: { "data-testid": "theirs", "aria-pressed": true, title: "Hint", children: label("Radar") } });
    const theirs = screen.getByTestId("theirs");
    expect(theirs.getAttribute("aria-pressed")).toBe("true");
    expect(theirs.getAttribute("title")).toBe("Hint");
  });

  it("wears the rendered key, three slices of one atlas", () => {
    const { container } = render(HardButton, { props: { "data-testid": "key", children: label("Send") } });
    const slices = container.querySelectorAll<HTMLElement>(".freally-hard-button-face > span");
    expect(slices).toHaveLength(3);
    for (const slice of slices) expect(slice.style.backgroundImage).toBe(art(BUTTON.atlas));
    expect(container.querySelector(".freally-hard-button-face")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("plays the cap down with its bloom, holds, and plays it back", async () => {
    render(HardButton, { props: { "data-testid": "key", children: label("Send") } });
    await fireEvent.pointerEnter(key());
    expect(frame()).toBe("hover");
    await fireEvent.pointerDown(key(), { button: 0 });
    after(FRAME_MS * 3);
    expect(frame()).toBe("press2");
    await fireEvent.pointerUp(key());
    after(FRAME_MS);
    expect(frame()).toBe("press4");
    after(FRAME_MS * 3);
    expect(frame()).toBe("hover");
  });

  it("lets go when the pointer leaves held, or the press is cancelled", async () => {
    render(HardButton, { props: { "data-testid": "key", children: label("Stop") } });
    await fireEvent.pointerDown(key(), { button: 0 });
    await fireEvent.pointerLeave(key());
    after(FRAME_MS * 8);
    expect(key().getAttribute("data-held")).toBe("false");
    expect(frame()).toBe("rest");
    await fireEvent.pointerDown(key(), { button: 0 });
    await fireEvent.pointerCancel(key());
    after(FRAME_MS * 8);
    expect(key().getAttribute("data-held")).toBe("false");
  });

  it("⛔ lets go when it loses the keyboard while held", async () => {
    render(HardButton, { props: { "data-testid": "key", children: label("Open folder") } });
    await fireEvent.keyDown(key(), { key: "Enter" });
    expect(key().getAttribute("data-held")).toBe("true");
    await fireEvent.blur(key());
    after(FRAME_MS * 8);
    expect(key().getAttribute("data-held")).toBe("false");
    expect(frame()).toBe("rest");
  });

  it("⛔ lets go when the window loses focus while held", async () => {
    render(HardButton, { props: { "data-testid": "key", children: label("Send") } });
    await fireEvent.pointerDown(key(), { button: 0 });
    expect(key().getAttribute("data-held")).toBe("true");
    window.dispatchEvent(new Event("blur"));
    after(FRAME_MS * 8);
    expect(key().getAttribute("data-held")).toBe("false");
  });

  it("still calls a caller's own blur handler", async () => {
    const onblur = vi.fn();
    render(HardButton, { props: { "data-testid": "key", onblur, children: label("Send") } });
    await fireEvent.blur(key());
    expect(onblur).toHaveBeenCalledTimes(1);
  });

  it("under reduced motion keeps the press without the bloom", async () => {
    motion(true);
    render(HardButton, { props: { "data-testid": "key", children: label("Send") } });
    await fireEvent.pointerDown(key(), { button: 0 });
    after(FRAME_MS * 6);
    expect(frame()).toBe("rest");
    expect(key().getAttribute("data-held")).toBe("true");
    await fireEvent.pointerUp(key());
    expect(key().getAttribute("data-held")).toBe("false");
  });

  it("reads the render's frames: one column, rest first", () => {
    expect(BUTTON.frames[0]).toBe("rest");
    expect(BUTTON.frames).toHaveLength(8);
    expect(rowPosition(0)).toBe("0%");
    expect(rowPosition(BUTTON.frames.length - 1)).toBe("100%");
  });
});

describe("a disabled command key", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    motion(false);
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("⛔ shows no hover, no press and no bloom, and reaches no handler", async () => {
    const handler = vi.fn();
    render(HardButton, {
      props: {
        "data-testid": "key",
        disabled: true,
        onpointerenter: handler,
        onpointerdown: handler,
        onpointerup: handler,
        onclick: handler,
        children: label("Export")
      }
    });
    await fireEvent.pointerEnter(key());
    expect(frame()).toBe("rest");
    await fireEvent.pointerDown(key(), { button: 0 });
    after(FRAME_MS * 10);
    expect(frame()).toBe("rest");
    expect(key().getAttribute("data-held")).toBe("false");
    await fireEvent.pointerUp(key());
    await fireEvent.click(key());
    expect(handler).not.toHaveBeenCalled();
  });

  it("⛔ a key disabled while hovered or held goes back to rest", async () => {
    const view = render(HardButton, { props: { "data-testid": "key", disabled: false, children: label("Export") } });
    await fireEvent.pointerEnter(key());
    await fireEvent.pointerDown(key(), { button: 0 });
    after(FRAME_MS * 10);
    expect(frame()).not.toBe("rest");
    await view.rerender({ disabled: true });
    expect(frame()).toBe("rest");
    expect(key().getAttribute("data-held")).toBe("false");
  });
});

describe("the slider", () => {
  afterEach(() => cleanup());

  it("lights its groove up to the value, as a share of its range", () => {
    expect(share(-60, -60, 0)).toBe(0);
    expect(share(-15, -60, 0)).toBe(0.75);
    expect(share(0, -60, 0)).toBe(1);
    // out of range, or no range at all, never past the ends
    expect(share(9, 0, 4)).toBe(1);
    expect(share(-1, 0, 4)).toBe(0);
    expect(share(3, 3, 3)).toBe(0);
    expect(share(Number.NaN, 0, 4)).toBe(0);
  });

  it("is still the native range input, wearing the rendered thumb", async () => {
    const onchange = vi.fn();
    render(Range, { props: { "aria-label": "Level", min: -60, max: 0, value: -15, onchange } });
    const slider = screen.getByRole("slider", { name: "Level" });
    expect(slider.getAttribute("type")).toBe("range");
    expect(slider.className).toBe("freally-hard-range");
    expect(slider.style.getPropertyValue("--range-ratio")).toBe("0.75");
    expect(slider.style.getPropertyValue("--range-thumb")).toBe(art(SLIDER.thumb.file));
    await fireEvent.change(slider, { target: { value: "-30" } });
    expect(onchange).toHaveBeenCalled();
  });
});

describe("the hardware set in both themes", () => {
  const layers = [...new Set(manifest.files.map((file) => file.path.split("/")[1]!).filter((name) => name.endsWith(".webp")))].sort();

  it("has the same anchors in both variants: only the ground they were lit on differs", () => {
    const strip = ({ bg: _bg, variant: _variant, ...rest }: Record<string, unknown>) => rest;
    expect(dark.variant).toBe("dark");
    expect(light.variant).toBe("light");
    expect(strip(light)).toEqual(strip(dark));
  });

  it.each(layers)("%s: the dark render in the dark theme, the light one in the light", (file) => {
    const token = artProperty(file);
    expect(art(file)).toBe(`var(${token})`);
    expect(theme("dark").get(token)).toBe(`url('/ui/hardware/dark/${file}')`);
    expect(theme("light").get(token)).toBe(`url('/ui/hardware/light/${file}')`);
  });

  it("declares no layer the copy does not have", () => {
    const named = [...theme("dark").keys()].filter((name) => name.startsWith("--hw-art-"));
    expect(named.sort()).toEqual(layers.map(artProperty).sort());
  });
});
