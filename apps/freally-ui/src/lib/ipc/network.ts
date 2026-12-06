import { call } from "./client";
import type { NetworkStatus } from "./types";

/** Build 13 (TASK-070): the server another PC on the home network searches. */
export async function status(): Promise<NetworkStatus> {
  return call<NetworkStatus>("network_status");
}

/** On, at `bind`:`port`. The first time, `token` carries the new token, this once. */
export async function start(bind: string | null, port: number | null): Promise<NetworkStatus & { token: string | null }> {
  return call("network_start", { bind, port });
}

export async function stop(): Promise<NetworkStatus> {
  return call<NetworkStatus>("network_stop");
}

/** A new token, returned this once; the old one stops working. */
export async function newToken(): Promise<{ token: string }> {
  return call("network_new_token");
}
