import { spawn, spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import { chromium, expect, test as base, type Browser, type Locator, type Page, type TestInfo } from "@playwright/test";

import { freePort, heldWithinSoon, scratchEnv } from "../../../../scripts/lib/cdp.mjs";

/**
 * The real app's page, reached over CDP (`scripts/e2e-app.mjs` starts the
 * window and sets `SRC_CDP`). One window serves every spec in the run, so the
 * connection is worker-scoped: it attaches once, finds the app's page, and
 * disconnects at the end — it never closes the app. Freally MIDI Master's
 * fixture, for this app.
 *
 * ⛔ **The guard** (*THE RC MARK*, *The sweep and the guard*; owner,
 * 2026-10-24), around every test, automatically. It fails a test on any
 * console error, uncaught exception or unhandled rejection in the page, any
 * banner the page raises (`role="alert"`), any failed request to the bridge
 * (`ipc.localhost`), the app closing, and — asked after every test through the
 * e2e build's door — any of the app's own faults (`e2e_faults`: every error the
 * app made a reportable fault, and every panic it survived), named with where
 * it happened. A test that means to cause one names it:
 * `allowErrors(testInfo, /pattern/)`.
 *
 * **What each test worked**: every control a test pressed, typed into or chose
 * in, by its name (its test id, else its role and accessible name), appended to
 * `test-results-app/touched.jsonl`; and every bridge command the app handled,
 * kept in `commands.json` for the command check (`coverage.spec.ts`).
 */

export const ENDPOINT = process.env.SRC_CDP;
/** The leg's own folder of files (`scripts/lib/e2e-fixtures.mjs`): the one folder the app indexes. */
export const FIXTURES = process.env.SRC_FIXTURES ?? "";
/** The portable copy's `Data/`. */
export const APP_DATA = process.env.SRC_APP_DATA ?? "";
/** The app's process: the one the leg started, or the one a restart brought back. */
let appPid = Number(process.env.SRC_APP_PID ?? 0);
/** The pid of the app the leg drives now. */
export const appProcessId = (): number => appPid;
export const RESULTS = process.env.SRC_APP_LEG_RESULTS ?? "test-results-app";
export const TOUCHED = `${RESULTS}/touched.jsonl`;
export const HANDLED = `${RESULTS}/commands.json`;

/** The commands kept so far. */
export const handledSoFar = (): string[] =>
  existsSync(HANDLED) ? (JSON.parse(readFileSync(HANDLED, "utf8")) as string[]) : [];

/** The app's page among the browser's, as the protocol serves it. */
async function appPage(browser: Browser, timeoutMs = 60_000): Promise<Page> {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const page = browser
      .contexts()
      .flatMap((context) => context.pages())
      // the app's page, never the Freally intro's own window (`splash.html`)
      .find((p) => /tauri\.localhost|index\.html/.test(p.url()) && !/splash\.html/.test(p.url()));
    if (page) return page;
    if (Date.now() > deadline) throw new Error("no WebView2 page served the app");
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
}

interface Guard {
  errors: string[];
  worked: Set<string>;
  /** Bridge calls that took over a second, each as `command ms`. */
  slow: string[];
  fresh: () => void;
}

declare global {
  interface Window {
    __e2eGuard?: Guard;
    __TAURI_INTERNALS__?: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
  }
}

/**
 * The page's own recorder, run before every document and once in the page as
 * it is: errors the page raised, banners it showed, and the controls worked.
 */
function record(): void {
  if (window.__e2eGuard) return;
  const CONTROL = [
    "button",
    "a[href]",
    "input:not([type=hidden])",
    "select",
    "textarea",
    "[role=button]",
    "[role=checkbox]",
    "[role=switch]",
    "[role=radio]",
    "[role=slider]",
    "[role=tab]",
    "[role=menuitem]",
    "[role=menuitemcheckbox]",
    "[role=menuitemradio]",
    "[role=option]",
    "[role=combobox]",
    "[role=link]",
    "summary"
  ].join(",");
  const roleOf = (el: Element): string => {
    const role = el.getAttribute("role");
    if (role) return role;
    const tag = el.tagName.toLowerCase();
    if (tag === "select") return "combobox";
    if (tag === "a") return "link";
    if (tag === "textarea") return "textbox";
    if (tag === "input") {
      const type = (el as HTMLInputElement).type;
      return type === "range" ? "slider" : type === "checkbox" || type === "radio" ? type : "textbox";
    }
    return tag;
  };
  const nameOf = (el: Element): string =>
    (el.getAttribute("aria-label") ?? el.getAttribute("title") ?? el.textContent ?? "")
      .trim()
      .replace(/\s+/g, " ")
      .slice(0, 48);
  const keyOf = (el: Element): string => el.getAttribute("data-testid") ?? `${roleOf(el)}:${nameOf(el)}`;
  const banners = new Set<string>();
  const saying = (alert: Element) => (alert.textContent ?? "").trim().replace(/\s+/g, " ").slice(0, 200);
  const guard: Guard = {
    errors: [],
    slow: [],
    worked: new Set(JSON.parse(sessionStorage.getItem("e2e.worked") ?? "[]") as string[]),
    fresh: () => {
      banners.clear();
      for (const alert of document.querySelectorAll("[role=alert]")) banners.add(saying(alert));
    }
  };
  window.__e2eGuard = guard;
  // Every bridge call timed: one over a second is named, a benchmark of the
  // app's own waits (2026-11-17: a slow Apply froze nothing visible, and
  // nothing said which call was slow).
  const timeBridge = () => {
    const internals = window.__TAURI_INTERNALS__ as
      | (NonNullable<Window["__TAURI_INTERNALS__"]> & { __timed?: boolean })
      | undefined;
    if (!internals || internals.__timed) return;
    const call = internals.invoke.bind(internals);
    internals.invoke = async (cmd: string, args?: unknown) => {
      const began = performance.now();
      try {
        return await call(cmd, args);
      } finally {
        const ms = performance.now() - began;
        if (ms > 1000) guard.slow.push(`${cmd} ${Math.round(ms)} ms`);
      }
    };
    internals.__timed = true;
  };
  timeBridge();
  addEventListener("DOMContentLoaded", timeBridge, { once: true });
  addEventListener("error", (e) => guard.errors.push(`exception: ${e.message}`));
  addEventListener("unhandledrejection", (e) => {
    const reason = (e.reason as { message?: string } | undefined)?.message ?? String(e.reason);
    guard.errors.push(`unhandled rejection: ${reason}`);
  });
  for (const type of ["pointerdown", "click", "input", "change", "keydown"]) {
    addEventListener(
      type,
      (e) => {
        const el = (e.target as Element | null)?.closest?.(CONTROL);
        if (!el) return;
        const key = keyOf(el);
        if (guard.worked.has(key)) return;
        guard.worked.add(key);
        sessionStorage.setItem("e2e.worked", JSON.stringify([...guard.worked]));
      },
      true
    );
  }
  const look = (node: Node) => {
    if (!(node instanceof Element)) return;
    const alerts = node.matches("[role=alert]") ? [node] : [...node.querySelectorAll("[role=alert]")];
    for (const alert of alerts) {
      const said = saying(alert);
      if (!said || banners.has(said)) continue;
      banners.add(said);
      guard.errors.push(`banner: ${said}`);
    }
  };
  const watch = () => {
    for (const alert of document.querySelectorAll("[role=alert]")) look(alert);
    new MutationObserver((changes) => {
      for (const change of changes) {
        look(change.target);
        for (const added of change.addedNodes) look(added);
      }
    }).observe(document.documentElement, { childList: true, subtree: true, characterData: true });
  };
  if (document.documentElement) watch();
  else addEventListener("DOMContentLoaded", watch, { once: true });
}

let recording = false;
async function recorder(page: Page): Promise<void> {
  if (!recording) {
    await page.addInitScript(record);
    recording = true;
  }
  await page.evaluate(record);
}

/** The errors a test means to cause, by pattern: the guard lets those through. */
export function allowErrors(testInfo: TestInfo, ...patterns: RegExp[]): void {
  for (const pattern of patterns) testInfo.annotations.push({ type: "allow-error", description: String(pattern) });
}

const allowedIn = (testInfo: TestInfo): RegExp[] =>
  testInfo.annotations.flatMap(({ type, description }) => {
    const kept = type === "allow-error" ? /^\/(.*)\/([a-z]*)$/s.exec(description ?? "") : null;
    return kept ? [new RegExp(kept[1]!, kept[2])] : [];
  });

/** The status bar's pip pressed until the window shows `want`, the person's own way. */
export async function themeTo(page: Page, want: "dark" | "light"): Promise<void> {
  const html = page.locator("html");
  const pip = page.locator(".theme-pip");
  for (let i = 0; i < 3 && (await html.getAttribute("data-theme")) !== want; i += 1) await pip.click();
  await expect(html).toHaveAttribute("data-theme", want);
}

/** A command of the app's, called as the page calls it: the real bridge. */
export async function invoke<T>(page: Page, cmd: string, args?: Record<string, unknown>): Promise<T> {
  return page.evaluate(
    async ([cmd, args]) => {
      const internals = window.__TAURI_INTERNALS__;
      if (!internals) throw new Error("no Tauri bridge in this page");
      return internals.invoke(cmd, args ?? {});
    },
    [cmd, args] as const
  ) as Promise<T>;
}

/**
 * Types `query` into the search box and waits for that search to finish:
 * the results area counts finished searches, so this never mistakes the
 * moment between two searches (an empty list) for an answer.
 */
export async function search(page: Page, query: string): Promise<void> {
  await searched(page, () => page.getByTestId("search-input").fill(query));
}

/**
 * The leg's own file names a search found, each once (a file can be in more than one lens),
 * sorted. Never You might mean's: those are names like the search, not finds (Build 7).
 */
export async function found(page: Page, query: string): Promise<string[]> {
  await search(page, query);
  const rows = page.locator('section.lens:not([data-lens="similarity"])').getByRole("option");
  const names = (await rows.allTextContents()).map((text) => /srcfx-[^\s/\\]+/.exec(text)?.[0] ?? text);
  return [...new Set(names)].sort();
}

/** Options, opened with Ctrl+Comma from the search box, at `panel` if one is named. */
export async function openOptions(page: Page, panel?: string): Promise<Locator> {
  const options = page.getByRole("dialog", { name: "Options" });
  // ⚠ The last OK first: it saves through the indexer before it closes, and a busy one (a
  // rescan) keeps it open a moment; Ctrl+Comma then reaches the closing dialog, not a new one
  // (found 2026-11-17: the next panel was waited for 30 s on a dialog that then closed).
  await expect(options).toBeHidden({ timeout: 30_000 });
  await page.getByTestId("search-input").focus();
  await page.keyboard.press("Control+Comma");
  await expect(options).toBeVisible();
  if (panel) await options.getByRole("navigation").getByRole("button", { name: panel, exact: true }).click();
  return options;
}

/** Does `act` (a chip pressed, an option switched) and waits for the search it starts to finish. */
export async function searched(page: Page, act: () => Promise<unknown>): Promise<void> {
  const results = page.getByTestId("results");
  const done = async () => Number((await results.getAttribute("data-searches-done")) ?? "0");
  const before = await done();
  await act();
  await expect.poll(done, { timeout: 30_000 }).toBeGreaterThan(before);
  await expect(results).toHaveAttribute("aria-busy", "false");
}

/**
 * A menu item by its label. Its accessible name carries its shortcut after
 * the label ("Match Case Ctrl+I"), and a checkable item is a
 * `menuitemcheckbox` (or `menuitemradio`), never a `menuitem`.
 */
export function menuItem(page: Page, label: string): Locator {
  const named = new RegExp(`^${label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(\\s|$)`);
  return page
    .getByRole("menuitem", { name: named })
    .or(page.getByRole("menuitemcheckbox", { name: named }))
    .or(page.getByRole("menuitemradio", { name: named }));
}

/**
 * A switch the indexer answers for (Options › Folders, Volumes, Network), pressed and turned to
 * `on`. It shows the indexer's state, never a guess, so it turns a moment after the press, when
 * the answer is back; Playwright's `check()` reads it at once and calls that a click that did
 * nothing (found 2026-11-17, when Build 5.9 made these the kit's switch).
 */
export async function switchTo(control: Locator, on: boolean): Promise<void> {
  if ((await control.getAttribute("aria-checked")) === String(on)) return;
  await control.click();
  await expect(control).toHaveAttribute("aria-checked", String(on));
}

/** A menu command, as a person picks it: the menu, any submenus, then the item. */
export async function pick(page: Page, menu: string, ...path: string[]): Promise<void> {
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: menu, exact: true }).click();
  for (const [i, label] of path.entries()) {
    const item = menuItem(page, label).last();
    if (i < path.length - 1) await item.hover();
    else await item.click();
  }
}
/**
 * ⛔ **Nothing leaves the window in the leg.** A page or a folder the app asks
 * the opener plugin to open is noted and answered here, never opened on the
 * owner's screen; a native dialog (a folder to pick, a file to save) is
 * answered from the queue a spec fills (`answerDialogs`), and one asked with
 * no answer queued is the test's error.
 *
 * The door is the bridge's own wire: every call the page makes travels as a
 * request to `ipc.localhost`, and the leg answers the opener's and the
 * dialog's itself, as Tauri would (`Tauri-Response: ok`, a JSON body). Found
 * 2026-11-17: a door inside the page replaced `__TAURI_INTERNALS__.invoke`,
 * which Tauri defines read-only, so the assignment did nothing and a Help
 * item opened the real browser. `door` proves itself before any test runs.
 */
const opened: { cmd: string; args: Record<string, unknown> }[] = [];
const dialogAnswers: unknown[] = [];
const doorErrors: string[] = [];
const DOOR = /^https?:\/\/ipc\.localhost\/plugin%3A(opener|dialog)%7C/;
/** A call that, should it ever slip past the door, fails harmlessly: no such path. */
const PROBE = { cmd: "plugin:opener|reveal_item_in_dir", path: "C:\\srcfx-the-door-probe-no-such-path" };

async function door(page: Page): Promise<void> {
  await page.route(DOOR, async (route) => {
    const request = route.request();
    const cors = {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Headers": "*",
      "Access-Control-Allow-Methods": "POST, OPTIONS",
      "Access-Control-Expose-Headers": "Tauri-Response"
    };
    if (request.method() === "OPTIONS") {
      await route.fulfill({ status: 204, headers: cors });
      return;
    }
    const cmd = decodeURIComponent(new URL(request.url()).pathname.slice(1));
    let args: Record<string, unknown> = {};
    try {
      args = (request.postDataJSON() as Record<string, unknown> | null) ?? {};
    } catch {
      // not JSON: noted without its arguments
    }
    opened.push({ cmd, args });
    let answer: unknown = null;
    if (cmd.startsWith("plugin:dialog|")) {
      if (dialogAnswers.length === 0) doorErrors.push(`a native dialog was asked for with no answer queued: ${cmd}`);
      else answer = dialogAnswers.shift();
    }
    await route.fulfill({
      status: 200,
      headers: { ...cors, "Tauri-Response": "ok", "Content-Type": "application/json" },
      body: JSON.stringify(answer)
    });
  });
  // ⛔ The door holds, or no test runs: a probe the leg must note.
  const before = opened.length;
  await invoke(page, PROBE.cmd, { paths: [PROBE.path] }).catch(() => undefined);
  const noted = opened.slice(before).some((o) => o.cmd === PROBE.cmd);
  opened.splice(before);
  if (!noted) throw new Error("the leg's door to the opener and the dialogs does not hold: no test may run");
}

/**
 * What the app asked to open since the leg began, noted and never opened:
 * the opener plugin's and the dialogs' calls the door answered, and what the
 * shell itself kept back in the e2e build (`kept_by_the_leg`: a file opened,
 * a folder revealed, a shell verb), read from its own ledger.
 */
export async function openedSoFar(page: Page): Promise<{ cmd: string; args: Record<string, unknown> }[]> {
  const shell = await invoke<string[]>(page, "e2e_opened").catch(() => [] as string[]);
  return [...opened, ...shell.map((what) => ({ cmd: "shell", args: { what } }))];
}
/** The answers the next native dialogs give, in order: a path, a list of paths, `null` for Cancel, or the label of the button pressed for a question (`ask()` reads "Yes"/"No", `confirm()` "Ok"/"Cancel"). */
export async function answerDialogs(_page: Page, ...answers: unknown[]): Promise<void> {
  dialogAnswers.push(...answers);
}
/**
 * The answers the next native dialogs the app's backend opens give (File ›
 * Open File List…, Export Results…, a question it asks), in order: a path,
 * `null` for Cancel, `true`/`false`. The e2e build's own door (`e2e.rs`);
 * one asked with none queued fails the command, never shows a window.
 */
export async function answerAppDialogs(page: Page, ...answers: unknown[]): Promise<void> {
  for (const answer of answers) await invoke(page, "e2e_answer_dialog", { answer });
}
interface SeenFault {
  error_type: string;
  shown: string;
  at: string;
}

/** Whether the app's process still runs. */
function alive(): boolean {
  if (!appPid) return true;
  try {
    process.kill(appPid, 0);
    return true;
  } catch {
    return false;
  }
}

/** The commands the app has handled, added to those kept. */
async function keepHandled(page: Page): Promise<void> {
  const handled = await invoke<string[]>(page, "e2e_commands").catch(() => [] as string[]);
  mkdirSync(dirname(HANDLED), { recursive: true });
  writeFileSync(HANDLED, JSON.stringify([...new Set([...handledSoFar(), ...handled])].sort()));
}

let browser: Browser | null = null;
let page: Page | null = null;
/** The app's faults already seen: a test fails on the ones after them. */
let faultsSeen = 0;

/**
 * The window a restart left running, for the runner to close at the end.
 */
const RESTARTED = join(process.env.SRC_E2E_DIR ?? ".", "app.json");

/** End a process and its tree: WebView2's own processes, and the indexer it started. */
const kill = (pid: number) =>
  spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"], { stdio: "ignore", windowsHide: true });

/**
 * ⛔ The ended window's WebView2 processes let go of this copy's `Data/webview` on their own time,
 * and a new app started while one still holds it cannot make its window: WebView2 refuses a
 * second browser on the same folder started with other arguments (each launch here draws its own
 * DevTools port), "the requested resource is in use" (found 2026-11-18, the old window had just
 * played sounds in the hover preview). Waited for, and ended if they outstay 20 s.
 */
async function webviewsGone(appDir: string): Promise<void> {
  const folder = join(appDir, "Data", "webview").replaceAll("'", "''");
  const query = `Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like '*${folder}*' }`;
  const left = () =>
    spawnSync("powershell", ["-NoProfile", "-Command", `@(${query}).Count`], {
      encoding: "utf8",
      windowsHide: true
    }).stdout.trim();
  for (const deadline = Date.now() + 20_000; left() !== "0" && Date.now() < deadline; )
    await new Promise((resolve) => setTimeout(resolve, 250));
  spawnSync("powershell", ["-NoProfile", "-Command", `${query} | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }`], {
    stdio: "ignore",
    windowsHide: true
  });
}

/**
 * ⛔ **The app closed and started again on the same `Data/`** — what a person
 * does between two sittings, and the only way to prove something survives it
 * (a setting the indexer must be told again at startup). The page that comes
 * back is returned, and it is the `window` of every test after this one.
 *
 * The launcher's own recipe (`scripts/lib/cdp.mjs`): the same portable copy,
 * its scratch environment, a DevTools port drawn fresh and driven only when
 * the app's own tree holds it, up to four launches. The whole tree is ended
 * first — the indexer with it, so the new app cannot find the old one still
 * answering on its pipe.
 */
let lastStartMs = Number.NaN;
/**
 * How long the last `restartApp` took from the app's launch to its search bar on screen, in ms:
 * the start-up benchmark. ⚠ An upper bound: it holds the leg's own work too (the DevTools port
 * polled every 250 ms, the connection, the door's probe).
 */
export const startedInMs = (): number => lastStartMs;

export async function restartApp(): Promise<Page> {
  const exe = process.env.SRC_APP_EXE;
  const temp = process.env.SRC_APP_TEMP;
  if (!exe || !temp || !browser || !page) throw new Error("restartApp: the leg did not start this window");
  await keepHandled(page);
  await browser.close().catch(() => undefined);
  kill(appPid);
  for (const deadline = Date.now() + 10_000; alive() && Date.now() < deadline; )
    await new Promise((resolve) => setTimeout(resolve, 100));
  // the ended tree lets go of `Data/` a moment after it is gone, its window's browser in its own time
  await new Promise((resolve) => setTimeout(resolve, 1500));
  await webviewsGone(dirname(exe));

  let last = "never started";
  for (let attempt = 1; attempt <= 4; attempt++) {
    const port = await freePort();
    const spawnedAt = performance.now();
    const child = spawn(exe, ["--portable"], {
      cwd: dirname(exe),
      detached: true,
      stdio: "ignore",
      env: scratchEnv(process.env, temp, port)
    });
    child.unref();
    const deadline = Date.now() + 90_000;
    let open = false;
    while (!open && Date.now() < deadline && child.exitCode === null) {
      open = await fetch(`http://127.0.0.1:${port}/json/version`).then(
        (answer) => answer.ok,
        () => false
      );
      if (!open) await new Promise((resolve) => setTimeout(resolve, 250));
    }
    if (open && child.pid) {
      if (!(await heldWithinSoon(port, child.pid))) {
        kill(child.pid);
        throw new Error(`restartApp: port ${port} is held outside the app's tree`);
      }
      appPid = child.pid;
      writeFileSync(RESTARTED, JSON.stringify({ endpoint: `http://127.0.0.1:${port}`, pid: appPid }));
      browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
      page = await appPage(browser);
      await door(page);
      recording = false;
      await recorder(page);
      // A new process: a new ledger of faults.
      faultsSeen = 0;
      await expect(page.getByTestId("search-input")).toBeVisible({ timeout: 60_000 });
      lastStartMs = performance.now() - spawnedAt;
      return page;
    }
    last = child.exitCode === null ? `no DevTools endpoint on port ${port}` : "it exited";
    if (child.pid) kill(child.pid);
    await new Promise((resolve) => setTimeout(resolve, 2000));
  }
  throw new Error(`restartApp: the app did not come back (${last})`);
}
export const test = base.extend<{ window: Page; guard: void }, { app: void }>({
  app: [
    // eslint-disable-next-line no-empty-pattern
    async ({}, provide) => {
      if (!ENDPOINT) throw new Error("run the app leg with `npm run test:e2e:app` at the repo root");
      // ⛔ A window a restart left is the app now (found 2026-11-17: after a
      // failed test Playwright starts a new worker, which went back to the
      // first window's port, gone with it, and every test after failed).
      // The runner deletes `app.json` at the start of each run.
      const restarted = existsSync(RESTARTED)
        ? (JSON.parse(readFileSync(RESTARTED, "utf8")) as { endpoint: string; pid: number })
        : null;
      if (restarted) appPid = restarted.pid;
      browser = await chromium.connectOverCDP(restarted?.endpoint ?? ENDPOINT);
      page = await appPage(browser);
      await door(page);
      faultsSeen = (await invoke<SeenFault[]>(page, "e2e_faults").catch(() => [])).length;
      await provide();
      // ⚠ Disconnects: for a CDP-connected browser this leaves the app running.
      await browser.close().catch(() => undefined);
    },
    { scope: "worker", auto: true }
  ],
  // eslint-disable-next-line no-empty-pattern
  window: async ({}, provide) => {
    if (!page) throw new Error("the app leg has no window");
    // A test that failed with a menu or a dialog open leaves it over the
    // window: closed here, so one failure never fails the tests after it.
    for (let tries = 0; tries < 3; tries++) {
      const open = await page.locator("[role=menu]:visible, [role=dialog]:visible").count();
      if (!open) break;
      await page.keyboard.press("Escape");
    }
    await provide(page);
  },
  guard: [
    async ({ window: started }, provide, testInfo) => {
      const errors: string[] = [];
      const bridge = (url: string) => url.includes("ipc.localhost");
      const onConsole = (message: { type(): string; text(): string }) => {
        if (message.type() === "error") errors.push(`console: ${message.text()}`);
      };
      const onPageError = (error: Error) => errors.push(`exception: ${error.message}`);
      const onFailed = (request: { url(): string; failure(): { errorText: string } | null }) => {
        const why = request.failure()?.errorText ?? "";
        if (bridge(request.url()) && !why.includes("ERR_ABORTED"))
          errors.push(`bridge request failed: ${request.url()} ${why}`);
      };
      started.on("console", onConsole);
      started.on("pageerror", onPageError);
      started.on("requestfailed", onFailed);
      await recorder(started).catch(() => {});
      await started.evaluate(() => window.__e2eGuard?.fresh()).catch(() => {});
      await provide();
      started.off("console", onConsole);
      started.off("pageerror", onPageError);
      started.off("requestfailed", onFailed);
      // ⚠ The page in use now: a test that restarted the app ends on another.
      const now = page ?? started;
      const recorded = await now
        .evaluate(() => {
          const guard = window.__e2eGuard;
          if (!guard) return null;
          const out = { errors: guard.errors.splice(0), worked: [...guard.worked], slow: guard.slow.splice(0) };
          guard.worked.clear();
          sessionStorage.removeItem("e2e.worked");
          return out;
        })
        .catch(() => null);
      if (recorded) {
        // The page raises an uncaught exception once to the recorder and once to CDP.
        for (const error of recorded.errors) if (!errors.includes(error)) errors.push(error);
        if (recorded.slow.length) {
          testInfo.annotations.push({ type: "slow bridge call", description: recorded.slow.join(", ") });
          console.log(`  slow bridge calls in "${testInfo.title}": ${recorded.slow.join(", ")}`);
        }
        mkdirSync(dirname(TOUCHED), { recursive: true });
        appendFileSync(
          TOUCHED,
          `${JSON.stringify({ test: testInfo.titlePath.join(" › "), worked: recorded.worked })}\n`
        );
      }
      // The app's own faults since the last test: its failures, and where.
      const faults = await invoke<SeenFault[]>(now, "e2e_faults").catch(() => null);
      if (faults === null) errors.push("fault: the faults door did not answer");
      else {
        for (const fault of faults.slice(faultsSeen))
          errors.push(`fault: ${fault.error_type}: ${fault.shown} at ${fault.at}`);
        faultsSeen = faults.length;
      }
      errors.push(...doorErrors.splice(0));
      if (!alive()) errors.push("the app closed while the test ran");
      await keepHandled(now);
      const allowed = allowedIn(testInfo);
      const left = errors.filter((e) => !allowed.some((pattern) => pattern.test(e)));
      expect(left, "the guard: no error while the test ran").toEqual([]);
    },
    { auto: true }
  ]
});

export { expect };
