<script lang="ts">
  // The first-run EULA gate (the owner, 2026-11-17: every app's EULA form is
  // Freally File Manager's). The form is the kit's (`src/eula-kit/`, synced,
  // never edited); what Agree and Decline do, the words and the focus trap
  // are the app's. Nothing else of the app is mounted until the current
  // version is accepted (`Root.svelte`).
  import { onMount } from "svelte";
  import { EulaForm, EulaNotice } from "../../eula-kit/svelte/index.js";
  import * as eula from "../../lib/ipc/eula";
  import { eulaWords } from "../../lib/eula_words";
  import { t } from "../../lib/i18n/t";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { applyRtlForLocale } from "../../lib/bootstrap";

  interface Props {
    onAccepted: () => void;
  }
  let { onAccepted }: Props = $props();

  let status = $state<eula.EulaStatus | null>(null);
  let unreachable = $state<string | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let panel = $state<HTMLDivElement | null>(null);

  onMount(async () => {
    // The person's language first, so the agreement asks in it.
    try {
      await settingsStore.hydrate();
    } catch {
      // English, then: the gate never waits on settings.
    }
    applyRtlForLocale(settingsStore.state.locale ?? "en");
    try {
      const now = await eula.status();
      if (now.accepted) onAccepted();
      else status = now;
    } catch (e) {
      // Fail closed: without the agreement there is no app, only a way out.
      unreachable = String(e);
    }
  });

  $effect(() => {
    panel?.focus();
  });

  async function agree() {
    busy = true;
    error = null;
    try {
      await eula.accept();
      onAccepted();
    } catch (e) {
      error = t("eula-error", { error: String(e) });
    } finally {
      busy = false;
    }
  }

  function decline() {
    void eula.declineQuit();
  }

  /** Tab and Shift+Tab stay inside the panel: there is nothing behind it. */
  function trap(event: KeyboardEvent) {
    if (event.key !== "Tab" || !panel) return;
    const stops = [...panel.querySelectorAll<HTMLElement>("button:not([disabled]), [tabindex='0']")];
    if (stops.length === 0) return;
    const first = stops[0];
    const last = stops[stops.length - 1];
    const here = document.activeElement;
    if (event.shiftKey && (here === first || here === panel)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && here === last) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

{#if status}
  <EulaForm
    words={eulaWords(status.version)}
    text={status.text}
    onAgree={agree}
    onDecline={decline}
    {busy}
    {error}
    bind:panel
    onkeydown={trap}
  />
{:else if unreachable !== null}
  <EulaNotice
    title={t("eula-title")}
    body={t("eula-error", { error: unreachable })}
    action={t("eula-decline")}
    onAction={decline}
    bind:panel
  />
{/if}
