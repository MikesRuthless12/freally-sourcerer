<script lang="ts">
  import Modal from "../common/Modal.svelte";
  import { t } from "../../lib/i18n/t";
  import { environment } from "../../lib/ipc/app_env";
  // Build 5, TASK-018: the notices `xtask third-party-notices` writes from
  // what ships, built into the window, so a portable copy shows them too.
  import notices from "../../../../../THIRD-PARTY-NOTICES.md?raw";
  // The agreement read again, in the fleet's one frame (the eula-kit's
  // `review`: the text and one Close, nothing to accept).
  import { EulaForm } from "../../eula-kit/svelte/index.js";
  import * as eula from "../../lib/ipc/eula";
  import { eulaWords } from "../../lib/eula_words";

  let showNotices = $state(false);
  let agreement = $state<eula.EulaStatus | null>(null);

  async function readAgreement() {
    agreement = await eula.status();
  }

  interface Props {
    open: boolean;
    onClose: () => void;
  }
  let { open, onClose }: Props = $props();

  // The version the running process reports, as the installer and the
  // updater have it. Until 2026-11-16 this dialog wrote a constant, four
  // releases behind what shipped. Nothing is said until it is known.
  let version = $state<string | null>(null);
  $effect(() => {
    if (!open || version !== null) return;
    void environment().then(
      (env) => (version = env.version),
      () => {}
    );
  });
</script>

<Modal
  {open}
  {onClose}
  label={t("menu-help-about")}
  style="width: 360px; padding: 24px; text-align: center;"
>
  <h1>{t("app-name")}</h1>
  <p class="version">{t("about-version", { version: version ?? "…" })}</p>
  <p>{t("tagline")}</p>
  <p class="meta">{t("about-copyright")}</p>
  {#if showNotices}
    <section class="notices" aria-label={t("about-notices")}>
      <pre>{notices}</pre>
    </section>
  {/if}
  <footer>
    <button type="button" class="link" aria-expanded={showNotices} onclick={() => (showNotices = !showNotices)}
      >{t("about-notices")}</button
    >
    <button type="button" class="link" onclick={readAgreement}>{t("eula-title")}</button>
    <button type="button" class="primary" onclick={onClose}>{t("about-close")}</button>
  </footer>
</Modal>

{#if agreement}
  <EulaForm
    review
    words={eulaWords(agreement.version)}
    text={agreement.text}
    onClose={() => (agreement = null)}
  />
{/if}

<style>
  h1 {
    margin: 0;
    color: var(--accent-cyan);
    font-size: 28px;
    letter-spacing: -0.02em;
  }
  .version {
    color: var(--text-secondary);
    font-size: 12px;
    margin: 4px 0 16px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .meta {
    color: var(--text-secondary);
    font-size: 11px;
    margin-top: 16px;
  }
  footer {
    margin-top: 16px;
    display: flex;
    justify-content: center;
    gap: 8px;
  }
  .notices {
    max-height: 40vh;
    overflow: auto;
    margin-top: 12px;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg-canvas);
  }
  .notices pre {
    margin: 0;
    padding: 8px;
    font-size: 10px;
    white-space: pre;
    color: var(--text-secondary);
  }
  footer button.link {
    background: transparent;
    border: 1px solid var(--border);
    color: var(--text-primary);
  }
  footer button {
    padding: 6px 18px;
    background: var(--accent-cyan);
    border: 0;
    border-radius: 4px;
    color: var(--bg-canvas);
    cursor: pointer;
    font-size: 13px;
  }
</style>
