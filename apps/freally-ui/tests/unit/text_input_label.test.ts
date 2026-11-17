// A settings text field is named by its label, with or without an id
// (found 2026-11-17 by the app leg): without one, the label was a bare span
// and the field had no name at all, so Options › Custom Commands' Name,
// Program, Arguments and extensions were read by a screen reader as four
// unnamed boxes.

import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";

import TextInput from "../../src/components/settings/controls/TextInput.svelte";

afterEach(cleanup);

describe("a settings text field", () => {
  it("is named by its label without an id", () => {
    render(TextInput, { props: { label: "Program", value: "notepad.exe", onChange: () => {} } });
    expect(screen.getByRole("textbox", { name: "Program" })).toHaveProperty("value", "notepad.exe");
  });

  it("is named by its label with an id", () => {
    render(TextInput, { props: { id: "fld", label: "Bind to interfaces", value: "", onChange: () => {} } });
    expect(screen.getByRole("textbox", { name: "Bind to interfaces" })).toBeTruthy();
  });
});
