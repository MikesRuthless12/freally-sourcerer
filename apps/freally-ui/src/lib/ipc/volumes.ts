// Through the client, so a test can answer for the shell (`setIpcMock`).
import { call as invoke } from "./client";
import type { CatalogInfo, VolumeInfo, VolumeUpdate } from "./types";

export async function list(): Promise<VolumeInfo[]> {
  return invoke<VolumeInfo[]>("volumes_list");
}

/** SRC-M14 — every device indexed, including unplugged ones. */
export async function catalogs(): Promise<CatalogInfo[]> {
  return invoke<CatalogInfo[]>("catalogs_list");
}

/** Build 13 (TASK-069): a catalogue named by a person; the drive's label no longer replaces it. */
export async function renameCatalog(id: string, name: string): Promise<void> {
  return invoke<void>("catalogs_rename", { id, name });
}

/** Build 13 (TASK-069): how many files a catalogue holds, and their bytes. */
export async function catalogStats(id: string): Promise<{ files: number; bytes: number }> {
  return invoke<{ files: number; bytes: number }>("catalogs_stats", { id });
}

/** Build 13 (TASK-069): a catalogue whose drive is not plugged in, forgotten; how many rows went. */
export async function forgetCatalog(id: string): Promise<{ forgotten: number }> {
  return invoke<{ forgotten: number }>("catalogs_forget", { id });
}

export async function update(payload: VolumeUpdate): Promise<void> {
  return invoke<void>("volumes_update", { update: payload });
}

export async function recreateJournal(id: string): Promise<void> {
  return invoke<void>("volumes_recreate_journal", { id });
}

export async function resetStream(id: string): Promise<void> {
  return invoke<void>("volumes_reset_stream", { id });
}

export async function upgradeFanotify(): Promise<void> {
  return invoke<void>("volumes_upgrade_fanotify");
}

export async function remove(id: string): Promise<void> {
  return invoke<void>("volumes_remove", { id });
}
