// "Report this" (owner, 2026-10-01): the page's half of
// `apps/freally-ui/src-tauri/src/report.rs`. It replaces TASK-BR1's
// `bugreport.ts`, whose GitHub-issue and e-mail drafts are gone.
//
// ⛔ **The page holds an id, never the facts.** An error the page shows is a
// sentence; only the Rust side knows whether that sentence was the app's own
// failure or a refusal of what the person asked, and where in its code it was
// made. So the page asks for the id of the words it is showing
// (`report_find`) and opens that id (`report_open`); Rust signs what it kept.
// Nothing the page says can change where the app failed.
//
// ⛔ **Nothing is sent from here, or from Rust.** `report_open` asks the
// operating system to open the report page in the person's browser, and only
// they press Send there.
//
// ⚠ **A build without a report key offers nothing**: every development, CI
// and browser-tab build answers `report_find` with `null`, so no button
// appears.
//
// Through `call`, like every other command family, so `setIpcMock` can stub
// it in a unit test.

import { call } from "./client";

/** What `String(new Error(words))` puts before the words. */
const ERROR_PREFIX = "Error: ";

/**
 * The app's failure the page was shown as `message`: its report id, or
 * `null` — a refusal, a build that cannot report, or a backend that did not
 * answer. ⚠ Never rejects: a lookup that failed is a button that is not
 * drawn, never a second error beside the first.
 */
export async function findReport(message: string): Promise<number | null> {
  if (message === "") return null;
  const found = await ask(message);
  // ⚠ A Tauri command rejects with its own words, but a store that rethrew
  // them as an `Error` shows `String(error)`: `Error: ` and then the words.
  // That prefix is the page's, so the words are asked again without it. Only
  // `Error`'s own prefix: anything else the page adds is a sentence of its
  // own, and offering a report beside it would be a guess.
  if (found === null && message.startsWith(ERROR_PREFIX)) {
    return ask(message.slice(ERROR_PREFIX.length));
  }
  return found;
}

async function ask(message: string): Promise<number | null> {
  try {
    const report = await call<number | null>("report_find", { message });
    return typeof report === "number" ? report : null;
  } catch {
    return null;
  }
}

/**
 * Open the report page for `report`, in `lang` (the app's language).
 * Rejects when it could not be opened — the fault was dropped from the
 * ledger, or the OS would not open a browser.
 */
export async function openReport(report: number, lang: string): Promise<void> {
  await call<void>("report_open", { report, lang });
}

/** A crash kept from the last run (`report::PendingCrash`). */
export interface KeptCrash {
  message: string;
  /** Where it failed, `file:line:col`, with no local path in it. */
  location: string;
  /** Unix seconds. */
  time: number;
}

/** The crash kept from the last run, if this build can report it. Never rejects. */
export async function keptCrash(): Promise<KeptCrash | null> {
  try {
    return (await call<KeptCrash | null>("report_pending")) ?? null;
  } catch {
    return null;
  }
}

/**
 * Report the kept crash (`send`), or forget it; it is gone either way once
 * this resolves. Rejects when the report page could not be opened — and
 * then the crash is still kept, to try again.
 */
export async function reportKeptCrash(send: boolean, lang: string): Promise<void> {
  await call<void>("report_kept_crash", { send, lang });
}

/** Whether this build can report at all. Never rejects. */
export async function reportsOffered(): Promise<boolean> {
  try {
    return (await call<boolean>("report_offered")) === true;
  } catch {
    return false;
  }
}

/** The Logs & Debug drill: keep a test crash and go on. */
export function simulateCrash(): Promise<void> {
  return call<void>("report_simulate_crash");
}

/** The Logs & Debug drill: keep a test crash, then exit. */
export function forceCrash(): Promise<void> {
  return call<void>("report_force_crash");
}
