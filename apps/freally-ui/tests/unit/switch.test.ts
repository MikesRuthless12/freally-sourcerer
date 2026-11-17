// ⛔ The on/off switch (Build 5.9, TASK-029): every Options row that is on or off, drawn as the
// hardware set's switch, as Oscillate's Settings draw theirs. Ported input for input from Freally
// Oscillate's `controls/controls.test.tsx` (Toggle) and `hardware/hardware.test.tsx` (the on/off
// switch).

import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

import Switch from "../../src/components/hardware/Switch.svelte";
import Checkbox from "../../src/components/settings/controls/Checkbox.svelte";

afterEach(() => cleanup());

/** The word the switch shows (both are laid, so it is as wide as the longer). */
const shown = () => document.querySelector('.freally-toggle-word[data-shown="true"]')?.textContent;

describe("the on/off switch", () => {
  it("is a switch said by its label, and shows the word for its state", async () => {
    const change = vi.fn();
    const view = render(Switch, { props: { label: "Interface sounds", checked: false, onChange: change, testId: "s" } });
    const toggle = screen.getByRole("switch", { name: "Interface sounds" });
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    expect(shown()).toBe("Off");
    await fireEvent.click(toggle);
    expect(change).toHaveBeenCalledWith(true);
    await view.rerender({ checked: true });
    expect(screen.getByRole("switch").getAttribute("aria-checked")).toBe("true");
    expect(shown()).toBe("On");
  });

  it("keeps one width whichever word it says: both are laid, one is shown", () => {
    const { container } = render(Switch, { props: { label: "x", checked: false, onChange: () => undefined } });
    const words = [...container.querySelectorAll(".freally-toggle-word")];
    expect(words.map((w) => w.getAttribute("data-shown"))).toEqual(["false", "true"]);
    // the drawing is said by the button alone
    expect(container.querySelector(".freally-toggle-body")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("does nothing when disabled", async () => {
    const change = vi.fn();
    render(Switch, { props: { label: "Metronome", checked: false, onChange: change, disabled: true } });
    await fireEvent.click(screen.getByRole("switch"));
    expect(change).not.toHaveBeenCalled();
  });

  it("⛔ says its description with the switch, not only beside it", () => {
    render(Switch, { props: { label: "Metronome", description: "Clicks on every beat.", checked: false, onChange: vi.fn() } });
    expect(screen.getByRole("switch", { name: "Metronome", description: "Clicks on every beat." })).toBeTruthy();
    expect(screen.getByText("Clicks on every beat.")).toBeTruthy();
  });

  it("⛔ says a hint it has no room to draw, and shows it to the pointer", () => {
    render(Switch, { props: { label: "Lock to key", hint: "Every note lands in the scale.", checked: false, onChange: vi.fn() } });
    const toggle = screen.getByRole("switch", { name: "Lock to key", description: "Every note lands in the scale." });
    expect(toggle.closest("label")?.getAttribute("title")).toBe("Every note lands in the scale.");
  });

  it("says both, the line it draws first", () => {
    render(Switch, { props: { label: "Lock to key", description: "Drawn.", hint: "Not drawn.", checked: false, onChange: vi.fn() } });
    expect(screen.getByRole("switch", { description: "Drawn. Not drawn." })).toBeTruthy();
  });

  it("describes nothing it was not given", () => {
    render(Switch, { props: { label: "Metronome", checked: false, onChange: vi.fn() } });
    expect(screen.getByRole("switch").hasAttribute("aria-describedby")).toBe(false);
  });
});

describe("an Options row that is on or off", () => {
  it("is the switch, its id the row's, its state passed through both ways", async () => {
    const change = vi.fn();
    render(Checkbox, { props: { id: "ui-skip-splash", label: "Skip the splash screen", checked: true, onChange: change, description: "Once seen." } });
    const toggle = screen.getByRole("switch", { name: "Skip the splash screen", description: "Once seen." });
    expect(toggle.id).toBe("ui-skip-splash");
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    await fireEvent.click(toggle);
    expect(change).toHaveBeenCalledWith(false);
  });
});
