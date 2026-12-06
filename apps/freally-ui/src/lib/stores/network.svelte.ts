// Options › Search From Another PC (Build 13, TASK-070): the server another PC on the home
// network searches, as the indexer runs it. Its presses act at once, as an action inside
// Settings does (the Settings rule): turning it on or off, or making a new token, never
// waits for Apply.

import * as ipc from "../ipc/network";
import type { NetworkStatus } from "../ipc/types";

const DEFAULT_BIND = "0.0.0.0";
const DEFAULT_PORT = 7437;

const OFF: NetworkStatus = {
  server_on: false,
  listening: null,
  bind: DEFAULT_BIND,
  port: DEFAULT_PORT,
  fingerprint: null,
  token_set: false,
  error: null
};

class NetworkStore {
  status = $state<NetworkStatus>({ ...OFF });
  /** Where to listen, as typed; sent with the next start. */
  desiredBind = $state(DEFAULT_BIND);
  desiredPort = $state(DEFAULT_PORT);
  /** The token, while it is shown this once (after it was made); never kept past the panel. */
  shownToken = $state<string | null>(null);

  /** At each opening of Options: the server as it is, and no token shown (it was shown once). */
  async hydrate() {
    this.shownToken = null;
    try {
      // Read before it is kept: an answer that is not a status leaves the last one, so
      // Cancel (`rollback`) always has an address and a port to go back to.
      const status = await ipc.status();
      this.desiredBind = status.bind;
      this.desiredPort = status.port;
      this.status = status;
    } catch (e) {
      console.warn("[network] hydrate failed:", e);
    }
  }

  async start() {
    const { token, ...status } = await ipc.start(this.desiredBind.trim() || null, this.desiredPort);
    this.status = status;
    if (token) this.shownToken = token;
  }

  async stop() {
    this.status = await ipc.stop();
  }

  async newToken() {
    this.shownToken = (await ipc.newToken()).token;
    this.status = { ...this.status, token_set: true };
  }

  /** Nothing to keep: the server's presses act at once, so Cancel has none to undo. */
  snapshot() {}

  /** Cancel: the address and port as the server has them, and the token no longer shown. */
  rollback() {
    this.desiredBind = this.status.bind;
    this.desiredPort = this.status.port;
    this.shownToken = null;
  }

  async flush(): Promise<void> {
    // Its presses act at once; nothing waits for Apply.
  }

  async reset(): Promise<void> {
    if (this.status.server_on) await this.stop();
    this.desiredBind = DEFAULT_BIND;
    this.desiredPort = DEFAULT_PORT;
  }
}

export const networkStore = new NetworkStore();
