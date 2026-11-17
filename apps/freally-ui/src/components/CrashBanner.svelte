<script lang="ts">
  // The crash kept from the last run (owner, 2026-10-01): a dying process
  // is no place to open a browser, so the panic hook only kept it, and this
  // launch says so — with **Report** (Rust opens the signed report page) and
  // **Dismiss** (forgotten). A banner, not a dialog: it asks nothing of the
  // person who just wants to search. Nothing is shown in a build that
  // cannot report (`report_pending` answers `null`).
  import { t } from "../lib/i18n/t";
  import { crashStore } from "../lib/stores/report.svelte";
</script>

{#if crashStore.pending}
  <div class="crash-banner" role="alert" data-testid="crash-banner">
    <p class="text">
      {t(crashStore.unavailable ? "report-unavailable" : "report-crashed")}
    </p>
    <button
      type="button"
      class="report"
      data-testid="crash-report"
      onclick={() => void crashStore.report()}
    >
      {t("report-button")}
    </button>
    <button
      type="button"
      class="dismiss"
      data-testid="crash-dismiss"
      onclick={() => crashStore.dismiss()}
    >
      {t("report-dismiss")}
    </button>
  </div>
{/if}

<style>
  .crash-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    border-bottom: 1px solid var(--border);
    border-left: 3px solid var(--accent-orange);
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 12px;
  }
  .text {
    flex: 1;
    margin: 0;
  }
  button {
    padding: 3px 12px;
    background: var(--bg-canvas);
    color: var(--text-primary);
    border: 1px solid var(--border);
    border-radius: 3px;
    font: inherit;
    cursor: pointer;
  }
  .dismiss {
    color: var(--text-secondary);
  }
</style>
