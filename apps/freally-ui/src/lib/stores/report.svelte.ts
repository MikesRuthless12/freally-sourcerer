// The crash kept from the last run (owner, 2026-10-01).
//
// A dying process is no place to open a browser, so the panic hook only
// kept the crash (`freally_report::crash`); this launch says so — with
// **Report** (Rust opens the signed report page) and **Dismiss** (forgotten).
// Nothing is offered in a build that cannot report: `report_pending`
// answers `null` there, and `offered` stays false.
//
// A store rather than state in the banner, because three places need it:
// `App.svelte` reads it at launch (a pending crash defers the update check),
// the banner draws it, and the Logs & Debug drills refresh it.

import { settingsStore } from "./settings.svelte";
import {
  keptCrash,
  reportKeptCrash,
  reportsOffered,
  type KeptCrash
} from "../ipc/report";

/** The language the report page opens in: the app's. */
function lang(): string {
  return settingsStore.state.locale || "en";
}

class CrashStore {
  /** The crash kept from the last run, while it is being offered. */
  pending = $state<KeptCrash | null>(null);
  /** The report page could not be opened; the crash is still kept. */
  unavailable = $state(false);
  /** Whether this build can report at all. */
  offered = $state(false);

  /** Ask Rust again. Never rejects. */
  async refresh(): Promise<KeptCrash | null> {
    const [pending, offered] = await Promise.all([keptCrash(), reportsOffered()]);
    this.pending = pending;
    this.offered = offered;
    this.unavailable = false;
    return pending;
  }

  /** Open the report page for the kept crash; it is forgotten once open. */
  async report(): Promise<void> {
    try {
      await reportKeptCrash(true, lang());
      this.pending = null;
      this.unavailable = false;
    } catch {
      this.unavailable = true;
    }
  }

  /** Forget the kept crash. Dismissed is dismissed, whether or not Rust heard. */
  dismiss(): void {
    this.pending = null;
    this.unavailable = false;
    reportKeptCrash(false, lang()).catch(() => undefined);
  }
}

export const crashStore = new CrashStore();
