<script lang="ts">
  // Options › Other PCs (Build 13, TASK-071): the PCs this one has connected to (Tools ›
  // Connect to Another Sourcerer…), each with the certificate it showed the first time.
  // Forgetting one is how to connect afresh after it made a new certificate. Forget acts at
  // once, as an action inside Settings does.
  import { remoteStore } from "../../../lib/stores/remote.svelte";
  import Section from "../controls/Section.svelte";
  import { t } from "../../../lib/i18n/t";
  import ReportButton from "../../common/ReportButton.svelte";

  let busy = $state(false);
  let failure = $state<string | null>(null);

  async function forget(address: string) {
    if (busy) return;
    busy = true;
    failure = null;
    try {
      await remoteStore.forget(address);
    } catch (e) {
      failure = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<h1>{t("settings-node-etp-api")}</h1>
<p class="hint">{t("lan-remotes-intro")}</p>

<Section title={t("section-api-server")}>
  {#if remoteStore.known.length === 0}
    <p class="muted" data-testid="lan-remotes-none">{t("lan-remotes-none")}</p>
  {:else}
    <ul>
      {#each remoteStore.known as pc (pc.address)}
        <li data-testid="lan-remote">
          <div class="who">
            <strong>{pc.name}</strong> <span class="muted">{pc.address}</span>
            {#if remoteStore.active?.address === pc.address}<span class="now">{t("lan-remotes-searched")}</span>{/if}
          </div>
          <code class="fingerprint">{pc.fingerprint}</code>
          <button class="freally-textbutton" type="button" disabled={busy}
            aria-label={t("lan-remotes-forget-named", { name: pc.name })}
            onclick={() => forget(pc.address)}>{t("lan-remotes-forget")}</button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if failure}<p class="toast">{t("lan-failed", { error: failure })}<ReportButton message={failure} /></p>{/if}
</Section>

<style>
  h1 { margin: 0 0 4px; font-size: 18px; color: var(--text-primary); }
  .hint { margin: 0 0 16px; color: var(--text-secondary); font-size: 12px; line-height: 1.5; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px; }
  .who { font-size: 13px; color: var(--text-primary); }
  .muted { color: var(--text-secondary); font-size: 12px; }
  .now { margin-left: 8px; font-size: 11px; color: var(--color-primary-ink); }
  .fingerprint {
    display: block;
    font-family: var(--font-mono);
    font-size: 11px;
    word-break: break-all;
    color: var(--text-secondary);
  }
  .toast { margin-top: 8px; color: var(--accent-cyan); font-size: 12px; }
</style>
