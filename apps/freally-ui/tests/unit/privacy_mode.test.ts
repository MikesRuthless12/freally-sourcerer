// Gemini's review, S-26: Privacy Mode lived in two places. The History panel
// set the indexer's history config only, so the app's own `privacy_mode`
// (what turns the property lens and the SQLite row peek off) stayed off; and
// the history config was not loaded at start, so every search typed before
// Options was opened was recorded with Privacy Mode on.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

const sent = vi.hoisted(() => ({ calls: [] as { cmd: string; args?: unknown }[], history: {} as Record<string, unknown> }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, args?: unknown) => {
    sent.calls.push({ cmd, args });
    if (cmd === "history_get") return sent.history;
    return null;
  })
}));

import { setIpcMock } from "../../src/lib/ipc/client";
import { historyStore, loadHistoryAndPrivacy } from "../../src/lib/stores/history.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import HistoryPanel from "../../src/components/settings/panels/HistoryPanel.svelte";

const HISTORY = {
  search_history_enabled: true,
  search_history_keep_days: 90,
  run_history_enabled: true,
  run_history_keep_days: 90,
  privacy_mode: false,
  per_lens: { filename: true, content: true, audio: true, similarity: true }
};

beforeEach(() => {
  sent.calls = [];
  sent.history = { ...HISTORY };
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    sent.calls.push({ cmd, args });
    if (cmd === "settings_set") return { ...settingsStore.state, ...(args?.patch as object) } as T;
    return null as T;
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
});

const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};

describe("Privacy Mode (S-26)", () => {
  it("the History panel's switch is the app's own Privacy Mode too", async () => {
    historyStore.cfg = { ...HISTORY };
    await settingsStore.patch({ privacy_mode: false });
    render(HistoryPanel);
    await settle();
    await fireEvent.click(screen.getByLabelText(/privacy mode/i));
    await settle();
    expect(historyStore.cfg.privacy_mode).toBe(true);
    expect(settingsStore.state.privacy_mode).toBe(true);
  });

  it("at start the history config is loaded, and the app's Privacy Mode follows it", async () => {
    sent.history = { ...HISTORY, privacy_mode: true };
    historyStore.cfg = { ...HISTORY };
    await settingsStore.patch({ privacy_mode: false });
    await loadHistoryAndPrivacy();
    expect(historyStore.cfg.privacy_mode).toBe(true);
    expect(settingsStore.state.privacy_mode).toBe(true);
    expect(sent.calls.some((c) => c.cmd === "settings_set")).toBe(true);
    expect(sent.calls.some((c) => c.cmd === "settings_apply_to_daemon")).toBe(true);
  });
});
