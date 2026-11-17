<script lang="ts">
  import { settingsDialog } from "../../lib/stores/settings_dialog.svelte";
  import { t } from "../../lib/i18n/t";
  import HardButton from "../hardware/HardButton.svelte";

  interface Props {
    onClose: () => void;
  }
  let { onClose }: Props = $props();

  let busy = $state(false);

  async function restoreDefaults() {
    if (busy) return;
    busy = true;
    try {
      await settingsDialog.resetPanel(settingsDialog.selected);
    } finally {
      busy = false;
    }
  }

  async function apply() {
    if (busy || !settingsDialog.dirty) return;
    busy = true;
    try {
      await settingsDialog.apply();
    } finally {
      busy = false;
    }
  }

  async function ok() {
    if (busy) return;
    busy = true;
    try {
      await settingsDialog.ok();
    } finally {
      busy = false;
      onClose();
    }
  }

  function cancel() {
    if (busy) return;
    settingsDialog.cancel();
    onClose();
  }
</script>

<!-- ⛔ One main key per panel (Oscillate's MASTER §3, Build 5.9, TASK-028): OK is the rendered key;
     Restore Defaults, Cancel and Apply are text buttons. ⚠ Each stays a `<button>` straight in the
     bar, in this order: the app leg's sweep finds Apply and Cancel by their place. -->
<div class="bar">
  <button type="button" class="freally-textbutton" onclick={restoreDefaults} disabled={busy}>{t("settings-restore-defaults")}</button>
  <span class="spacer"></span>
  <HardButton primary onclick={ok} disabled={busy}>{t("settings-ok")}</HardButton>
  <button type="button" class="freally-textbutton" onclick={cancel} disabled={busy}>{t("settings-cancel")}</button>
  <button type="button" class="freally-textbutton" onclick={apply} disabled={busy || !settingsDialog.dirty}>{t("settings-apply")}</button>
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--border);
    background: var(--kit-chassis-2);
    box-shadow: inset 0 1px 0 var(--kit-lit-edge);
  }
  .spacer {
    flex: 1;
  }
</style>
