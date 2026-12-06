<script lang="ts">
  // Options › Search From Another PC (Build 13, TASK-070; the owner's design of 2026-12-05):
  // the server another PC on the home network searches. Off until turned on; it says what
  // it shows and to whom. Its presses act at once (the Settings rule), and the token is
  // shown once, when it is made.
  import { networkStore } from "../../../lib/stores/network.svelte";
  import Section from "../controls/Section.svelte";
  import Checkbox from "../controls/Checkbox.svelte";
  import TextInput from "../controls/TextInput.svelte";
  import NumberInput from "../controls/NumberInput.svelte";
  import { t } from "../../../lib/i18n/t";
  import * as files from "../../../lib/ipc/files";
  import ReportButton from "../../common/ReportButton.svelte";

  let busy = $state(false);
  let toast = $state("");
  /** The backend's own words behind a failure, for its Report button. */
  let failure = $state<string | null>(null);

  /** Each toast's number: a timer clears only the toast it was set for. */
  let shown = 0;

  /** Show `text`; a failure (`error`) stays until the next press, since it
   *  carries a Report button, and anything else goes after 3 s. */
  function say(text: string, error?: unknown) {
    toast = text;
    failure = error === undefined ? null : String(error);
    const mine = ++shown;
    if (failure === null) setTimeout(() => shown === mine && (toast = ""), 3000);
  }

  /** Run one press of the panel: what it did, or what went wrong. */
  async function press(work: () => Promise<string>) {
    if (busy) return;
    busy = true;
    say("");
    try {
      say(await work());
    } catch (e) {
      say(t("lan-failed", { error: String(e) }), e);
    } finally {
      busy = false;
    }
  }

  const onOff = (on: boolean) =>
    press(async () => {
      if (!on) {
        await networkStore.stop();
        return t("lan-off");
      }
      await networkStore.start();
      return networkStore.status.listening ? t("lan-started") : "";
    });

  const newToken = () =>
    press(async () => {
      await networkStore.newToken();
      return t("lan-token-made");
    });

  const copyToken = () =>
    press(async () => {
      await files.copyText(networkStore.shownToken ?? "");
      return t("lan-token-copied");
    });

  const status = $derived(networkStore.status);
</script>

<h1>{t("settings-node-https-server")}</h1>
<p class="hint">{t("lan-intro")}</p>

<Section title={t("section-bind")}>
  <Checkbox id="ns-running" label={t("lan-enable")}
    checked={status.server_on} disabled={busy}
    onChange={(on) => onOff(on)} />
  <TextInput id="ns-bind" label={t("settings-net-bind")}
    value={networkStore.desiredBind}
    onChange={(v) => (networkStore.desiredBind = v)} />
  <NumberInput id="ns-port" label={t("settings-net-port")} min={1} max={65535}
    value={networkStore.desiredPort}
    onChange={(n) => (networkStore.desiredPort = n)} />
  <p class="state" data-testid="lan-state" role="status">
    {#if status.listening}
      {t("lan-listening", { address: status.listening })}
    {:else if status.server_on && status.error}
      {t("lan-not-listening", { error: status.error })}
    {:else}
      {t("lan-off")}
    {/if}
  </p>
  {#if status.fingerprint}
    <p class="muted">{t("lan-fingerprint")}</p>
    <code class="fingerprint" data-testid="lan-fingerprint">{status.fingerprint}</code>
  {/if}
</Section>

<Section title={t("lan-token-section")}>
  {#if networkStore.shownToken}
    <p class="muted">{t("lan-token-once")}</p>
    <code class="token" data-testid="lan-token">{networkStore.shownToken}</code>
    <button class="freally-textbutton" type="button" onclick={copyToken} disabled={busy}>{t("lan-token-copy")}</button>
  {:else if status.token_set}
    <p class="muted">{t("lan-token-kept")}</p>
  {:else}
    <p class="muted">{t("lan-token-none")}</p>
  {/if}
  <button class="freally-textbutton" type="button" onclick={newToken} disabled={busy}>{t("settings-net-token-regen")}</button>
  {#if toast}<p class="toast">{toast}<ReportButton message={failure} /></p>{/if}
</Section>

<style>
  h1 { margin: 0 0 4px; font-size: 18px; color: var(--text-primary); }
  .hint { margin: 0 0 16px; color: var(--text-secondary); font-size: 12px; line-height: 1.5; }
  button {
    margin-top: 6px;
    margin-right: 8px;
  }
  .toast { margin-top: 8px; color: var(--accent-cyan); font-size: 12px; }
  .state { margin: 6px 0 0; color: var(--text-primary); font-size: 12px; }
  .muted { margin: 8px 0 4px; color: var(--text-secondary); font-size: 12px; }
  .fingerprint,
  .token {
    display: block;
    font-family: var(--font-mono);
    font-size: 12px;
    word-break: break-all;
    user-select: all;
  }
</style>
