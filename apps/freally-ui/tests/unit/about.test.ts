// Help → About says the version that is running.
//
// Found 2026-11-16: the dialog wrote "Version 0.19.84", a constant, while
// the app was 0.23.2 (Settings → About read the running process already,
// and its comment says the constant there "had drifted three releases
// behind"; the dialog kept one). The version comes from the process, as
// the installer and the updater have it (`app_environment`).

import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, waitFor } from "@testing-library/svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import AboutDialog from "../../src/components/dialogs/AboutDialog.svelte";

afterEach(cleanup);

/** The dialog's version line, without the isolation marks Fluent puts round a placeable. */
const versionOf = (root: Element) =>
  (root.querySelector(".version")?.textContent ?? "").replace(/[\u2068\u2069]/g, "");

function bridge(version: string | (() => Promise<never>)) {
  setIpcMock(async <T,>(cmd: string): Promise<T> => {
    if (cmd !== "app_environment") return null as T;
    if (typeof version === "function") return version();
    return { version, portable: false, data_dir: null } as T;
  });
}

describe("Help → About", () => {
  it("says the version the running process reports", async () => {
    bridge("0.24.0");
    const { container } = render(AboutDialog, { props: { open: true, onClose: () => {} } });
    await waitFor(() => expect(versionOf(container)).toBe("Version 0.24.0"));
  });

  it("says no version it was not told, while it asks and if the asking fails", async () => {
    let fail!: (e: Error) => void;
    bridge(() => new Promise((_, reject) => (fail = reject)));
    const { container } = render(AboutDialog, { props: { open: true, onClose: () => {} } });
    const version = () => versionOf(container);
    expect(version()).toBe("Version …");
    fail(new Error("the bridge is gone"));
    await new Promise((settle) => setTimeout(settle, 0));
    expect(version()).toBe("Version …");
  });

  it("writes no version of its own", () => {
    const source = readFileSync("src/components/dialogs/AboutDialog.svelte", "utf8");
    expect(source).not.toMatch(/\b\d+\.\d+\.\d+\b/);
  });
});
