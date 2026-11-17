// Build 4 (the owner's screenshot, 2026-11-17): opening Options › Fonts &
// Colors popped a browser permission prompt, "http://tauri.localhost wants to
// use the fonts on your computer". The panel asked the webview for the
// installed fonts (`window.queryLocalFonts()`), and the webview asks the
// person. Pinned: the panel never asks the webview; the app lists the fonts.

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, waitFor } from "@testing-library/svelte";

import FontsAndColorsPanel from "../../src/components/settings/panels/FontsAndColorsPanel.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";

afterEach(() => {
  cleanup();
  setIpcMock(null);
  delete (window as unknown as { queryLocalFonts?: unknown }).queryLocalFonts;
});

describe("Options › Fonts & Colors", () => {
  it("lists the installed fonts without a browser prompt", async () => {
    const prompt = vi.fn(async () => [{ family: "Prompted Sans" }]);
    (window as unknown as { queryLocalFonts: typeof prompt }).queryLocalFonts = prompt;
    setIpcMock(async (cmd) => (cmd === "fonts_installed" ? ["Arial", "Zed Grotesk"] : null));

    const { container } = render(FontsAndColorsPanel);
    const families = () =>
      [...container.querySelectorAll<HTMLOptionElement>("#fc-font option")].map((o) => o.value);
    await waitFor(() => expect(families()).toContain("Zed Grotesk"));
    expect(families()[0]).toBe("default");
    expect(prompt).not.toHaveBeenCalled();
  });

  it("keeps its own short list where the app cannot ask the system", async () => {
    setIpcMock(async (cmd) => (cmd === "fonts_installed" ? [] : null));
    const { container } = render(FontsAndColorsPanel);
    await new Promise((resolve) => setTimeout(resolve, 0));
    const families = [...container.querySelectorAll<HTMLOptionElement>("#fc-font option")].map((o) => o.value);
    expect(families).toContain("Segoe UI");
  });
});
