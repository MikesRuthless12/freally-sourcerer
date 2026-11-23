import { afterEach, describe, expect, it } from "vitest";
import { flushSync } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { followLanguage, trayLabels } from "../../src/lib/tray.svelte";

// Build 11 (TASK-061A): the tray icon's menu is in the person's language. The app has no Fluent of
// its own, so the first window's page tells it the words, and again when the language changes.
describe("the tray icon's menu words", () => {
  let stop = () => {};
  afterEach(() => {
    stop();
    setIpcMock(null);
    settingsStore.state.locale = "en";
  });

  it("are the app's own words for each item", () => {
    settingsStore.state.locale = "en";
    expect(trayLabels()).toEqual({
      show: "Show Freally Sourcerer",
      new_window: "New Search Window",
      options: "Options…",
      exit: "Exit"
    });
  });

  it("reach the app at once, and again in the language chosen", () => {
    const sent: unknown[] = [];
    setIpcMock(async <T>(cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "tray_labels") sent.push(args?.labels);
      return null as T;
    });
    settingsStore.state.locale = "en";
    stop = followLanguage();
    flushSync();
    expect(sent).toHaveLength(1);
    expect((sent[0] as { show: string }).show).toBe("Show Freally Sourcerer");

    settingsStore.state.locale = "de";
    flushSync();
    expect(sent).toHaveLength(2);
    expect((sent[1] as { show: string }).show).toBe("Freally Sourcerer anzeigen");
  });
});
