import type { Page } from "@playwright/test";

import { expect, invoke, openOptions, switchTo, test } from "./window";

/**
 * Options › Network on the real app (TASK-031C): the HTTP / HTTPS server's
 * and the ETP / FTP API's controls, each read back from the indexer. ⚠ No
 * server is built yet: starting one records it and listens on nothing (the
 * README says both are planned; said every run as known unwired, Live-To-Do
 * record 49). The bind is the loopback address all the same, so the day one
 * is built this test opens nothing past this machine.
 */

interface NetworkStatus {
  https_running: boolean;
  https_bind?: string | null;
  https_port?: number | null;
  https_token_fingerprint?: string | null;
  api_running: boolean;
  api_port?: number | null;
}

const status = (page: Page) => invoke<NetworkStatus>(page, "network_status");

test("Options › Network: the HTTPS server's and the API's controls reach the indexer @network", async ({
  window: page
}) => {
  const options = await openOptions(page, "HTTP / HTTPS Server");
  await options.getByLabel("Bind to interfaces", { exact: true }).fill("127.0.0.1");
  await options.getByLabel("Listen on port", { exact: true }).fill("18443");
  await options.getByLabel("Force HTTPS", { exact: true }).check();
  await options.getByLabel("Force HTTPS", { exact: true }).uncheck();
  await options.getByLabel("Legacy HTTP-basic auth", { exact: true }).check();
  await options.getByLabel("Legacy HTTP-basic auth", { exact: true }).uncheck();

  const https = options.getByLabel("Enable HTTPS server", { exact: true });
  await switchTo(https, true);
  await expect.poll(async () => (await status(page)).https_running).toBe(true);
  const started = await status(page);
  expect([started.https_bind, started.https_port]).toEqual(["127.0.0.1", 18443]);

  const before = started.https_token_fingerprint;
  await options.getByRole("button", { name: "Token regenerate", exact: true }).click();
  await expect.poll(async () => (await status(page)).https_token_fingerprint).not.toBe(before);

  await switchTo(https, false);
  await expect.poll(async () => (await status(page)).https_running).toBe(false);

  await options.getByRole("navigation").getByRole("button", { name: "ETP / FTP API", exact: true }).click();
  await options.getByLabel("Listen on port", { exact: true }).fill("18421");
  await options.getByLabel("Legacy plain FTP/ETP support", { exact: true }).check();
  await options.getByLabel("Legacy plain FTP/ETP support", { exact: true }).uncheck();
  const api = options.getByLabel("Enable API server", { exact: true });
  await switchTo(api, true);
  await expect.poll(async () => (await status(page)).api_running).toBe(true);
  expect((await status(page)).api_port).toBe(18421);
  await switchTo(api, false);
  await expect.poll(async () => (await status(page)).api_running).toBe(false);

  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
