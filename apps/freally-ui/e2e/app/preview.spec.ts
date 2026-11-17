import { expect, pick, search, test } from "./window";

/**
 * THE FLEET DISPLAY on the real app (Build 4, TASK-011A): the audio preview's
 * waveform is the plot kit's, drawn from the indexer's own analysis of the
 * file — the band of each moment's samples, the loudness inside it, a lit
 * edge — across the whole width of its screen (a fixed bug: it drew only the
 * first fifth of a track).
 */
test("an audio file's preview draws its waveform, the whole track, on the glass screen @preview-waveform", async ({
  window: page
}) => {
  await search(page, "srcfx-tone-3s");
  await page.getByRole("option", { name: /srcfx-tone-3s\.wav/ }).first().click();
  await pick(page, "View", "Preview");
  const screen = page.getByRole("img", { name: "srcfx-tone-3s.wav" }).or(
    page.locator(".plot-screen", { has: page.locator(".plot-wave-body") })
  );
  await expect(screen.first()).toBeVisible({ timeout: 30_000 });
  // Measured, not waiting: the band, the body and the edges are drawn.
  const wave = page.locator(".plot-wave-body").first();
  await expect(wave).toBeVisible();
  for (const part of [".plot-wave-peak", ".plot-wave-edge"])
    expect(await page.locator(part).count(), part).toBeGreaterThan(0);
  // The whole track across the whole screen: the drawn band spans its plot.
  const span = await page.evaluate(() => {
    const body = document.querySelector<SVGGraphicsElement>(".plot-wave-body");
    const plot = body?.ownerSVGElement;
    if (!body || !plot) return 0;
    return body.getBBox().width / plot.getBBox().width;
  });
  expect(span).toBeGreaterThan(0.9);
  // The player's controls are there to work.
  await expect(page.getByRole("button", { name: "Play or pause" })).toBeVisible();
  await pick(page, "View", "Preview");
});
