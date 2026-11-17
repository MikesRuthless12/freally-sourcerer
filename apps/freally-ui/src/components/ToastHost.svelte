<script lang="ts">
  import { toastStore } from "../lib/stores/toast.svelte";
  import { t } from "../lib/i18n/t";
  import ReportButton from "./common/ReportButton.svelte";
  import IconButton from "./kit/IconButton.svelte";
</script>

{#if toastStore.current}
  {#key toastStore.current.id}
    <div class="toast {toastStore.current.tone}" role="status" aria-live="polite">
      <span class="msg">{toastStore.current.message}</span>
      {#if toastStore.current.tone === "error"}
        <!-- Only when Rust says the cause was the app's own failure; a
             toast with a button to press stays until it is dismissed. -->
        <ReportButton message={toastStore.current.cause} onFound={() => toastStore.keep()} />
      {/if}
      <IconButton label={t("toast-dismiss")} onclick={() => toastStore.dismiss()} size="sm">{#snippet icon()}<span aria-hidden="true">×</span>{/snippet}</IconButton>
    </div>
  {/key}
{/if}

<style>
  .toast {
    position: fixed;
    right: 16px;
    bottom: 40px;
    z-index: 60;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: 480px;
    padding: 10px 12px;
    border-radius: var(--kit-r-md);
    border: 1px solid var(--color-ctl-line);
    background: var(--color-menu-bg);
    color: var(--text-primary);
    font-size: 12px;
    box-shadow: var(--kit-raise);
    animation: kit-open var(--kit-t-open) var(--kit-ease);
  }
  .toast.error {
    border-color: var(--danger);
  }
  .msg {
    flex: 1;
    overflow-wrap: anywhere;
  }

</style>
