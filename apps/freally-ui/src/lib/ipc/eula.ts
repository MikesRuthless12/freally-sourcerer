import { call } from "./client";

/** The agreement and whether its current version is accepted (`eula.rs`). */
export interface EulaStatus {
  version: string;
  text: string;
  accepted: boolean;
}

export function status(): Promise<EulaStatus> {
  return call<EulaStatus>("eula_status");
}

/** Record acceptance of the current version; rejects if it could not be kept. */
export function accept(): Promise<void> {
  return call<void>("eula_accept");
}

/** Quit, recording nothing. */
export function declineQuit(): Promise<void> {
  return call<void>("eula_decline_quit");
}
