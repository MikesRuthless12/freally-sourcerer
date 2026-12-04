import * as ipc from "../ipc/history";
import { settingsStore } from "./settings.svelte";
import type { HistoryConfig, HistoryUpdate } from "../ipc/types";

const DEFAULT: HistoryConfig = {
  search_history_enabled: true,
  search_history_keep_days: 90,
  run_history_enabled: true,
  run_history_keep_days: 90,
  privacy_mode: false,
  per_lens: { filename: true, content: true, audio: true, similarity: true }
};

class HistoryStore {
  cfg = $state<HistoryConfig>({ ...DEFAULT });
  snapshotCfg: HistoryConfig = { ...DEFAULT };
  loaded = $state(false);

  async hydrate() {
    try {
      this.cfg = await ipc.get();
    } catch (e) {
      console.warn("[history] hydrate failed:", e);
    }
    this.loaded = true;
  }

  snapshot() {
    this.snapshotCfg = JSON.parse(JSON.stringify(this.cfg));
  }
  rollback() {
    this.cfg = JSON.parse(JSON.stringify(this.snapshotCfg));
  }

  async patch(p: HistoryUpdate) {
    this.cfg = { ...this.cfg, ...p };
  }

  async clear() {
    await ipc.clear();
  }

  async flush(): Promise<void> {
    await ipc.set(this.cfg);
    this.snapshotCfg = JSON.parse(JSON.stringify(this.cfg));
  }

  async reset(): Promise<void> {
    this.cfg = { ...DEFAULT };
    await ipc.set(this.cfg);
  }
}

export const historyStore = new HistoryStore();

/// At start, before any search is taken: the history config loaded (it was
/// only loaded when Options opened, so a search typed first was recorded with
/// Privacy Mode on), and the app's own Privacy Mode brought into line with it
/// and told to the indexer (Gemini's review, S-26).
export async function loadHistoryAndPrivacy(): Promise<void> {
  await historyStore.hydrate();
  const privacy = historyStore.cfg.privacy_mode;
  if (settingsStore.state.privacy_mode !== privacy) {
    await settingsStore.save({ privacy_mode: privacy });
    await settingsStore.applyToDaemon();
  }
}
