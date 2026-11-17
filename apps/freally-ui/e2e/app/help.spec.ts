import { expect, openedSoFar, pick, test } from "./window";

/**
 * The Help menu on the real app (TASK-031C). Every topic opens its page of the
 * public documentation in the browser — noted by the leg, never opened on the
 * owner's screen. ⛔ A fixed bug: every one went through `files_open`, which
 * refused it, so the menu opened nothing (and pointed at a private wiki).
 */

const DOCS = "https://freallyproducts.com/freally-sourcerer/documentation.html";

test("each Help topic opens its own page of the public documentation @help-topics", async ({
  window: page
}) => {
  for (const [item, url] of [
    ["Freally Sourcerer Help", DOCS],
    ["Search Syntax", `${DOCS}#syntax`],
    ["Regex Syntax", `${DOCS}#syntax-modes`],
    ["Audio Modifier Reference", `${DOCS}#lenses`],
    ["Similarity Modifier Reference", `${DOCS}#lenses`],
    ["Command Line Options", `${DOCS}#cli`],
    ["Freally Sourcerer Website", "https://freallyproducts.com/freally-sourcerer/"],
    ["Sponsor / Donate", "https://github.com/sponsors/MikesRuthless12"]
  ] as const) {
    const before = (await openedSoFar(page)).length;
    await pick(page, "Help", item);
    await expect
      .poll(async () => (await openedSoFar(page)).slice(before).map((o) => o.args.url), item)
      .toEqual([url]);
  }
});

test("Help › About says the version that is running @help-about", async ({ window: page }) => {
  await pick(page, "Help", "About Freally Sourcerer…");
  const about = page.getByRole("dialog", { name: "About Freally Sourcerer…" });
  await expect(about).toBeVisible();
  // The real version, from the app: never the placeholder.
  await expect(about.locator(".version")).toHaveText(/^Version \u2068?\d+\.\d+\.\d+\u2069?$/);
  // Build 5, TASK-018: the third-party notices, written from what ships.
  await about.getByRole("button", { name: "Third-party notices", exact: true }).click();
  await expect(about.getByRole("region", { name: "Third-party notices" })).toContainText("| tauri | 2.");
  // The agreement read again, in the EULA's own frame: the text and one Close.
  await about.getByRole("button", { name: "End User License Agreement", exact: true }).click();
  const review = page.getByTestId("eula");
  await expect(review).toContainText("Freally Sourcerer");
  await expect(review.getByTestId("eula-agree")).toHaveCount(0);
  await review.getByTestId("eula-close").click();
  await expect(review).toBeHidden();
  await about.getByRole("button", { name: "Close", exact: true }).click();
  await expect(about).toBeHidden();
});

test("Help › Check for Updates opens the updates settings @help-updates", async ({ window: page }) => {
  await pick(page, "Help", "Check for Updates…");
  const options = page.getByRole("dialog", { name: "Options" });
  await expect(options).toBeVisible();
  await expect(options.getByRole("button", { name: "Privacy & Updates", exact: true })).toHaveAttribute(
    "aria-current",
    "page"
  );
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
