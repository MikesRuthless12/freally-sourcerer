// Vitest setup — clears stateful singletons between tests so cross-test
// pollution doesn't sneak in once the suite grows.

import { beforeEach } from "vitest";
import { setIpcMock } from "../src/lib/ipc/client";

/**
 * jsdom has no `PointerEvent` (Freally Oscillate's `src/test/setup.ts`, Build 5.9, TASK-027).
 * Without one, `fireEvent.pointerDown(el, { button: 0 })` builds a plain `Event`, so `event.button`
 * is `undefined`, every "left button only" guard bails, and a test passes over a press that never
 * began: green against nothing at all.
 */
class TestPointerEvent extends MouseEvent {
  readonly pointerId: number;

  constructor(type: string, init: MouseEventInit & { pointerId?: number } = {}) {
    super(type, init);
    this.pointerId = init.pointerId ?? 1;
  }
}

if (typeof window !== "undefined" && typeof window.PointerEvent === "undefined") {
  Object.defineProperty(window, "PointerEvent", { writable: true, value: TestPointerEvent });
}

beforeEach(() => {
  if (typeof localStorage !== "undefined") {
    localStorage.clear();
  }
  if (typeof document !== "undefined") {
    document.documentElement.removeAttribute("data-theme");
  }
  setIpcMock(null);
});
