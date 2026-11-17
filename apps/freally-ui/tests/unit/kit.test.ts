// ⛔ Freally Oscillate's kit, in Svelte 5 (Build 5.9, TASK-027): each a real control with its role,
// its keys, its name, and disabled meaning disabled. Ported input for input from Oscillate's
// `src/components/kit/kit.test.tsx` and `numberfield.test.tsx`, for the pieces this app takes (the
// cap and the toggle, the dropdown, the segmented switch, the number field, the tooltip, the
// panel's header, LED word and display, a floating layer's place).

import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { createRawSnippet, flushSync } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

import Display from "../../src/components/kit/Display.svelte";
import Dropdown, { type Choice } from "../../src/components/kit/Dropdown.svelte";
import IconButton from "../../src/components/kit/IconButton.svelte";
import IconToggle from "../../src/components/kit/IconToggle.svelte";
import { place } from "../../src/components/kit/layer";
import LedWord from "../../src/components/kit/LedWord.svelte";
import NumberField from "../../src/components/kit/NumberField.svelte";
import PanelHeader from "../../src/components/kit/PanelHeader.svelte";
import Segmented from "../../src/components/kit/Segmented.svelte";
import TooltipLayer, { TIP_DELAY_MS } from "../../src/components/kit/TooltipLayer.svelte";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  document.documentElement.dir = "";
});

const text = (html: string) => createRawSnippet(() => ({ render: () => `<span>${html}</span>` }));

type Hear = "flat" | "phone" | "car";
const HEAR: readonly Choice<Hear>[] = [
  { value: "flat", label: "Flat" },
  { value: "phone", label: "Phone" },
  { value: "car", label: "Car" }
];

/** The dropdown as a caller holds it: its value follows its choice. */
function hearAs(change: (value: string) => void = () => {}) {
  const view = render(Dropdown<Hear>, {
    props: {
      label: "Hear it as",
      value: "flat" as Hear,
      options: HEAR,
      testId: "hear",
      onChange: (next: Hear) => {
        change(next);
        void view.rerender({ value: next });
      }
    }
  });
  return view;
}

describe("the icon button and the icon toggle", () => {
  it("is a real button named by its label, its tooltip the name and the shortcut", async () => {
    const press = vi.fn();
    render(IconButton, { props: { label: "Refresh", shortcut: "F5", onclick: press } });
    const button = screen.getByRole("button", { name: "Refresh" });
    expect(button.getAttribute("data-tip")).toBe("Refresh");
    expect(button.getAttribute("data-tip-key")).toBe("F5");
    await fireEvent.click(button);
    expect(press).toHaveBeenCalledTimes(1);
  });

  it("⛔ disabled, it takes no press and its tooltip says why", async () => {
    const press = vi.fn();
    render(IconButton, { props: { label: "Glue", disabled: true, disabledReason: "Select two rows first", onclick: press } });
    const button = screen.getByRole("button", { name: "Glue" });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(button);
    expect(press).not.toHaveBeenCalled();
    expect(button.getAttribute("data-tip")).toBe("Glue — Select two rows first");
  });

  it("a toggle says its state, flips on a press, and wears the LED pip", async () => {
    const change = vi.fn();
    const view = render(IconToggle, { props: { label: "Repeat", on: false, onChange: change } });
    const toggle = screen.getByRole("button", { name: "Repeat" });
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    expect(toggle.querySelector(".freally-kit-pip")).not.toBeNull();
    await fireEvent.click(toggle);
    expect(change).toHaveBeenCalledWith(true);
    await view.rerender({ on: true });
    expect(screen.getByRole("button", { name: "Repeat" }).getAttribute("aria-pressed")).toBe("true");
  });

  it("⛔ a disabled toggle does not flip", async () => {
    const change = vi.fn();
    render(IconToggle, { props: { label: "Velocity range", on: false, disabled: true, onChange: change } });
    await fireEvent.click(screen.getByRole("button", { name: "Velocity range" }));
    expect(change).not.toHaveBeenCalled();
  });
});

describe("the dropdown: one of many", () => {
  it("is a field with a listbox popup, named by its label, showing its value", () => {
    hearAs();
    const field = screen.getByRole("button", { name: /Hear it as/ });
    expect(field.getAttribute("aria-haspopup")).toBe("listbox");
    expect(field.getAttribute("aria-expanded")).toBe("false");
    expect(field.textContent).toContain("Flat");
  });

  it("opens on a press, ticks the value, and a press on an option chooses and closes", async () => {
    const change = vi.fn();
    hearAs(change);
    await fireEvent.click(screen.getByTestId("hear"));
    const list = screen.getByRole("listbox");
    expect(within(list).getByRole("option", { name: "Flat" }).getAttribute("aria-selected")).toBe("true");
    await fireEvent.click(within(list).getByRole("option", { name: "Car" }));
    expect(change).toHaveBeenCalledWith("car");
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(screen.getByTestId("hear").textContent).toContain("Car");
  });

  it("⛔ the keyboard: ArrowDown opens, arrows move, Enter chooses, focus comes back", async () => {
    const change = vi.fn();
    hearAs(change);
    const field = screen.getByTestId("hear");
    field.focus();
    await fireEvent.keyDown(field, { key: "ArrowDown" });
    const list = screen.getByRole("listbox");
    expect(document.activeElement).toBe(list);
    await fireEvent.keyDown(list, { key: "ArrowDown" });
    await fireEvent.keyDown(list, { key: "Enter" });
    expect(change).toHaveBeenCalledWith("phone");
    expect(document.activeElement).toBe(field);
  });

  it("Home, End and type-ahead move; Escape closes without choosing", async () => {
    const change = vi.fn();
    hearAs(change);
    const field = screen.getByTestId("hear");
    await fireEvent.keyDown(field, { key: "Enter" });
    const list = screen.getByRole("listbox");
    const active = () => list.querySelector('[data-active="true"]')?.textContent?.trim();
    await fireEvent.keyDown(list, { key: "End" });
    expect(active()).toBe("Car");
    await fireEvent.keyDown(list, { key: "Home" });
    expect(active()).toBe("Flat");
    await fireEvent.keyDown(list, { key: "p" });
    expect(active()).toBe("Phone");
    await fireEvent.keyDown(list, { key: "Escape" });
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(change).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(field);
  });

  it("a press outside closes it", async () => {
    hearAs();
    await fireEvent.click(screen.getByTestId("hear"));
    expect(screen.getByRole("listbox")).toBeTruthy();
    await fireEvent.pointerDown(document.body);
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("⛔ disabled, it never opens", async () => {
    render(Dropdown<Hear>, { props: { label: "Hear it as", value: "flat" as Hear, options: HEAR, disabled: true, testId: "hear", onChange: () => {} } });
    await fireEvent.click(screen.getByTestId("hear"));
    await fireEvent.keyDown(screen.getByTestId("hear"), { key: "ArrowDown" });
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("skips a disabled option", async () => {
    render(Dropdown<string>, {
      props: {
        label: "Rate",
        value: "a",
        options: [
          { value: "a", label: "A" },
          { value: "b", label: "B", disabled: true },
          { value: "c", label: "C" }
        ],
        testId: "rate",
        onChange: () => {}
      }
    });
    await fireEvent.click(screen.getByTestId("rate"));
    const list = screen.getByRole("listbox");
    await fireEvent.keyDown(list, { key: "ArrowDown" });
    expect(list.querySelector('[data-active="true"]')?.textContent?.trim()).toBe("C");
  });

  it("⛔ Tab closes the list and puts the focus back on its field", async () => {
    hearAs();
    const field = screen.getByTestId("hear");
    await fireEvent.keyDown(field, { key: "ArrowDown" });
    await fireEvent.keyDown(screen.getByRole("listbox"), { key: "Tab" });
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(document.activeElement).toBe(field);
  });

  it("⛔ Space chooses, and a key the list answers never reaches the page", async () => {
    const page = vi.fn();
    document.addEventListener("keydown", page);
    try {
      const change = vi.fn();
      hearAs(change);
      // opened by a press, as Oscillate's test opens it: the field's own keys are not the list's
      await fireEvent.click(screen.getByTestId("hear"));
      const list = screen.getByRole("listbox");
      await fireEvent.keyDown(list, { key: "ArrowDown" });
      await fireEvent.keyDown(list, { key: "Delete" });
      await fireEvent.keyDown(list, { key: " " });
      expect(change).toHaveBeenCalledWith("phone");
      expect(page).not.toHaveBeenCalled();
    } finally {
      document.removeEventListener("keydown", page);
    }
  });

  it("⛔ its list is on <body>, so no dialog's glass holds it and no panel clips it", async () => {
    hearAs();
    await fireEvent.click(screen.getByTestId("hear"));
    expect(screen.getByRole("listbox").parentElement).toBe(document.body);
  });
});

describe("the segmented switch", () => {
  const THEMES = [
    { value: "system", label: "System" },
    { value: "light", label: "Light", disabled: true },
    { value: "dark", label: "Dark" }
  ] as const;

  function theme(change = vi.fn()) {
    const view = render(Segmented<string>, {
      props: {
        label: "Theme",
        value: "system",
        options: THEMES,
        testId: "theme",
        onChange: (next: string) => {
          change(next);
          void view.rerender({ value: next });
        }
      }
    });
    return { view, change };
  }

  it("is a radio group, one tab stop, the chosen one checked", () => {
    theme();
    const group = screen.getByRole("radiogroup", { name: "Theme" });
    const radios = within(group).getAllByRole("radio");
    expect(radios.map((r) => r.getAttribute("tabindex"))).toEqual(["0", "-1", "-1"]);
    expect(radios[0]?.getAttribute("aria-checked")).toBe("true");
  });

  it("⛔ the arrows move and choose, skipping a disabled one", async () => {
    const { change } = theme();
    await fireEvent.keyDown(screen.getByTestId("theme-system"), { key: "ArrowRight" });
    expect(change).toHaveBeenLastCalledWith("dark");
    expect(document.activeElement).toBe(screen.getByTestId("theme-dark"));
    await fireEvent.keyDown(screen.getByTestId("theme-dark"), { key: "Home" });
    expect(change).toHaveBeenLastCalledWith("system");
  });

  it("right to left, the arrows follow the page", async () => {
    document.documentElement.dir = "rtl";
    const { change } = theme();
    await fireEvent.keyDown(screen.getByTestId("theme-system"), { key: "ArrowLeft" });
    expect(change).toHaveBeenLastCalledWith("dark");
  });
});

describe("the kit number field", () => {
  function field(props: Partial<{ value: number | null; disabled: boolean }> = {}) {
    const commit = vi.fn();
    const view = render(NumberField, {
      props: {
        label: "Cache",
        value: 5 as number | null,
        min: 0,
        max: 100,
        unit: "MB",
        mixed: "Mixed",
        testId: "cache",
        onCommit: (next: number) => {
          commit(next);
          void view.rerender({ value: next });
        },
        ...props
      }
    });
    return { input: screen.getByTestId("cache") as HTMLInputElement, commit };
  }

  it("is a named spin button with its range and its unit", () => {
    const { input } = field();
    expect(screen.getByRole("spinbutton", { name: "Cache" })).toBe(input);
    expect(input.getAttribute("aria-valuemin")).toBe("0");
    expect(input.getAttribute("aria-valuemax")).toBe("100");
    expect(input.getAttribute("aria-valuenow")).toBe("5");
    expect(input.getAttribute("aria-valuetext")).toBe("5 MB");
  });

  it("steps with the arrows, ten at a time with Shift, the ends with Home and End", async () => {
    const { input, commit } = field();
    await fireEvent.keyDown(input, { key: "ArrowUp" });
    expect(commit).toHaveBeenLastCalledWith(6);
    await fireEvent.keyDown(input, { key: "ArrowUp", shiftKey: true });
    expect(commit).toHaveBeenLastCalledWith(16);
    await fireEvent.keyDown(input, { key: "PageDown" });
    expect(commit).toHaveBeenLastCalledWith(6);
    await fireEvent.keyDown(input, { key: "End" });
    expect(commit).toHaveBeenLastCalledWith(100);
    await fireEvent.keyDown(input, { key: "Home" });
    expect(commit).toHaveBeenLastCalledWith(0);
  });

  it("commits what is typed on Enter, clamped and whole, and puts it back on Escape", async () => {
    const { input, commit } = field();
    await fireEvent.input(input, { target: { value: "250.4" } });
    await fireEvent.keyDown(input, { key: "Enter" });
    expect(commit).toHaveBeenLastCalledWith(100);
    expect(input.value).toBe("100");
    await fireEvent.input(input, { target: { value: "7" } });
    await fireEvent.keyDown(input, { key: "Escape" });
    expect(input.value).toBe("100");
    expect(commit).toHaveBeenCalledTimes(1);
  });

  it("says values that differ are mixed, and a number typed sets them all", async () => {
    const { input, commit } = field({ value: null });
    expect(input.value).toBe("");
    expect(input.getAttribute("placeholder")).toBe("Mixed");
    expect(input.getAttribute("aria-valuetext")).toBe("Mixed");
    await fireEvent.blur(input);
    expect(commit).not.toHaveBeenCalled();
    await fireEvent.input(input, { target: { value: "12" } });
    await fireEvent.keyDown(input, { key: "Enter" });
    expect(commit).toHaveBeenLastCalledWith(12);
  });

  it("keeps its keys from the page", async () => {
    const page = vi.fn();
    document.addEventListener("keydown", page);
    try {
      const { input } = field();
      await fireEvent.keyDown(input, { key: "ArrowUp" });
      await fireEvent.keyDown(input, { key: "Delete" });
      expect(page).not.toHaveBeenCalled();
    } finally {
      document.removeEventListener("keydown", page);
    }
  });

  it("⛔ Escape in a field left as it was goes on to the dialog; one that put a number back does not", async () => {
    const page = vi.fn();
    document.addEventListener("keydown", page);
    try {
      const { input } = field();
      await fireEvent.keyDown(input, { key: "Escape" });
      expect(page).toHaveBeenCalledTimes(1);
      await fireEvent.input(input, { target: { value: "9" } });
      await fireEvent.keyDown(input, { key: "Escape" });
      expect(page).toHaveBeenCalledTimes(1);
    } finally {
      document.removeEventListener("keydown", page);
    }
  });

  it("disabled means disabled", async () => {
    const { input, commit } = field({ disabled: true });
    expect(input.disabled).toBe(true);
    await fireEvent.keyDown(input, { key: "ArrowUp" });
    expect(commit).not.toHaveBeenCalled();
  });
});

describe("the panel header, the LED word and the display", () => {
  it("a header with its title and actions; an LED never without its word; a display", () => {
    render(PanelHeader, { props: { title: "Index", actions: text("Rebuild"), testId: "head" } });
    expect(screen.getByRole("heading", { name: "Index" })).toBeTruthy();
    expect(screen.getByTestId("head").querySelector(".freally-kit-panel-actions")?.textContent).toBe("Rebuild");
    render(LedWord, { props: { state: "on", children: text("Indexed"), testId: "led" } });
    const led = screen.getByTestId("led");
    expect(led.getAttribute("data-lit")).toBe("true");
    expect(led.textContent).toBe("Indexed");
    expect(led.querySelector(".freally-kit-led")?.getAttribute("aria-hidden")).toBe("true");
    render(Display, { props: { label: "The index", readouts: [{ label: "Files", value: "12,408" }, { label: "Folders", value: "931" }] } });
    const strip = screen.getByRole("group", { name: "The index" });
    expect([...strip.querySelectorAll(".freally-kit-display-value")].map((v) => v.textContent)).toEqual(["12,408", "931"]);
  });
});

describe("the tooltip", () => {
  it("⛔ shows after its delay under the pointer, with the shortcut; Escape dismisses it", async () => {
    vi.useFakeTimers();
    render(TooltipLayer);
    render(IconButton, { props: { label: "Refresh", shortcut: "F5" } });
    const button = screen.getByRole("button", { name: "Refresh" });
    button.dispatchEvent(new Event("pointerover", { bubbles: true }));
    vi.advanceTimersByTime(TIP_DELAY_MS - 1);
    flushSync();
    expect(screen.queryByRole("tooltip")).toBeNull();
    vi.advanceTimersByTime(1);
    flushSync();
    const tip = screen.getByRole("tooltip");
    expect(tip.textContent).toContain("Refresh");
    expect(tip.querySelector(".freally-kit-tip-key")?.textContent).toBe("F5");
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    flushSync();
    expect(screen.queryByRole("tooltip")).toBeNull();
  });

  it("⛔ shows at once on keyboard focus, never on a pointer focus (told by the press)", () => {
    render(TooltipLayer);
    render(IconButton, { props: { label: "Refresh" } });
    const button = screen.getByRole("button", { name: "Refresh" });
    document.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    button.focus();
    flushSync();
    expect(screen.queryByRole("tooltip")).toBeNull();
    button.blur();
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab" }));
    button.focus();
    flushSync();
    expect(screen.getByRole("tooltip").textContent).toContain("Refresh");
  });
});

describe("a floating layer's place", () => {
  const view = { width: 800, height: 600 };
  const rect = (top: number, left = 100) => ({ left, top, right: left + 120, bottom: top + 30, width: 120, height: 30 });

  it("goes above an anchor near the foot, below one near the top, inside the window", () => {
    expect(place(rect(20), { width: 200, height: 150 }, view)).toEqual({ left: 100, top: 54, above: false });
    expect(place(rect(540), { width: 200, height: 150 }, view)).toEqual({ left: 100, top: 386, above: true });
    expect(place(rect(20, 700), { width: 200, height: 150 }, view).left).toBe(600);
  });

  it("right to left, its end edge on the anchor's end edge", () => {
    expect(place(rect(20, 300), { width: 200, height: 150 }, view, { rtl: true }).left).toBe(220);
  });
});
