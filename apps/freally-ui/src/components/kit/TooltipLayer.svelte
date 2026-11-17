<script lang="ts" module>
  /** How long the pointer rests before a tip shows. */
  export const TIP_DELAY_MS = 400;
</script>

<script lang="ts">
  // ⛔⛔ THE TOOLTIP: ON HOVER AND ON KEYBOARD FOCUS — Freally Oscillate's `kit/Tooltip.tsx`
  // (TASK-437B), ported to Svelte 5 (Build 5.9, TASK-027).
  //
  // Every icon-only control says its name, and its shortcut where it has one (*Refresh · F5*),
  // through `data-tip` and `data-tip-key` on the control. ONE layer for the whole window reads
  // them: shown after 400 ms under the pointer, or at once when the keyboard brings focus there;
  // Escape dismisses it. Mounted once, at the app's root.
  //
  // ⚠ Keyboard focus is told by the press, never by `:focus-visible` in a focus handler (the
  // fleet's WebKit rule): a key press marks the next focus as the keyboard's, a pointer press as
  // the pointer's. ⚠ A disabled control still shows its tip, which is where why is said.
  import { onMount } from "svelte";

  import { pageIsRtl, place, portal } from "./layer";

  interface Shown {
    readonly text: string;
    readonly key: string | null;
    readonly anchor: Element;
  }

  let shown = $state<Shown | null>(null);
  let at = $state<{ left: number; top: number } | null>(null);
  let tip = $state<HTMLDivElement | null>(null);

  /** The control a tip belongs to, from anything inside it. */
  const tipped = (target: EventTarget | null): Element | null => (target instanceof Element ? target.closest("[data-tip]") : null);

  onMount(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    let keyboard = false;
    const show = (anchor: Element) => {
      const text = anchor.getAttribute("data-tip");
      if (text === null || text === "") return;
      at = null;
      shown = { text, key: anchor.getAttribute("data-tip-key"), anchor };
    };
    const hide = () => {
      clearTimeout(timer);
      shown = null;
      at = null;
    };
    const over = (event: PointerEvent) => {
      const anchor = tipped(event.target);
      clearTimeout(timer);
      if (anchor === null) {
        if (shown !== null && document.activeElement !== shown.anchor) shown = null;
        return;
      }
      timer = setTimeout(() => show(anchor), TIP_DELAY_MS);
    };
    const keydown = (event: KeyboardEvent) => {
      keyboard = true;
      if (event.key === "Escape") hide();
    };
    const pointerdown = () => {
      keyboard = false;
      hide();
    };
    const focusin = (event: FocusEvent) => {
      const anchor = tipped(event.target);
      if (anchor !== null && keyboard) show(anchor);
    };
    const focusout = () => {
      if (shown !== null && !shown.anchor.matches(":hover")) shown = null;
    };
    document.addEventListener("pointerover", over);
    document.addEventListener("keydown", keydown, true);
    document.addEventListener("pointerdown", pointerdown, true);
    document.addEventListener("focusin", focusin);
    document.addEventListener("focusout", focusout);
    window.addEventListener("blur", hide);
    window.addEventListener("scroll", hide, true);
    return () => {
      clearTimeout(timer);
      document.removeEventListener("pointerover", over);
      document.removeEventListener("keydown", keydown, true);
      document.removeEventListener("pointerdown", pointerdown, true);
      document.removeEventListener("focusin", focusin);
      document.removeEventListener("focusout", focusout);
      window.removeEventListener("blur", hide);
      window.removeEventListener("scroll", hide, true);
    };
  });

  // ⚠ Placed once drawn, so its real size decides above or below.
  $effect(() => {
    if (shown === null || tip === null) return;
    const size = tip.getBoundingClientRect();
    const spot = place(
      shown.anchor.getBoundingClientRect(),
      { width: size.width, height: size.height },
      { width: window.innerWidth, height: window.innerHeight },
      { gap: 6, rtl: pageIsRtl() }
    );
    at = { left: spot.left, top: spot.top };
  });
</script>

{#if shown !== null}
  <div
    use:portal
    bind:this={tip}
    class="freally-kit-tip"
    role="tooltip"
    data-testid="kit-tooltip"
    style:visibility={at === null ? "hidden" : undefined}
    style:left={`${at?.left ?? 0}px`}
    style:top={`${at?.top ?? 0}px`}
  >
    {shown.text}
    {#if shown.key !== null}
      <span class="freally-kit-tip-key">{shown.key}</span>
    {/if}
  </div>
{/if}
