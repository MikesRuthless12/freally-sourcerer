// Options › Search From Another PC (Build 13, TASK-070): says what went wrong and keeps
// saying it (Build 4 closeout's code review: a failure's Report button was wiped by an
// earlier toast's timer), shows the token once, and says where it listens.

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";

import { setIpcMock } from "../../src/lib/ipc/client";
import { networkStore } from "../../src/lib/stores/network.svelte";
import HttpsServerPanel from "../../src/components/settings/panels/HttpsServerPanel.svelte";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
  networkStore.shownToken = null;
  networkStore.status = { ...networkStore.status, server_on: false, listening: null, error: null, token_set: false };
});

const settle = async () => {
  for (let i = 0; i < 5; i++) await tick();
};
const toast = (root: Element) => root.querySelector(".toast")?.textContent ?? "";
/** The panel's "Make a new token" button: the last text button. */
const newTokenButton = (root: Element) => [...root.querySelectorAll("button.freally-textbutton")].at(-1)!;

describe("Options › Search From Another PC", () => {
  it("a new token that fails says so, and is no unhandled rejection", async () => {
    vi.spyOn(networkStore, "newToken").mockRejectedValue(new Error("the store is locked"));
    const { container } = render(HttpsServerPanel);
    await fireEvent.click(newTokenButton(container));
    await settle();
    expect(toast(container)).toContain("the store is locked");
  });

  it("a new token's timer never wipes a failure shown after it", async () => {
    vi.useFakeTimers();
    vi.spyOn(networkStore, "newToken").mockResolvedValue();
    vi.spyOn(networkStore, "start").mockRejectedValue(new Error("port 7437 is taken"));
    const { container } = render(HttpsServerPanel);
    await fireEvent.click(newTokenButton(container));
    await settle();
    expect(toast(container)).toContain("New token made");
    await fireEvent.click(container.querySelector("#ns-running")!);
    await settle();
    expect(toast(container)).toContain("port 7437 is taken");
    vi.advanceTimersByTime(3500);
    await settle();
    expect(toast(container)).toContain("port 7437 is taken");
  });

  it("shows the token once, with a way to copy it, and where it listens", async () => {
    networkStore.status = {
      ...networkStore.status,
      server_on: true,
      listening: "0.0.0.0:7437",
      fingerprint: "AB:CD",
      token_set: true
    };
    networkStore.shownToken = "0123abcd";
    const { container } = render(HttpsServerPanel);
    await settle();
    expect(container.querySelector('[data-testid="lan-token"]')?.textContent).toBe("0123abcd");
    expect(container.querySelector('[data-testid="lan-state"]')?.textContent).toContain("0.0.0.0:7437");
    expect(container.querySelector('[data-testid="lan-fingerprint"]')?.textContent).toBe("AB:CD");
    // Options opened again: the token is never shown twice.
    const now = networkStore.status;
    setIpcMock(async <T,>(): Promise<T> => now as T);
    await networkStore.hydrate();
    setIpcMock(null);
    await settle();
    expect(container.querySelector('[data-testid="lan-token"]')).toBeNull();
  });
});
