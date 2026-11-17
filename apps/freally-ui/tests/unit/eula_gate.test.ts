// The first-run EULA gate (the owner, 2026-11-17: every app's EULA form is
// Freally File Manager's, from `Freally Bugs/eula-kit`). Pinned here: the form
// is the kit's, I Agree waits for the end of the agreement, Agree records and
// opens the app, Decline quits recording nothing, a failed record keeps the
// gate up and says why, and About reads the agreement again in the same frame.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";

import EulaGate from "../../src/components/dialogs/EulaGate.svelte";
import AboutDialog from "../../src/components/dialogs/AboutDialog.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";

const TEXT = "# Freally Sourcerer — End User License Agreement (EULA)\n\n## 1. License grant\nYou may use it.";
let calls: string[] = [];
let accepted = false;
let acceptFails = false;

beforeEach(() => {
  calls = [];
  accepted = false;
  acceptFails = false;
  setIpcMock(async (cmd: string) => {
    calls.push(cmd);
    if (cmd === "eula_status") return { version: "2026-11-17", text: TEXT, accepted };
    if (cmd === "eula_accept") {
      if (acceptFails) throw new Error("disk full");
      return null;
    }
    if (cmd === "eula_decline_quit") return null;
    if (cmd === "app_environment") return { version: "0.26.0", portable: false };
    throw new Error(`no ${cmd} here`);
  });
});

afterEach(() => {
  cleanup();
  setIpcMock(null);
  vi.restoreAllMocks();
});

/** Give the agreement's box something to scroll: 1000 px of text in 200. */
function scrollable() {
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockImplementation(function (this: HTMLElement) {
    return this.classList.contains("eula-text") ? 1000 : 0;
  });
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockImplementation(function (this: HTMLElement) {
    return this.classList.contains("eula-text") ? 200 : 0;
  });
}

const frame = () => new Promise((r) => requestAnimationFrame(() => r(null)));

describe("the first-run EULA gate", () => {
  it("shows the kit's form, and I Agree waits for the end of the agreement", async () => {
    scrollable();
    const onAccepted = vi.fn();
    const view = render(EulaGate, { props: { onAccepted } });
    const form = await view.findByRole("dialog", { name: "End User License Agreement" });
    expect(form.closest(".eula-gate")).not.toBeNull();
    expect(view.getByTestId("eula-version").textContent).toContain("2026-11-17");
    const agree = view.getByTestId("eula-agree") as HTMLButtonElement;
    await frame();
    expect(agree.disabled).toBe(true);
    expect(view.getByTestId("eula-hint").textContent).toBe('Scroll to the end to enable "I Agree".');

    const box = view.getByTestId("eula-text");
    box.scrollTop = 800;
    await fireEvent.scroll(box);
    expect(agree.disabled).toBe(false);
    await fireEvent.click(agree);
    await vi.waitFor(() => expect(onAccepted).toHaveBeenCalledTimes(1));
    expect(calls).toContain("eula_accept");
  });

  it("Decline & Quit quits and records nothing", async () => {
    const view = render(EulaGate, { props: { onAccepted: vi.fn() } });
    await fireEvent.click(await view.findByTestId("eula-decline"));
    expect(calls).toContain("eula_decline_quit");
    expect(calls).not.toContain("eula_accept");
  });

  it("an accepted agreement opens the app at once, with no form", async () => {
    accepted = true;
    const onAccepted = vi.fn();
    const view = render(EulaGate, { props: { onAccepted } });
    await vi.waitFor(() => expect(onAccepted).toHaveBeenCalledTimes(1));
    expect(view.queryByTestId("eula")).toBeNull();
  });

  it("a failed record keeps the gate up and says why", async () => {
    acceptFails = true;
    const onAccepted = vi.fn();
    const view = render(EulaGate, { props: { onAccepted } });
    const agree = (await view.findByTestId("eula-agree")) as HTMLButtonElement;
    await vi.waitFor(() => expect(agree.disabled).toBe(false));
    await fireEvent.click(agree);
    const error = await view.findByTestId("eula-error");
    expect(error.textContent).toContain("Could not record acceptance");
    expect(error.textContent).toContain("disk full");
    expect(onAccepted).not.toHaveBeenCalled();
  });
});

describe("Help › About", () => {
  it("reads the agreement again in the same frame, with one Close", async () => {
    const view = render(AboutDialog, { props: { open: true, onClose: () => {} } });
    await fireEvent.click(view.getByRole("button", { name: "End User License Agreement" }));
    const review = await view.findByTestId("eula");
    expect(review.textContent).toContain("License grant");
    expect(view.queryByTestId("eula-agree")).toBeNull();
    await fireEvent.click(view.getByTestId("eula-close"));
    expect(view.queryByTestId("eula")).toBeNull();
  });
});
