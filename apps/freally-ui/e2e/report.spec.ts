// "Report this" (owner, 2026-10-01): the signed bug report, in the REAL
// built UI over the mocked IPC bridge (tauri-mock.js). Rust's half — which
// errors are faults, where they were made, the signing — is
// `src-tauri/src/report.rs`'s tests; this is the page's half, end to end:
// an error the backend kept a fault for offers Report, a refusal offers
// nothing, and a crash kept from the last run is offered once.
//
// Run:  pnpm build && pnpm test:e2e
import { test, expect, type Page } from "@playwright/test";

// Paths are cwd-relative — run Playwright from apps/freally-ui (pnpm test:e2e).
const MOCK = "e2e/tauri-mock.js";

/** How the stubbed backend answers a command. */
type Answer =
  | { reject: string }
  | { byMessage: Record<string, number> }
  | { value: unknown };

/** The mock's bridge, with `answers` first and every call recorded. */
async function withBackend(page: Page, answers: Record<string, Answer>) {
  await page.addInitScript({ path: MOCK });
  // Runs after the mock (init scripts run in order), so it wraps the
  // `invoke` the mock just installed.
  await page.addInitScript((stub: Record<string, Answer>) => {
    const w = window as unknown as {
      __TAURI_INTERNALS__: { invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown> };
      __calls: Array<{ cmd: string; args?: Record<string, unknown> }>;
    };
    const base = w.__TAURI_INTERNALS__.invoke;
    w.__calls = [];
    w.__TAURI_INTERNALS__.invoke = (cmd, args) => {
      w.__calls.push({ cmd, args });
      const answer = stub[cmd];
      if (!answer) return base(cmd, args);
      // A Tauri command that fails rejects with its own words.
      if ("reject" in answer) return Promise.reject(answer.reject);
      if ("byMessage" in answer) {
        return Promise.resolve(answer.byMessage[String(args?.message)] ?? null);
      }
      return Promise.resolve(answer.value);
    };
  }, answers);
}

async function calls(page: Page, cmd: string) {
  return page.evaluate(
    (name) =>
      (window as unknown as { __calls: Array<{ cmd: string; args?: unknown }> }).__calls.filter(
        (c) => c.cmd === name
      ),
    cmd
  );
}

test("a search the indexer failed offers Report, which opens the signed page by its id", async ({
  page
}) => {
  await withBackend(page, {
    query_run: { reject: "transport closed" },
    report_find: { byMessage: { "transport closed": 4 } },
    report_open: { value: null }
  });
  await page.goto("/");
  await expect(page.getByText("transport closed").first()).toBeVisible({ timeout: 15_000 });
  const report = page.getByTestId("report");
  await expect(report).toBeVisible();
  await expect(report).toHaveText("Report");
  await report.click();
  await expect.poll(() => calls(page, "report_open")).toEqual([
    { cmd: "report_open", args: { report: 4, lang: "en" } }
  ]);
});

test("a refusal offers nothing", async ({ page }) => {
  await withBackend(page, {
    query_run: { reject: "rpc error: -32602: query did not parse" },
    report_find: { byMessage: {} }
  });
  await page.goto("/");
  await expect(page.getByText("query did not parse").first()).toBeVisible({ timeout: 15_000 });
  await expect.poll(() => calls(page, "report_find")).not.toEqual([]);
  await expect(page.getByTestId("report")).toHaveCount(0);
});

test("a crash kept from the last run is offered, and dismissed for good", async ({ page }) => {
  await withBackend(page, {
    report_pending: {
      value: { message: "the len is 3 but the index is 7", location: "src/x.rs:1:2", time: 1 }
    },
    report_offered: { value: true },
    report_kept_crash: { value: null }
  });
  await page.goto("/");
  const banner = page.getByTestId("crash-banner");
  await expect(banner).toBeVisible();
  await expect(banner).toContainText("Freally Sourcerer stopped unexpectedly last time.");
  await page.getByTestId("crash-dismiss").click();
  await expect(banner).toHaveCount(0);
  await expect.poll(() => calls(page, "report_kept_crash")).toEqual([
    { cmd: "report_kept_crash", args: { send: false, lang: "en" } }
  ]);
});

test("a build that cannot report shows no crash banner", async ({ page }) => {
  // The mock answers every unknown command with null — a keyless build.
  await page.addInitScript({ path: MOCK });
  await page.goto("/");
  await expect(page.getByTestId("search-input")).toBeVisible();
  await expect(page.getByTestId("crash-banner")).toHaveCount(0);
});
