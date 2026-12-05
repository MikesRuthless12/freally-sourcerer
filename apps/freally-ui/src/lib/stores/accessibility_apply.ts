/**
 * Settings ▸ Accessibility, applied (the owner, 2026-12-04: really good
 * accessibility in every app). The logic is the UI kit's (`ui-kit/a11y.js`,
 * synced, never edited here): `data-color-vision`, `data-contrast` and
 * `data-reduce-motion` on `<html>`, and the text size as the page's zoom.
 * Called when the settings load, after Apply or OK, and on Cancel (which puts
 * back what was stored). "system" follows the OS, live.
 */
import {
  applyAccessibility,
  resolveAccessibility,
  watchSystemAccessibility,
} from "../../ui-kit/a11y.js";
import type { AccessibilitySettings } from "../../ui-kit/a11y";
import type { SettingsState } from "../ipc/types";

let current: Partial<AccessibilitySettings> = {};
let stopWatching: (() => void) | null = null;

export function applyAccessibilityFromSettings(
  state: Pick<SettingsState, "color_vision" | "contrast" | "reduce_motion" | "text_scale">,
): void {
  if (typeof document === "undefined") return;
  current = {
    colorVision: state.color_vision,
    contrast: state.contrast,
    reduceMotion: state.reduce_motion,
    textScale: state.text_scale,
  };
  applyAccessibility(resolveAccessibility(current));
  if (!stopWatching && typeof window !== "undefined" && typeof window.matchMedia === "function") {
    stopWatching = watchSystemAccessibility(() => applyAccessibility(resolveAccessibility(current)));
  }
}
