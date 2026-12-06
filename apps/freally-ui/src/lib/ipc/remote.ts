import { call } from "./client";

/** Build 13 (TASK-071): another PC's Sourcerer, searched from this window. */

/** A remembered PC: never its token, which stays with the app. */
export interface KnownPc {
  address: string;
  name: string;
  fingerprint: string;
}

export interface Probe {
  fingerprint: string;
  /** Remembered at this address with this certificate. */
  known: boolean;
  /** Remembered at this address with another certificate: refused. */
  changed: boolean;
  /** A token is remembered for it. */
  has_token: boolean;
}

export interface RemoteRow {
  name: string;
  path: string;
  size: number;
  modified_ms: number;
  folder: boolean;
}

export interface RemoteError {
  kind: "address" | "unreachable" | "changed" | "token" | "tries" | "refused" | "timeout" | "not-connected";
  detail: string;
}

export const probe = (address: string) => call<Probe>("remote_probe", { address });

export const connect = (address: string, token: string, fingerprint: string) =>
  call<KnownPc>("remote_connect", { address, token, fingerprint });

export const disconnect = () => call<void>("remote_disconnect");

export const active = () => call<KnownPc | null>("remote_active");

export const known = () => call<KnownPc[]>("remote_known");

export const forget = (address: string) => call<KnownPc[]>("remote_forget", { address });

export const search = (query: string, limit: number) =>
  call<{ rows: RemoteRow[]; truncated: boolean }>("remote_search", { query, limit });
