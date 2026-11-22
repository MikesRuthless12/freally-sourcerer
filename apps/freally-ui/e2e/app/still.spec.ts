import { expect, test } from "./window";

/**
 * ⛔ NOTHING MOVES WHILE IDLE (the owner, 2026-11-22, for every Freally app: "if it costs that much
 * of the cpu core plus some gpu, let's ensure we stop that as a global rule on all my apps"): the
 * idle window draws nothing. After every spec before this one, the pointer parked and still, the
 * window runs no animation forever, none where no one can see it, and asks for no frame over two
 * seconds. Freally File Manager's `@look.still-while-copying` and `idle-probe.mjs`, in one; the
 * stylesheets' side is `tests/unit/still_while_idle.test.ts`.
 */
test("the idle window draws nothing: nothing runs forever or out of sight, no frame asked for @still-idle", async ({
  window: page
}) => {
  // Parked over the search box, as the hover preview's spec does: no result under it to preview.
  const search = await page.getByTestId("search-input").boundingBox();
  if (!search) throw new Error("no search box");
  await page.mouse.move(search.x + 40, search.y + search.height / 2, { steps: 2 });
  // The ring catches up and every finite move (a fade, a menu closing) ends.
  await page.waitForTimeout(1500);

  const found = await page.evaluate(async () => {
    const named = (a: Animation) => {
      const target = (a.effect as KeyframeEffect | null)?.target ?? null;
      const what = (a as CSSAnimation).animationName ?? (a as CSSTransition).transitionProperty ?? a.id;
      const on = target ? `${target.tagName.toLowerCase()}.${[...target.classList].join(".")}` : "?";
      return `${what} on ${on}`;
    };
    const running = document.getAnimations().filter((a) => a.playState === "running");
    const forever = running.filter((a) => a.effect?.getTiming().iterations === Infinity).map(named);
    const unseen = running
      .filter((a) => {
        const target = (a.effect as KeyframeEffect | null)?.target ?? null;
        return !target?.checkVisibility({ visibilityProperty: true, opacityProperty: true });
      })
      .map(named);
    const callers = new Map<string, number>();
    const original = window.requestAnimationFrame;
    window.requestAnimationFrame = (callback) => {
      const stack = (new Error().stack ?? "").split("\n").slice(2, 5).map((line) => line.trim()).join(" ← ");
      callers.set(stack, (callers.get(stack) ?? 0) + 1);
      return original.call(window, callback);
    };
    await new Promise((resolve) => setTimeout(resolve, 2000));
    window.requestAnimationFrame = original;
    return { forever, unseen, frames: [...callers].map(([stack, n]) => `${n}× ${stack}`) };
  });
  expect(found.forever, "no animation runs forever while idle").toEqual([]);
  expect(found.unseen, "nothing animates where no one can see it").toEqual([]);
  expect(found.frames, "no frame is asked for over two idle seconds").toEqual([]);
});
