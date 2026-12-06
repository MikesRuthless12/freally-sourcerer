// Build 13 (TASK-071): another PC's Sourcerer, searched from this window (Tools › Connect to
// Another Sourcerer…), and the PCs remembered (Options › Other PCs). The app keeps the
// connection, the remembered PCs and their tokens (`src-tauri/src/remote.rs`); the page never
// holds a token past the dialog it was pasted in.

import * as ipc from "../ipc/remote";
import type { KnownPc, RemoteError, RemoteRow } from "../ipc/remote";
import type { QueryHit } from "../ipc/types";
import { t } from "../i18n/t";
import { extensionOf } from "../util/path";

class RemoteStore {
  /** The PC this window searches; null while it searches this one. */
  active = $state<KnownPc | null>(null);
  known = $state<KnownPc[]>([]);

  async hydrate() {
    try {
      [this.active, this.known] = await Promise.all([ipc.active(), ipc.known()]);
    } catch (e) {
      console.warn("[remote] hydrate failed:", e);
    }
  }

  async connect(address: string, token: string, fingerprint: string) {
    this.active = await ipc.connect(address, token, fingerprint);
    this.known = await ipc.known();
  }

  async disconnect() {
    await ipc.disconnect();
    this.active = null;
  }

  async forget(address: string) {
    this.known = await ipc.forget(address);
    this.active = await ipc.active();
  }

  // Options › Other PCs: Forget acts at once, so there is nothing to apply or undo.
  snapshot() {}
  rollback() {}
  async flush(): Promise<void> {}
}

export const remoteStore = new RemoteStore();

/** A row another PC found, as a result row here, badged with that PC's name. */
export function remoteHit(row: RemoteRow, pc: string): QueryHit {
  const ext = row.folder ? "" : extensionOf(row.name).toLowerCase();
  return {
    file_id: `remote:${row.path}`,
    lens: "filename",
    name: row.name,
    path: row.path,
    ext,
    size: row.size,
    modified_ms: row.modified_ms,
    type: row.folder ? "FOLDER" : ext ? ext.toUpperCase() : "FILE",
    score: 1,
    attrs: row.folder ? 0x10 : 0,
    remote: pc
  };
}

/** What went wrong, in the person's language. */
export function remoteErrorText(e: unknown): string {
  const err = e as Partial<RemoteError> | null;
  const detail = err?.detail ?? String(e);
  switch (err?.kind) {
    case "address":
      return t("connect-error-address");
    case "unreachable":
    case "timeout":
      return t("connect-error-unreachable", { error: detail });
    case "changed":
      return t("connect-error-changed");
    case "token":
      return t("connect-error-token");
    case "tries":
      return t("connect-error-tries");
    case "not-connected":
      return t("connect-error-not-connected");
    default:
      return t("connect-error-refused", { error: detail });
  }
}
