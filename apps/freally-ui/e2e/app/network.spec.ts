import type { Page } from "@playwright/test";

import { FIXTURES, allowErrors, expect, invoke, openOptions, openedSoFar, pick, search, switchTo, test } from "./window";

/**
 * Build 13 on the real app (TASK-070, 071; the owner's design of 2026-12-05). The app turns
 * its own server on, on the loopback address so nothing is opened past this machine (and
 * Windows asks nothing), then connects to itself as another PC would: the address and the
 * token, the certificate compared first, the search answered over the wire with each row
 * badged, a row from there never opened here, then disconnects, forgets the PC, and turns
 * the server off: nothing listens.
 */

interface NetworkStatus {
  server_on: boolean;
  listening: string | null;
  fingerprint: string | null;
  token_set: boolean;
}

const status = (page: Page) => invoke<NetworkStatus>(page, "network_status");
/** A port no other part of the leg takes. */
const PORT = 18437;

test("Options › Search From Another PC: on, where it listens, the token once, the certificate; off, nothing listens @network @lan-connect", async ({
  window: page
}, testInfo) => {
  // The app's own refusal is asked below, on purpose: a remote path is never opened here.
  allowErrors(testInfo, /connected to another PC/);

  // The server, on.
  let options = await openOptions(page, "Search From Another PC");
  expect((await status(page)).server_on).toBe(false);
  await options.getByLabel("Listen on address", { exact: true }).fill("127.0.0.1");
  await options.getByLabel("Listen on port", { exact: true }).fill(String(PORT));
  await switchTo(options.getByLabel("Let other PCs search this one", { exact: true }), true);
  await expect(options.getByTestId("lan-state")).toContainText(`127.0.0.1:${PORT}`);
  expect((await status(page)).listening).toBe(`127.0.0.1:${PORT}`);
  const token = (await options.getByTestId("lan-token").textContent())?.trim() ?? "";
  expect(token).toMatch(/^[0-9a-f]{48}$/);
  const fingerprint = (await options.getByTestId("lan-fingerprint").textContent())?.trim() ?? "";
  expect(fingerprint).toMatch(/^([0-9A-F]{2}:){31}[0-9A-F]{2}$/);
  await options.getByRole("button", { name: "Copy the token", exact: true }).click();
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden();

  // Connected to it, as another PC would: the certificate compared before anything is sent.
  await pick(page, "Tools", "Connect to Another Sourcerer…");
  const dialog = page.getByRole("dialog", { name: "Connect to Another Sourcerer" });
  await dialog.getByLabel("Address:").fill(`127.0.0.1:${PORT}`);
  await dialog.getByLabel("Token:").fill(token);
  await dialog.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(dialog.getByTestId("connect-fingerprint")).toHaveText(fingerprint);
  await dialog.getByRole("button", { name: "They match: connect", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByTestId("status-remote")).toContainText("Searching");

  // Its search, over the wire: each row badged, never opened here.
  await search(page, "srcfx-notes");
  const rows = page.locator('section.lens[data-lens="filename"]').getByRole("option");
  await expect(rows.first()).toBeVisible();
  await expect(rows.first().getByTestId("remote-badge")).toBeVisible();
  const before = (await openedSoFar(page)).length;
  await rows.first().dblclick();
  expect((await openedSoFar(page)).length).toBe(before);
  // And the app itself refuses: while connected, no path is opened here, whoever asks.
  await expect(invoke(page, "files_open", { path: FIXTURES })).rejects.toThrow(/connected to another PC/);

  // Options › Other PCs lists it, searched now.
  options = await openOptions(page, "Other PCs");
  await expect(options.getByTestId("lan-remote")).toHaveCount(1);
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();

  // Disconnected: this PC's own index again, no badge.
  await pick(page, "Tools", "Disconnect from Another Sourcerer");
  await expect(page.getByTestId("status-remote")).toHaveCount(0);
  await search(page, "srcfx-notes");
  await expect(rows.first()).toBeVisible();
  await expect(rows.first().getByTestId("remote-badge")).toHaveCount(0);

  // A new token: shown once, and the old one stops working at once (TASK-070's design).
  options = await openOptions(page, "Search From Another PC");
  await options.getByRole("button", { name: "Make a new token", exact: true }).click();
  await expect(options.getByTestId("lan-token")).not.toHaveText(token);
  const fresh = (await options.getByTestId("lan-token").textContent())?.trim() ?? "";
  expect(fresh).toMatch(/^[0-9a-f]{48}$/);
  expect((await status(page)).token_set).toBe(true);
  await options.getByRole("button", { name: "OK", exact: true }).click();
  await expect(options).toBeHidden();
  // The refusal of the old token is asked below, on purpose.
  allowErrors(testInfo, /token/i);
  await pick(page, "Tools", "Connect to Another Sourcerer…");
  await dialog.getByLabel("Address:").fill(`127.0.0.1:${PORT}`);
  await dialog.getByLabel("Token:").fill(token);
  await dialog.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(dialog.getByRole("alert")).toHaveText("The token was refused.");
  await dialog.getByLabel("Token:").fill(fresh);
  await dialog.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByTestId("status-remote")).toContainText("Searching");
  await pick(page, "Tools", "Disconnect from Another Sourcerer");
  await expect(page.getByTestId("status-remote")).toHaveCount(0);

  // Forgotten, and the server off: nothing listens.
  options = await openOptions(page, "Other PCs");
  await options.getByRole("button", { name: /^Forget / }).click();
  await expect(options.getByTestId("lan-remotes-none")).toBeVisible();
  await options.getByRole("navigation").getByRole("button", { name: "Search From Another PC", exact: true }).click();
  await switchTo(options.getByLabel("Let other PCs search this one", { exact: true }), false);
  await expect(options.getByTestId("lan-state")).toHaveText("Off: nothing listens.");
  expect((await status(page)).listening).toBeNull();
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
