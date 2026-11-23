import { spawnSync } from "node:child_process";

import { appProcessId, expect, FIXTURES, invoke, test } from "./window";

/** The style of a window built never to take focus: of the app's windows, the intro's alone. */
const WS_EX_NOACTIVATE = 0x0800_0000;

/**
 * The top-level window Windows finds under the primary screen's centre: the process that owns it,
 * its extended style, and its title and class, so a failure says which window it was.
 */
function ownerAtScreenCentre(): { pid: number; exStyle: number; window: string } {
  const script = `Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Hit {
  [StructLayout(LayoutKind.Sequential)] public struct Pt { public int X; public int Y; }
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Pt p);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int index);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
}
'@
$p = New-Object Hit+Pt; $p.X = [int]([Hit]::GetSystemMetrics(0) / 2); $p.Y = [int]([Hit]::GetSystemMetrics(1) / 2)
$top = [Hit]::GetAncestor([Hit]::WindowFromPoint($p), 2); $id = [uint32]0
[void][Hit]::GetWindowThreadProcessId($top, [ref]$id)
$t = New-Object System.Text.StringBuilder 256; $c = New-Object System.Text.StringBuilder 256
[void][Hit]::GetWindowText($top, $t, 256); [void][Hit]::GetClassName($top, $c, 256)
"$id|$([Hit]::GetWindowLong($top, -20))|$($t.ToString()) ($($c.ToString()))"`;
  const out = spawnSync(
    "powershell",
    ["-NoProfile", "-EncodedCommand", Buffer.from(script, "utf16le").toString("base64")],
    { encoding: "utf8", windowsHide: true }
  );
  const [pid, exStyle, ...window] = out.stdout.trim().split("|");
  return { pid: Number(pid), exStyle: Number(exStyle), window: window.join("|") };
}

/**
 * The Freally intro (the owner, 2026-11-17: every app opens with its own, a Freally staple): its
 * own transparent window plays Sourcerer's scene and trap beat, then hands over to the app's
 * window. Photographed while it plays, if the leg reaches it in time; proven played through
 * either way, from the app itself, and the app's window shown after it.
 *
 * ⛔ It takes no mouse (the owner, 2026-11-22: "ensure that the mouse cursor doesn't change to the
 * circle with the dot during the intro and that I can still click on other apps while the intro is
 * going"): while it plays, the window under the screen's centre, where the icon is, is not the
 * app's, and its page draws no ring. Checked first, while the intro is still there; the run says
 * whether it was.
 */
test("the Freally intro plays through, takes no mouse and hands over to the app @intro", async ({
  window: page
}, info) => {
  const splash = page
    .context()
    .browser()
    ?.contexts()
    .flatMap((context) => context.pages())
    .find((p) => /splash\.html/.test(p.url()));
  let checked = false;
  if (splash && !splash.isClosed()) {
    const owner = ownerAtScreenCentre();
    // The app's own window carries the same title and class as the intro's, and takes the
    // screen's centre the moment the intro hands over: the intro's is told apart by its style,
    // the one window of the app built never to take focus (WS_EX_NOACTIVATE). A reading that
    // found the app's window was taken after the hand-over, and does not count (Build 8's leg,
    // 2026-11-22, under load: told only the owning process, it failed on such a reading).
    const app = owner.pid === appProcessId();
    const intro = app && (owner.exStyle & WS_EX_NOACTIVATE) !== 0;
    // Only a reading taken while the intro was still open counts (it never opens again).
    if (!splash.isClosed() && (intro || !app)) {
      expect(intro, `a click at the icon goes through the intro to what is beneath, not "${owner.window}"`).toBe(false);
      const ring = await splash
        .evaluate(() => document.documentElement.classList.contains("freally-cursor-on"))
        .catch(() => null);
      expect(ring, "the intro's page draws no ring").not.toBe(true);
      checked = true;
    }
    // The intro first, then the app (TASK-037A), read from the app. A reading of "shown" counts
    // against it only if the intro is still open a moment later (its hand-over closes it first).
    const shownDuring = await invoke<boolean>(page, "e2e_main_shown");
    await page.waitForTimeout(300);
    if (!splash.isClosed()) expect(shownDuring, "the app's window waits for the intro").toBe(false);
    const figure = splash.getByTestId("splash-figure");
    await expect(figure).toBeVisible({ timeout: 10_000 }).catch(() => {});
    if (!splash.isClosed()) {
      await info.attach("intro", { body: await splash.screenshot().catch(() => Buffer.alloc(0)), contentType: "image/png" });
    }
  }
  const said = checked ? "checked while it played" : "NOT CHECKED: the intro had ended before the leg reached it";
  info.annotations.push({ type: "the intro takes no mouse", description: said });
  console.log(`  the intro takes no mouse: ${said}`);
  await expect.poll(() => invoke<boolean>(page, "splash_seen"), { timeout: 30_000 }).toBe(true);
  await expect.poll(() => invoke<boolean>(page, "e2e_main_shown"), { timeout: 15_000 }).toBe(true);
  await expect.poll(() => page.evaluate(() => document.visibilityState), { timeout: 15_000 }).toBe("visible");
});

/**
 * Before anything else, the EULA (the owner, 2026-11-17: every app's form is
 * Freally File Manager's, from the eula-kit). Nothing of the app is there
 * until it is accepted; I Agree waits for the end of the agreement; the
 * acceptance is kept, read back from the app itself.
 */
test("the EULA first, in the fleet's one form: I Agree waits for the end @eula", async ({ window: page }, info) => {
  const form = page.getByTestId("eula");
  await expect(form).toBeVisible({ timeout: 60_000 });
  // exact: the agreement's own Markdown has a heading that holds these words too
  await expect(form.getByRole("heading", { name: "End User License Agreement", exact: true })).toBeVisible();
  await expect(form.getByTestId("eula-version")).toHaveText(/\d{4}-\d{2}-\d{2}/);
  // Nothing behind it: not the wizard, not the search bar.
  await expect(page.getByRole("dialog", { name: "First-run wizard" })).toHaveCount(0);
  await expect(page.getByTestId("search-input")).toHaveCount(0);

  const agree = form.getByTestId("eula-agree");
  await expect(agree).toBeDisabled();
  const box = form.getByTestId("eula-text");
  await box.evaluate((el) => {
    el.scrollTop = el.scrollHeight;
    el.dispatchEvent(new Event("scroll"));
  });
  await expect(form.getByTestId("eula-hint")).toHaveText("Thanks for reading.");
  await expect(agree).toBeEnabled();
  // the form as a person sees it, read to the end (shown to the owner beside the old one)
  await info.attach("eula", { body: await page.screenshot(), contentType: "image/png" });
  await agree.click();
  await expect(form).toBeHidden();
  expect((await invoke<{ accepted: boolean }>(page, "eula_status")).accepted).toBe(true);
});

/**
 * The first run, answered once, first: the wizard is given the leg's own
 * folder (`scripts/lib/e2e-fixtures.mjs`) to index — the one folder this app
 * ever walks in the leg — then English and the dark theme. When it closes,
 * the folder is indexed and its files are found by name.
 */
test("the first run: the leg's own folder, English, dark; then its files are found @first-run", async ({
  window: page
}) => {
  const wizard = page.getByRole("dialog", { name: "First-run wizard" });
  await expect(wizard).toBeVisible({ timeout: 60_000 });

  // Step 1: the folder to index, typed as a person pastes one.
  await wizard.getByPlaceholder("…or paste a path").fill(FIXTURES);
  await wizard.getByRole("button", { name: "Add", exact: true }).click();
  await expect(wizard.getByText(FIXTURES, { exact: true })).toBeVisible();
  await wizard.getByRole("button", { name: "Next" }).click();

  // Step 2: the language.
  await wizard.getByRole("combobox").selectOption("en");
  await wizard.getByRole("button", { name: "Next" }).click();

  // Step 3: the theme.
  // the kit's segmented switch (Build 5.9, TASK-028): one of three, a radio
  await wizard.getByRole("radio", { name: "Dark", exact: true }).click();
  await wizard.getByRole("button", { name: "Finish" }).click();
  await expect(wizard).toBeHidden();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  // ⛔ Kept, not only shown (found 2026-11-17: the wizard's answers, its own
  // "done" among them, lasted until the app closed, so it came back at every
  // start): the app's own settings, read back from the backend.
  await expect
    .poll(async () => {
      const kept = await invoke<Record<string, unknown>>(page, "settings_get");
      return { done: kept.first_run_complete, theme: kept.theme, locale: kept.locale };
    })
    .toEqual({ done: true, theme: "dark", locale: "en" });

  // The folder is indexed: a file two folders down is found by its name. The
  // results are a snapshot of the search as typed, and the scan runs on as the
  // wizard closes: searched again (F5) until it has landed, as a person would.
  const search = page.getByTestId("search-input");
  await search.fill("srcfx-nested-file");
  const nested = page.getByRole("option", { name: /srcfx-nested-file\.txt/ }).first();
  await expect
    .poll(
      async () => {
        if (await nested.isVisible()) return true;
        await search.press("F5");
        return nested.isVisible();
      },
      { timeout: 60_000, intervals: [500] }
    )
    .toBe(true);
});
