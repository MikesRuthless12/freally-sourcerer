import { expect, openOptions, test } from "./window";

/**
 * Options › Lenses › Custom on the real app (TASK-031C): the registry of
 * community extractors (WASM, untrusted until a person trusts each) refreshes
 * its hashes and says when none is installed. The leg installs none, so
 * trusting one waits for a fixture extractor (listed with why).
 */

test("the custom extractors' registry refreshes, and says when none is installed @custom-lens", async ({
  window: page
}) => {
  const options = await openOptions(page);
  await options.getByRole("list", { name: "Lenses" }).getByRole("button", { name: "Custom", exact: true }).click();
  await expect(options.getByRole("heading", { name: "Custom", exact: true })).toBeVisible();
  await options.getByRole("button", { name: "Refresh hashes", exact: true }).click();
  await expect(options.getByText(/No custom extractors installed/)).toBeVisible();
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
