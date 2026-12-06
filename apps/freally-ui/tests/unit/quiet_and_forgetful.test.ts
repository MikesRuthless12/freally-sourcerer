// Gemini's review, S-43 (2026-12-01): every result row clicked and every
// preview wrote the file's full path to the webview's console, and the
// "Connect to FTP server" dialog kept the password typed after OK (its
// successor since Build 13, Connect to Another Sourcerer, the token).

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import ConnectEndpointDialog from "../../src/components/dialogs/ConnectEndpointDialog.svelte";

const SRC = join(__dirname, "..", "..", "src");

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return /-kit$/.test(name) ? [] : sources(path);
    return /\.(svelte|ts)$/.test(name) ? [path] : [];
  });
}

afterEach(cleanup);

describe("what the app keeps to itself", () => {
  it("nothing in the app writes to the console but its warnings and errors", () => {
    const chatty = sources(SRC).flatMap((f) =>
      readFileSync(f, "utf8")
        .split(/\r?\n/)
        .map((line, i) => ({ line, at: `${f.slice(SRC.length + 1)}:${i + 1}` }))
        .filter(({ line }) => /console\.(log|debug|info)\(/.test(line))
        .map(({ at }) => at)
    );
    expect(chatty).toEqual([]);
  });

  it("the connect dialog forgets the token once it has connected", async () => {
    // Build 13 (TASK-071): the dialog asks the certificate first, then connects.
    setIpcMock(async <T,>(cmd: string): Promise<T> => {
      const answers: Record<string, unknown> = {
        remote_probe: { fingerprint: "AB:CD", known: false, changed: false, has_token: false },
        remote_connect: { address: "192.168.1.20", name: "DESK", fingerprint: "AB:CD" },
        remote_known: [],
        remote_search: { rows: [], truncated: false }
      };
      return (answers[cmd] ?? {}) as T;
    });
    const { container } = render(ConnectEndpointDialog, { open: true, onClose: () => {} });
    const host = container.querySelector<HTMLInputElement>('input[type="text"]')!;
    const token = container.querySelector<HTMLInputElement>('input[type="password"]')!;
    await fireEvent.input(host, { target: { value: "192.168.1.20" } });
    await fireEvent.input(token, { target: { value: "s3cret" } });
    await fireEvent.submit(container.querySelector("form")!);
    for (let i = 0; i < 6; i++) await tick();
    expect(container.querySelector('[data-testid="connect-fingerprint"]')?.textContent).toBe("AB:CD");
    await fireEvent.submit(container.querySelector("form")!);
    for (let i = 0; i < 12; i++) await tick();
    expect(container.querySelector<HTMLInputElement>('input[type="password"]')?.value ?? "").toBe("");
  });
});
