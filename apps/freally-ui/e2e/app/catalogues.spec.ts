import { expect, invoke, openOptions, test } from "./window";

/**
 * Build 13 (TASK-069): Options › Indexes › Catalogues on the real app. Every drive the leg's
 * indexer has seen is listed, plugged in or not; a drive chosen says what it holds; a name given
 * is kept by the indexer; a drive plugged in cannot be forgotten. Forgetting one that is not
 * plugged in needs a drive the leg cannot unplug: it is proven over the wire
 * (`crates/freally-indexd/tests/build_13_catalogs.rs`) and in the panel's unit test.
 */

interface Catalogue {
  id: string;
  name: string;
  online: boolean;
}

const literally = (s: string) => new RegExp(s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
const catalogues = (page: Parameters<typeof invoke>[0]) => invoke<Catalogue[]>(page, "catalogs_list");

test("Options › Indexes › Catalogues: every drive, a name given, a plugged-in drive never forgotten @catalogues", async ({
  window: page
}) => {
  const options = await openOptions(page, "Catalogues");
  const list = options.getByRole("list", { name: "Catalogues" });
  const online = (await catalogues(page)).find((c) => c.online);
  expect(online, "the machine's own drive, plugged in").toBeTruthy();
  const drive = online as Catalogue;

  await list.getByRole("button", { name: literally(drive.name) }).click();
  await expect(options.getByText(/Files: ⁨?\d/)).toBeVisible();
  await expect(options.getByRole("button", { name: "Forget…" })).toBeDisabled();

  try {
    await options.getByRole("textbox").fill("srcfx drive");
    await options.getByRole("button", { name: "Rename" }).click();
    await expect
      .poll(async () => (await catalogues(page)).find((c) => c.id === drive.id)?.name)
      .toBe("srcfx drive");
    await expect(list.getByRole("button", { name: /srcfx drive/ })).toBeVisible();
  } finally {
    await invoke(page, "catalogs_rename", { id: drive.id, name: drive.name });
  }
  await options.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(options).toBeHidden();
});
