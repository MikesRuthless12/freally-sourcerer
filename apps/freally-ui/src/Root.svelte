<script lang="ts">
  // The window's root: the EULA gate until the current agreement is
  // accepted, then the app (the owner, 2026-11-17). Nothing of the app is
  // mounted before then: no bootstrap, no update check, no index.
  import App from "./App.svelte";
  import EulaGate from "./components/dialogs/EulaGate.svelte";

  let accepted = $state(false);
</script>

{#if accepted}
  <App />
{:else}
  <EulaGate onAccepted={() => (accepted = true)} />
{/if}
