// Build 5, TASK-017: property names in every language. They were derived
// from their keys (`aspect-ratio` → "Aspect ratio") in all eighteen, so a
// German person read English column names, and `iso` read "Iso".

import { afterEach, describe, expect, it } from "vitest";

import { SUPPORTED_LOCALES, bundleFor } from "../../src/lib/i18n/bundle";
import { PROPERTIES, propertyLabel } from "../../src/lib/properties";
import { settingsStore } from "../../src/lib/stores/settings.svelte";

afterEach(async () => {
  await settingsStore.patch({ locale: "en" });
});

describe("property names", () => {
  it("are names, not keys, in English", () => {
    expect(propertyLabel("iso")).toBe("ISO");
    expect(propertyLabel("icc-profile")).toBe("ICC profile");
    expect(propertyLabel("mail-to")).toBe("To");
  });

  it("are in the person's language", async () => {
    await settingsStore.patch({ locale: "de" });
    expect(propertyLabel("width")).toBe("Breite");
    await settingsStore.patch({ locale: "ja" });
    expect(propertyLabel("camera-model")).toBe("カメラのモデル");
  });

  it("every property has a name in every language", () => {
    const missing: string[] = [];
    for (const locale of SUPPORTED_LOCALES)
      for (const p of PROPERTIES)
        if (!bundleFor(locale).getMessage(`property-${p.key}`)?.value) missing.push(`${locale}: ${p.key}`);
    expect(missing).toEqual([]);
  });

  it("a key with no name still reads as words", () => {
    expect(propertyLabel("some-new-thing")).toBe("Some new thing");
  });
});
