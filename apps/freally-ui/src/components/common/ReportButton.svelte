<script lang="ts">
  // "Report this" (owner, 2026-10-01): a small button beside an error the
  // app made itself — and nothing at all beside a refusal of what the
  // person asked for.
  //
  // It goes inside an error line, given the exact words that line shows
  // from the backend (the raw error, not the translated sentence around
  // it). It asks Rust whether those words were the app's own failure
  // (`report_find`); only then does it draw, and pressing it asks Rust to
  // open the signed report page (`report_open`). ⛔ The page holds the id,
  // never the facts: where the app failed stays in Rust.
  //
  // ⚠ Renders nothing until Rust says yes, so a line whose error is a
  // refusal — the common case, and every case in a build without a report
  // key — reads exactly as it did before this existed.
  import { t } from "../../lib/i18n/t";
  import { findReport, openReport } from "../../lib/ipc/report";
  import { settingsStore } from "../../lib/stores/settings.svelte";

  interface Props {
    /** The backend's own words the error line shows. */
    message: string | null | undefined;
    /** Rust said these words were its failure: the button is drawn. A
     *  toast uses it to stay on screen while there is a button to press. */
    onFound?: () => void;
  }
  let { message, onFound }: Props = $props();

  // ⚠ Kept WITH the words it was found for: an id that arrives after the
  // line moved on to another error must never be drawn beside the new one.
  let found = $state<{ message: string; report: number } | null>(null);
  let unavailable = $state<number | null>(null);

  $effect(() => {
    const words = message;
    if (!words) return;
    let live = true;
    void findReport(words).then((report) => {
      if (!live || report === null) return;
      found = { message: words, report };
      onFound?.();
    });
    return () => {
      live = false;
    };
  });

  async function open(report: number) {
    try {
      await openReport(report, settingsStore.state.locale || "en");
      unavailable = null;
    } catch {
      unavailable = report;
    }
  }
</script>

{#if message && found && found.message === message}
  {@const report = found.report}
  <button
    type="button"
    class="report-button"
    data-testid="report"
    onclick={() => void open(report)}
  >
    {t("report-button")}
  </button>
  {#if unavailable === report}
    <span class="report-unavailable" role="status">{t("report-unavailable")}</span>
  {/if}
{/if}

<style>
  .report-button {
    flex: none;
    margin-left: 8px;
    padding: 2px 10px;
    background: var(--bg-canvas);
    color: var(--text-primary);
    border: 1px solid var(--border);
    border-radius: 3px;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .report-button:hover {
    border-color: var(--text-secondary);
  }
  .report-unavailable {
    margin-left: 8px;
    font-size: 11px;
    color: var(--text-secondary);
  }
</style>
