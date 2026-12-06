<script lang="ts">
  // Tools › Connect to Another Sourcerer… (Build 13, TASK-071; the owner's design of
  // 2026-12-05): an address typed by hand and the token the other PC showed. The first
  // time, the certificate that answers is shown to compare with the one on that PC before
  // anything is sent to it; a remembered PC whose certificate changed is refused.
  import Modal from "../common/Modal.svelte";
  import HardButton from "../hardware/HardButton.svelte";
  import * as ipc from "../../lib/ipc/remote";
  import { remoteErrorText, remoteStore } from "../../lib/stores/remote.svelte";
  import { queryStore } from "../../lib/stores/query.svelte";
  import { resultsStore } from "../../lib/stores/results.svelte";
  import { toastStore } from "../../lib/stores/toast.svelte";
  import { t } from "../../lib/i18n/t";

  interface Props {
    open: boolean;
    onClose: () => void;
  }
  let { open, onClose }: Props = $props();

  let address = $state("");
  let token = $state("");
  /** The certificate shown to compare, while asking whether to trust it. */
  let toTrust = $state<string | null>(null);
  let busy = $state(false);
  let failure = $state("");

  const canSubmit = $derived(address.trim().length > 0 && !busy);

  async function connectWith(fingerprint: string) {
    await remoteStore.connect(address.trim(), token, fingerprint);
    toastStore.show(t("connect-connected", { name: remoteStore.active?.name ?? address.trim() }));
    close();
    await resultsStore.run(queryStore.source);
  }

  /** First press: which certificate answers there. Known, it connects; new, it asks. */
  async function submit() {
    if (!canSubmit) return;
    busy = true;
    failure = "";
    try {
      if (toTrust) {
        await connectWith(toTrust);
        return;
      }
      const probe = await ipc.probe(address.trim());
      if (probe.changed) {
        failure = t("connect-error-changed");
      } else if (probe.known) {
        await connectWith(probe.fingerprint);
      } else {
        toTrust = probe.fingerprint;
      }
    } catch (e) {
      failure = remoteErrorText(e);
    } finally {
      busy = false;
    }
  }

  function reset() {
    address = "";
    token = "";
    toTrust = null;
    failure = "";
  }

  function close() {
    // The token goes with the dialog: it stays mounted (Gemini's review, S-43).
    reset();
    onClose();
  }
</script>

<Modal
  {open}
  onClose={close}
  labelledBy="connect-endpoint-title"
  style="width: 460px; padding: 20px 24px 16px;"
>
  <h2 id="connect-endpoint-title">{t("connect-title")}</h2>
  <form
    data-testid="connect-form"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    {#if toTrust}
      <p class="ask">{t("connect-trust-question")}</p>
      <code class="fingerprint" data-testid="connect-fingerprint">{toTrust}</code>
    {:else}
      <label>
        <span>{t("connect-address")}</span>
        <input type="text" bind:value={address} autocomplete="off" spellcheck="false" placeholder="192.168.1.20" />
      </label>
      <label>
        <span>{t("connect-token")}</span>
        <input type="password" bind:value={token} autocomplete="off" spellcheck="false" />
      </label>
      <p class="hint">{t("connect-hint")}</p>
    {/if}
    {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
    <footer>
      <button type="button" class="freally-textbutton" onclick={close}>{t("settings-cancel")}</button>
      <HardButton primary type="submit" disabled={!canSubmit}>
        {toTrust ? t("connect-trust") : t("connect-go")}
      </HardButton>
    </footer>
  </form>
</Modal>

<style>
  h2 {
    margin: 0 0 16px;
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  label {
    display: grid;
    grid-template-columns: 80px 1fr;
    align-items: center;
    gap: 10px;
    font-size: 13px;
  }
  label > span {
    color: var(--text-secondary);
    text-align: right;
  }
  input {
    padding: 6px 8px;
    background: var(--bg-canvas);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 13px;
    font-family: inherit;
  }
  input:focus {
    outline: none;
    border-color: var(--accent-cyan);
  }
  .hint,
  .ask {
    margin: 0;
    color: var(--text-secondary);
    font-size: 12px;
    line-height: 1.5;
  }
  .ask {
    color: var(--text-primary);
    font-size: 13px;
  }
  .fingerprint {
    font-family: var(--font-mono);
    font-size: 12px;
    word-break: break-all;
    line-height: 1.6;
    padding: 8px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg-canvas);
  }
  .failure {
    margin: 0;
    color: var(--danger);
    font-size: 12px;
  }
  footer {
    margin-top: 12px;
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 8px;
  }
</style>
