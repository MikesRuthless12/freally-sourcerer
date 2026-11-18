<script lang="ts">
  // The window's root: the EULA gate until the current agreement is
  // accepted, then the app (the owner, 2026-11-17). Nothing of the app is
  // mounted before then: no bootstrap, no update check, no index.
  //
  // Above both, from the first frame, the title bar the app draws for itself
  // (the owner, 2026-11-17: the ring on it, and its colour with light and dark).
  import App from "./App.svelte";
  import EulaGate from "./components/dialogs/EulaGate.svelte";
  import TitleBar from "./components/titlebar/TitleBar.svelte";

  let accepted = $state(false);
</script>

<TitleBar />
<div class="below-title">
  {#if accepted}
    <App />
  {:else}
    <EulaGate onAccepted={() => (accepted = true)} />
  {/if}
</div>

<style>
  /* ⛔ From the page (#app's 100%), never the window (100vh): under View › Zoom 100vh stays the
     window's height while the page shrinks by the zoom, and the overflow let focus scroll the
     title bar out of reach (the owner, 2026-11-18). */
  .below-title {
    height: calc(100% - var(--titlebar-height));
  }
</style>
