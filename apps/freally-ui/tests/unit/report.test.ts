// "Report this" (owner, 2026-10-01) — the page's half of the signed bug
// report, which replaced TASK-BR1's GitHub-issue and e-mail drafts.
//
// What is pinned here, each a way this goes wrong without anyone noticing:
//   * the page asks Rust about the backend's own words, never decides itself
//     what is a fault, and a lookup that fails is a button that is not drawn;
//   * a Report button appears only for words Rust kept a fault for, and an
//     answer that arrives late is never drawn beside the next error;
//   * an error toast with a Report button stays until it is dismissed;
//   * the crash kept from the last run is offered, reported or dismissed;
//   * the Report button says what Freally Flipcopy's says, in every locale;
//   * the old reporter — its menu item, its dialog, its strings — is gone.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { FluentBundle, FluentResource } from "@fluent/bundle";

import { setIpcMock } from "../../src/lib/ipc/client";
import { findReport, openReport } from "../../src/lib/ipc/report";
import { toastStore } from "../../src/lib/stores/toast.svelte";
import { crashStore } from "../../src/lib/stores/report.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { COMMAND_IDS } from "../../src/lib/commands/ids";
import { iterItems } from "../../src/lib/commands/menu_spec";
import ReportButton from "../../src/components/common/ReportButton.svelte";
import CrashBanner from "../../src/components/CrashBanner.svelte";

interface Call {
  cmd: string;
  args?: Record<string, unknown>;
}

/** Stub the backend: `answers[cmd]` is returned, or thrown when an Error. */
function mockIpc(answers: Record<string, unknown> = {}): Call[] {
  const calls: Call[] = [];
  setIpcMock(async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args });
    const answer = typeof answers[cmd] === "function"
      ? (answers[cmd] as (a?: Record<string, unknown>) => unknown)(args)
      : answers[cmd];
    if (answer instanceof Error) throw answer;
    return (answer ?? null) as T;
  });
  return calls;
}

/** Rust's ledger, as the page sees it: these words were faults, by id. */
function ledger(faults: Record<string, number>) {
  return (args?: Record<string, unknown>) => faults[String(args?.message)] ?? null;
}

/** Let pending promises (and Svelte's effects) run. */
async function settle() {
  for (let i = 0; i < 5; i++) await Promise.resolve();
  await new Promise((r) => setTimeout(r, 0));
}

beforeEach(() => {
  settingsStore.state.locale = "en";
});

afterEach(() => {
  cleanup();
  toastStore.dismiss();
  crashStore.pending = null;
  crashStore.unavailable = false;
  crashStore.offered = false;
  vi.useRealTimers();
});

describe("finding a report for the words an error line shows", () => {
  it("asks Rust about exactly those words, and answers its id", async () => {
    const calls = mockIpc({ report_find: ledger({ "transport closed": 7 }) });
    expect(await findReport("transport closed")).toBe(7);
    expect(calls).toEqual([{ cmd: "report_find", args: { message: "transport closed" } }]);
  });

  it("answers null for a refusal, for nothing, and when Rust does not answer", async () => {
    mockIpc({ report_find: ledger({}) });
    expect(await findReport("query did not parse")).toBeNull();
    const calls = mockIpc();
    expect(await findReport("")).toBeNull();
    expect(calls, "no words, no question").toEqual([]);
    mockIpc({ report_find: new Error("the backend is gone") });
    expect(await findReport("transport closed")).toBeNull();
  });

  it("asks again without the page's own `Error: ` prefix, and only that one", async () => {
    mockIpc({ report_find: ledger({ "transport closed": 3 }) });
    expect(await findReport("Error: transport closed")).toBe(3);
    expect(await findReport("Failed: transport closed")).toBeNull();
  });

  it("opens a report by its id, in the app's language", async () => {
    const calls = mockIpc();
    await openReport(3, "pt-BR");
    expect(calls).toEqual([{ cmd: "report_open", args: { report: 3, lang: "pt-BR" } }]);
  });
});

describe("the Report button", () => {
  it("draws nothing beside a refusal", async () => {
    mockIpc({ report_find: ledger({}) });
    render(ReportButton, { props: { message: "query did not parse" } });
    await settle();
    expect(screen.queryByTestId("report")).toBeNull();
  });

  it("draws for the app's own failure, and opens its report in the app's language", async () => {
    settingsStore.state.locale = "de";
    const calls = mockIpc({ report_find: ledger({ "transport closed": 5 }) });
    const onFound = vi.fn();
    render(ReportButton, { props: { message: "transport closed", onFound } });
    const button = await screen.findByTestId("report");
    expect(button.textContent?.trim()).toBe("Melden");
    expect(onFound).toHaveBeenCalledTimes(1);
    await fireEvent.click(button);
    await settle();
    expect(calls.at(-1)).toEqual({ cmd: "report_open", args: { report: 5, lang: "de" } });
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("says so when the report page could not be opened", async () => {
    mockIpc({
      report_find: ledger({ "transport closed": 5 }),
      report_open: new Error("the report page could not be opened")
    });
    render(ReportButton, { props: { message: "transport closed" } });
    await fireEvent.click(await screen.findByTestId("report"));
    await settle();
    expect(screen.getByRole("status").textContent).toBe("The report page could not be opened.");
  });

  it("never draws a late answer beside the next error", async () => {
    let answer: (id: number | null) => void = () => undefined;
    mockIpc({
      report_find: (args?: Record<string, unknown>) =>
        args?.message === "transport closed"
          ? new Promise<number | null>((resolve) => (answer = resolve))
          : null
    });
    const view = render(ReportButton, { props: { message: "transport closed" } });
    await settle();
    await view.rerender({ message: "query did not parse" });
    answer(9);
    await settle();
    expect(screen.queryByTestId("report")).toBeNull();
  });
});

describe("an error toast", () => {
  it("keeps what was caught, for its Report button", () => {
    toastStore.error("Search failed: transport closed", "transport closed");
    expect(toastStore.current?.cause).toBe("transport closed");
    toastStore.error("Exported 3 results", undefined);
    expect(toastStore.current?.cause).toBeUndefined();
  });

  it("stays on screen once it has a button to press, and goes on its own otherwise", () => {
    vi.useFakeTimers();
    toastStore.error("Search failed: query did not parse", "query did not parse");
    vi.advanceTimersByTime(5_000);
    expect(toastStore.current, "a refusal goes").toBeNull();

    toastStore.error("Search failed: transport closed", "transport closed");
    toastStore.keep();
    vi.advanceTimersByTime(60_000);
    expect(toastStore.current?.message).toBe("Search failed: transport closed");
    toastStore.dismiss();
    expect(toastStore.current).toBeNull();
  });
});

describe("the crash kept from the last run", () => {
  const kept = { message: "the len is 3 but the index is 7", location: "src/x.rs:1:2", time: 1 };

  it("is offered, and nothing is in a build that cannot report", async () => {
    mockIpc({ report_pending: null, report_offered: false });
    expect(await crashStore.refresh()).toBeNull();
    expect(crashStore.offered).toBe(false);

    mockIpc({ report_pending: kept, report_offered: true });
    expect(await crashStore.refresh()).toEqual(kept);
    expect(crashStore.offered).toBe(true);
  });

  it("is reported in the app's language, then forgotten", async () => {
    settingsStore.state.locale = "ja";
    const calls = mockIpc({ report_pending: kept, report_offered: true });
    await crashStore.refresh();
    await crashStore.report();
    expect(calls.at(-1)).toEqual({ cmd: "report_kept_crash", args: { send: true, lang: "ja" } });
    expect(crashStore.pending).toBeNull();
  });

  it("is kept, to try again, when the report page could not be opened", async () => {
    mockIpc({
      report_pending: kept,
      report_offered: true,
      report_kept_crash: new Error("the report page could not be opened")
    });
    await crashStore.refresh();
    await crashStore.report();
    expect(crashStore.pending).toEqual(kept);
    expect(crashStore.unavailable).toBe(true);
  });

  it("is dismissed whether or not Rust heard", async () => {
    const calls = mockIpc({
      report_pending: kept,
      report_offered: true,
      report_kept_crash: new Error("the backend is gone")
    });
    await crashStore.refresh();
    crashStore.dismiss();
    await settle();
    expect(crashStore.pending).toBeNull();
    expect(calls.at(-1)).toEqual({ cmd: "report_kept_crash", args: { send: false, lang: "en" } });
  });

  it("is drawn as a banner with Report and Dismiss, and nothing without one", async () => {
    mockIpc({ report_pending: null, report_offered: true });
    await crashStore.refresh();
    render(CrashBanner);
    expect(screen.queryByTestId("crash-banner")).toBeNull();
    cleanup();

    const calls = mockIpc({ report_pending: kept, report_offered: true });
    await crashStore.refresh();
    render(CrashBanner);
    const banner = await screen.findByTestId("crash-banner");
    expect(banner.textContent).toContain("Freally Sourcerer stopped unexpectedly last time.");
    expect(screen.getByTestId("crash-report").textContent?.trim()).toBe("Report");
    await fireEvent.click(screen.getByTestId("crash-dismiss"));
    await settle();
    expect(screen.queryByTestId("crash-banner")).toBeNull();
    expect(calls.at(-1)).toEqual({ cmd: "report_kept_crash", args: { send: false, lang: "en" } });
  });
});

// Vite resolves this glob at test-build time, as `i18n.test.ts` does.
const FTL_FILES = import.meta.glob<string>("../../../../locales/*/freally.ftl", {
  query: "?raw",
  import: "default",
  eager: true
});

function catalog(locale: string): FluentBundle {
  const source = Object.entries(FTL_FILES).find(([path]) =>
    path.endsWith(`/${locale}/freally.ftl`)
  )?.[1];
  if (!source) throw new Error(`no catalog for ${locale}`);
  const bundle = new FluentBundle(locale);
  bundle.addResource(new FluentResource(source));
  return bundle;
}

function value(bundle: FluentBundle, key: string): string | null {
  const message = bundle.getMessage(key);
  return message?.value ? bundle.formatPattern(message.value) : null;
}

describe("the words", () => {
  // ⛔ Every Freally app's Report button says the same word: these are
  // Freally Flipcopy's catalogs' `report.button`, verbatim.
  const FLIPCOPY_REPORT_BUTTON: Record<string, string> = {
    en: "Report",
    ar: "الإبلاغ",
    de: "Melden",
    es: "Informar",
    fr: "Signaler",
    hi: "रिपोर्ट",
    id: "Laporkan",
    it: "Segnala",
    ja: "報告",
    ko: "보고",
    nl: "Melden",
    pl: "Zgłoś",
    "pt-BR": "Relatar",
    ru: "Сообщить",
    tr: "Bildir",
    uk: "Повідомити",
    vi: "Báo cáo",
    "zh-CN": "报告"
  };

  it("say Report as Freally Flipcopy says it, in all 18 locales", () => {
    for (const [locale, word] of Object.entries(FLIPCOPY_REPORT_BUTTON)) {
      expect(value(catalog(locale), "report-button"), locale).toBe(word);
    }
    expect(Object.keys(FLIPCOPY_REPORT_BUTTON)).toHaveLength(18);
  });

  it("name this app, not another, in every locale", () => {
    for (const locale of Object.keys(FLIPCOPY_REPORT_BUTTON)) {
      const bundle = catalog(locale);
      for (const key of ["report-crashed", "settings-privacy-reports"]) {
        const text = value(bundle, key) ?? "";
        expect(text, `${locale} ${key}`).toContain("Freally Sourcerer");
        expect(text, `${locale} ${key}`).not.toContain("Flipcopy");
      }
      expect(value(bundle, "settings-privacy-reports"), locale).toContain("freallyproducts.com");
    }
  });
});

describe("the old reporter", () => {
  it("is gone: no menu item, no command, no strings", () => {
    expect(COMMAND_IDS as readonly string[]).not.toContain("help.report_bug");
    expect([...iterItems()].map((item) => item.id)).not.toContain("help.report_bug");
    const en = Object.entries(FTL_FILES).find(([path]) => path.endsWith("/en/freally.ftl"))?.[1];
    expect(en).toBeTruthy();
    expect(en).not.toMatch(/^bugreport-/m);
    expect(en).not.toMatch(/^menu-help-report-bug/m);
  });
});
