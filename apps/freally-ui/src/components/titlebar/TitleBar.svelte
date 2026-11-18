<script lang="ts">
  // ⛔⛔ THE TITLE BAR SOURCERER DRAWS FOR ITSELF (the owner, 2026-11-17): *"ensure that the mouse
  // with the circle and the dot in the middle works on the title bar … too"*, and *"the titlebar
  // color needs to change with the light and dark … like my other apps do"*. The system's bar
  // can't show the fleet ring (it isn't the page's) and was fixed to dark, so the window is
  // borderless (`tauri.conf.json`: `decorations: false`) and this bar stands in: the icon, the
  // name, and − □ ✕, after Freally Oscillate's `Titlebar.tsx` and `WindowControls.tsx`.
  //
  // ⛔ The drag region is the bar minus its buttons: Tauri starts the system's move loop (and a
  // double-click maximises) only from an element carrying `data-tauri-drag-region` itself, so the
  // ground and the name carry it and the buttons never do; a drag region over Close is the classic
  // bug that makes Close do nothing.
  //
  // ⚠ Order and side follow the system, not the locale: − □ ✕ on the trailing edge, which in
  // Arabic is the left, as Windows' own bar mirrors. The glyphs are drawn here (10 px: an icon set
  // drawn for 24 px renders them soft and off-centre).
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { t } from "../../lib/i18n/t";

  /** The window, or none in a page with no Tauri behind it (a browser tab): the bar then does nothing. */
  function win() {
    try {
      return getCurrentWindow();
    } catch {
      return null;
    }
  }

  let maximized = $state(false);

  /** Whether the window fills the screen, asked of the window itself. */
  function askMaximized() {
    void win()
      ?.isMaximized()
      .then((m) => (maximized = m))
      .catch(() => {});
  }

  onMount(() => {
    // ⚠ Asked again once a resize settles, never per event: a drag fires `resize` every frame,
    // and only its end can change the answer. Maximising, restoring and snapping all resize.
    let settle: ReturnType<typeof setTimeout> | undefined;
    const onResize = () => {
      clearTimeout(settle);
      settle = setTimeout(askMaximized, 150);
    };
    askMaximized();
    addEventListener("resize", onResize);
    return () => {
      clearTimeout(settle);
      removeEventListener("resize", onResize);
    };
  });

  const minimize = () => void win()?.minimize().catch(() => {});
  const toggleMaximize = () =>
    void win()
      ?.toggleMaximize()
      .then(askMaximized)
      .catch(() => {});
  // The window's close: the same request the system's ✕ made, so whatever closing does, it does.
  const close = () => void win()?.close().catch(() => {});

  const maxLabel = $derived(maximized ? t("titlebar-restore") : t("titlebar-maximize"));
</script>

<header class="titlebar" data-tauri-drag-region data-testid="titlebar">
  <img
    class="icon"
    src="/app-icons/freally-sourcerer.png"
    alt=""
    width="16"
    height="16"
    draggable="false"
    data-tauri-drag-region
  />
  <span class="name" data-tauri-drag-region>Freally Sourcerer</span>
  <span class="grow" data-tauri-drag-region></span>
  <div class="controls">
    <button
      type="button"
      class="control"
      aria-label={t("titlebar-minimize")}
      data-tip={t("titlebar-minimize")}
      data-testid="window-minimize"
      onclick={minimize}
    >
      <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><line x1="0.5" y1="5" x2="9.5" y2="5" /></svg>
    </button>
    <button
      type="button"
      class="control"
      aria-label={maxLabel}
      data-tip={maxLabel}
      data-testid="window-maximize"
      onclick={toggleMaximize}
    >
      {#if maximized}
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <rect x="0.5" y="2.5" width="7" height="7" />
          <polyline points="2.5,2.5 2.5,0.5 9.5,0.5 9.5,7.5 7.5,7.5" />
        </svg>
      {:else}
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="0.5" width="9" height="9" /></svg>
      {/if}
    </button>
    <button
      type="button"
      class="control close"
      aria-label={t("titlebar-close")}
      data-tip={t("titlebar-close")}
      data-testid="window-close"
      onclick={close}
    >
      <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
        <line x1="0.7" y1="0.7" x2="9.3" y2="9.3" />
        <line x1="9.3" y1="0.7" x2="0.7" y2="9.3" />
      </svg>
    </button>
  </div>
</header>

<style>
  /* On the window's ground, in the theme's own tokens: it turns light and dark with the app. Above
     every full-window layer (the EULA is 1000), so the window can always be moved and closed. */
  .titlebar {
    position: relative;
    z-index: 1100;
    display: flex;
    align-items: center;
    gap: 8px;
    height: var(--titlebar-height);
    padding-inline-start: 10px;
    background: var(--bg-canvas);
    color: var(--text-secondary);
    border-bottom: 1px solid var(--border);
    user-select: none;
    -webkit-user-select: none;
  }
  .icon {
    width: 16px;
    height: 16px;
    flex: none;
  }
  .name {
    font-size: 12px;
    white-space: nowrap;
  }
  .grow {
    flex: 1;
    align-self: stretch;
  }
  .controls {
    display: flex;
    align-self: stretch;
  }
  .control {
    width: 46px;
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--text-secondary);
    display: grid;
    place-items: center;
  }
  .control svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1;
  }
  .control:hover {
    background: var(--color-menu-hover);
    color: var(--text-primary);
  }
  .control:focus-visible {
    outline: 2px solid var(--color-focus);
    outline-offset: -2px;
  }
  /* Close under the pointer is red in both themes, as on every desktop. */
  .close:hover {
    background: var(--color-window-close);
    color: var(--color-window-close-ink);
  }
</style>
