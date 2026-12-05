/**
 * Settings ▸ Accessibility (2026-12-05): a panel of its own, kept by Apply or OK
 * like every other, and applied to the window from the UI kit's logic.
 */
import { afterEach, describe, expect, it } from "vitest";
import { applyAccessibilityFromSettings } from "../../src/lib/stores/accessibility_apply";
import { PANEL_IDS } from "../../src/lib/stores/settings_dialog.svelte";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = () => document.documentElement;
const standard = { color_vision: "none", contrast: "normal", reduce_motion: "off", text_scale: 1 } as const;

afterEach(() => applyAccessibilityFromSettings(standard));

describe("Settings ▸ Accessibility", () => {
  it("is a panel of its own, with its four choices", () => {
    expect(PANEL_IDS).toContain("general.accessibility");
    const store = readFileSync(resolve(__dirname, "../../src/lib/stores/settings.svelte.ts"), "utf8");
    expect(store).toMatch(/"general\.accessibility": \["color_vision", "contrast", "reduce_motion", "text_scale"\]/);
  });

  it("writes the colour vision, the contrast, the motion and the zoom on the window", () => {
    applyAccessibilityFromSettings({ color_vision: "blue-yellow", contrast: "high", reduce_motion: "on", text_scale: 1.25 });
    expect(root().getAttribute("data-color-vision")).toBe("blue-yellow");
    expect(root().getAttribute("data-contrast")).toBe("high");
    expect(root().getAttribute("data-reduce-motion")).toBe("true");
    expect(root().style.zoom).toBe("1.25");
  });

  it("back to standard: no remap, normal contrast, 100 %", () => {
    applyAccessibilityFromSettings(standard);
    expect(root().hasAttribute("data-color-vision")).toBe(false);
    expect(root().getAttribute("data-contrast")).toBe("normal");
    expect(root().style.zoom).toBe("");
  });

  it("every language names the panel and its choices", () => {
    for (const lang of ["ar", "de", "en", "es", "fr", "hi", "id", "it", "ja", "ko", "nl", "pl", "pt-BR", "ru", "tr", "uk", "vi", "zh-CN"]) {
      const ftl = readFileSync(resolve(__dirname, `../../../../locales/${lang}/freally.ftl`), "utf8");
      for (const key of ["settings-node-accessibility", "a11y-color-vision", "a11y-contrast", "a11y-motion", "a11y-text-size"]) {
        expect(ftl, `${lang}: ${key}`).toMatch(new RegExp(`^${key} = [^ ]`, "m"));
      }
    }
  });
});
