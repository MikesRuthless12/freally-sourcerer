// Gemini's review, S-43 (2026-12-01): every result row clicked and every
// preview wrote the file's full path to the webview's console, and the
// "Connect to FTP server" dialog kept the password typed after OK.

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

  it("the FTP dialog forgets the password once OK is pressed", async () => {
    setIpcMock(async <T,>(): Promise<T> => ({}) as T);
    const { container } = render(ConnectEndpointDialog, { open: true, onClose: () => {} });
    const host = container.querySelector<HTMLInputElement>('input[type="text"]')!;
    const password = container.querySelector<HTMLInputElement>('input[type="password"]')!;
    await fireEvent.input(host, { target: { value: "ftp.example" } });
    await fireEvent.input(password, { target: { value: "s3cret" } });
    await fireEvent.submit(container.querySelector("form")!);
    for (let i = 0; i < 6; i++) await tick();
    expect(container.querySelector<HTMLInputElement>('input[type="password"]')?.value ?? "").toBe("");
  });
});
