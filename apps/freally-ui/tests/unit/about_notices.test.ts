// Build 5, TASK-018: About links to the third-party notices, the file
// `xtask third-party-notices` writes from what ships. Shown in the app, so a
// portable copy, with no installed files beside it, shows them too.

import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/svelte";

import AboutDialog from "../../src/components/dialogs/AboutDialog.svelte";
import { setIpcMock } from "../../src/lib/ipc/client";

afterEach(() => {
  cleanup();
  setIpcMock(null);
});

describe("Help › About", () => {
  it("shows the third-party notices", async () => {
    setIpcMock(async () => ({ version: "0.25.0", portable: false }));
    const view = render(AboutDialog, { props: { open: true, onClose: () => {} } });
    const button = view.getByRole("button", { name: "Third-party notices" });
    await fireEvent.click(button);
    const notices = view.getByRole("region", { name: "Third-party notices" });
    expect(notices.textContent).toContain("Third-Party Notices");
    // A crate every build of the app links.
    expect(notices.textContent).toMatch(/\| tauri \| 2\./);
  });
});

// Gemini's review, B-41 (2026-12-01): Settings › About opened
// "THIRD-PARTY-NOTICES.md" by a relative path, which names no file in an
// installed or portable copy, so the notices the licences ask to be shown
// could not be read from there. It shows them as Help › About does.
describe("Settings › About", () => {
  it("shows the third-party notices in the app", async () => {
    setIpcMock(async () => ({ version: "0.25.0", portable: false }));
    const { default: AboutPanel } = await import(
      "../../src/components/settings/panels/AboutPanel.svelte"
    );
    const view = render(AboutPanel);
    await fireEvent.click(view.getByRole("button", { name: /notices/i }));
    const notices = view.getByRole("region", { name: /notices/i });
    expect(notices.textContent).toContain("Third-Party Notices");
  });
});
