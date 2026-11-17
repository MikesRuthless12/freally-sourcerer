// Options › HTTPS Server says what went wrong and keeps saying it (Build 4
// closeout's code review): a token rotation that failed was an unhandled
// rejection with no message and no Report button, and its 3 s timer wiped
// whatever toast was showing by then, a start failure's Report button
// included.

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";

import { networkStore } from "../../src/lib/stores/network.svelte";
import HttpsServerPanel from "../../src/components/settings/panels/HttpsServerPanel.svelte";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

const settle = async () => {
  for (let i = 0; i < 5; i++) await tick();
};
const toast = (root: Element) => root.querySelector(".toast")?.textContent ?? "";

describe("Options › HTTPS Server", () => {
  it("a token rotation that fails says so, and is no unhandled rejection", async () => {
    // (Its Report button draws when Rust recorded the failure; that is the
    // button's own test, report.test.ts.)
    vi.spyOn(networkStore, "regenToken").mockRejectedValue(new Error("the store is locked"));
    const { container } = render(HttpsServerPanel);
    // the panel's one text button: its on/off rows are buttons too since the switch (TASK-029)
    await fireEvent.click(container.querySelector("button.freally-textbutton")!);
    await settle();
    expect(toast(container)).toContain("the store is locked");
  });

  it("a rotation's timer never wipes a failure shown after it", async () => {
    vi.useFakeTimers();
    vi.spyOn(networkStore, "regenToken").mockResolvedValue();
    vi.spyOn(networkStore, "startHttps").mockRejectedValue(new Error("port 8443 is taken"));
    const { container } = render(HttpsServerPanel);
    // the panel's one text button: its on/off rows are buttons too since the switch (TASK-029)
    await fireEvent.click(container.querySelector("button.freally-textbutton")!);
    await settle();
    expect(toast(container)).toContain("Token rotated");
    await fireEvent.click(container.querySelector("#ns-running")!);
    await settle();
    expect(toast(container)).toContain("port 8443 is taken");
    vi.advanceTimersByTime(3500);
    await settle();
    expect(toast(container)).toContain("port 8443 is taken");
  });
});
