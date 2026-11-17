<script lang="ts">
  import Modal from "../common/Modal.svelte";
  import { settingsStore } from "../../lib/stores/settings.svelte";
  import { themeStore } from "../../lib/stores/theme.svelte";
  import { foldersStore } from "../../lib/stores/folders.svelte";
  import { LOCALES } from "../../lib/i18n/bundle";
  import { t } from "../../lib/i18n/t";
  import { toastStore } from "../../lib/stores/toast.svelte";
  import HardButton from "../hardware/HardButton.svelte";
  import Segmented from "../kit/Segmented.svelte";

  // Wizard steps: 0=folders, 1=language, 2=theme. Hotkey configuration
  // intentionally lives only in the Settings → Keyboard panel, not here.
  const TOTAL_STEPS = 3;

  let step = $state(0);
  let roots = $state<string[]>([]);
  let newRoot = $state("");
  let locale = $state(settingsStore.state.locale);
  let themeChoice = $state<"system" | "light" | "dark">(settingsStore.state.theme);

  function next() {
    step = Math.min(TOTAL_STEPS - 1, step + 1);
  }
  function back() {
    step = Math.max(0, step - 1);
  }
  function addRoot() {
    if (newRoot.trim()) {
      roots = [...roots, newRoot.trim()];
      newRoot = "";
    }
  }

  async function browseRoot() {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const picked = await open({ directory: true, multiple: false });
      if (typeof picked === "string" && picked.length > 0 && !roots.includes(picked)) {
        roots = [...roots, picked];
      }
    } catch (e) {
      console.warn("[wizard] folder picker failed:", e);
    }
  }
  function removeRoot(r: string) {
    roots = roots.filter((x) => x !== r);
  }

  async function finish() {
    themeStore.set(themeChoice);
    await settingsStore.save({
      theme: themeChoice,
      locale,
      first_run_complete: true
    });
    for (const path of roots) {
      try {
        await foldersStore.add({
          id: `wizard-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
          path,
          monitor_changes: true,
          buffer_kb: 64,
          rescan_on_full_buffer: true,
          rescan_schedule: { kind: "never" }
        });
      } catch (e) {
        // The wizard is the one moment a user is told the app is being
        // set up. A root that silently fails to register means they
        // finish the wizard, search, find nothing, and have no way to
        // learn that the folder they picked was never added.
        console.warn("[wizard] failed to register root:", path, e);
        toastStore.error(t("toast-index-root-failed", { path, error: String(e) }), e);
      }
    }
  }
</script>

<!-- A gate, not a dialog: there is no way to dismiss it, which is why
     both `dismiss` props are off. It still wants the shell for the focus
     handling and the `tabindex` that `role="dialog"` requires — the one
     dialog left hand-rolled was the one every new user sees first. -->
<Modal
  open={!settingsStore.state.first_run_complete && settingsStore.loaded}
  onClose={() => {}}
  label={t("wizard-aria-label")}
  dismissOnBackdrop={false}
  dismissOnEscape={false}
  style="width: 540px; display: flex; flex-direction: column;"
>
  <header>
    <h2>{t("wizard-title")}</h2>
    <span class="step">{t("wizard-step-of-total", { step: step + 1, total: TOTAL_STEPS })}</span>
  </header>

  <div class="body">
    {#if step === 0}
      <h3>{t("wizard-step-roots")}</h3>
      <p class="hint">{t("wizard-roots-hint")}</p>
      <div class="root-add">
        <button type="button" class="freally-textbutton" onclick={browseRoot}>{t("wizard-browse")}</button>
        <input
          type="text"
          placeholder={t("wizard-roots-placeholder")}
          bind:value={newRoot}
          onkeydown={(e) => e.key === "Enter" && addRoot()}
        />
        <button type="button" class="freally-textbutton" onclick={addRoot}>{t("wizard-roots-add")}</button>
      </div>
      <ul class="roots">
        {#each roots as r (r)}
          <li>
            <span class="path">{r}</span>
            <button type="button" class="freally-textbutton" onclick={() => removeRoot(r)}>{t("wizard-roots-remove")}</button>
          </li>
        {/each}
        {#if roots.length === 0}
          <li class="empty">{t("wizard-roots-empty")}</li>
        {/if}
      </ul>
    {:else if step === 1}
      <h3>{t("wizard-step-locale")}</h3>
      <p class="hint">{t("wizard-locale-hint")}</p>
      <select bind:value={locale}>
        {#each LOCALES as l (l.value)}
          <option value={l.value}>{l.label}</option>
        {/each}
      </select>
    {:else if step === 2}
      <h3>{t("wizard-step-theme")}</h3>
      <p class="hint">{t("wizard-theme-hint")}</p>
      <!-- One of three short choices: the kit's segmented switch (Oscillate's MASTER §3). -->
      <Segmented
        label={t("wizard-step-theme")}
        value={themeChoice}
        options={(["system", "light", "dark"] as const).map((id) => ({ value: id, label: t(`theme-${id}`) }))}
        onChange={(id) => (themeChoice = id)}
        testId="wizard-theme"
      />
    {/if}
  </div>

  <footer>
    <button type="button" class="freally-textbutton" onclick={back} disabled={step === 0}>{t("wizard-back")}</button>
    <span class="grow"></span>
    <!-- ⛔ One main key: the step forward. -->
    {#if step < TOTAL_STEPS - 1}
      <HardButton primary onclick={next}>{t("wizard-next")}</HardButton>
    {:else}
      <HardButton primary onclick={finish}>{t("wizard-finish")}</HardButton>
    {/if}
  </footer>
</Modal>

<style>
  header {
    display: flex;
    align-items: baseline;
    padding: 16px 20px 12px;
    border-bottom: 1px solid var(--border);
  }
  h2 {
    flex: 1;
    margin: 0;
    font-size: 15px;
    color: var(--text-primary);
  }
  .step {
    color: var(--text-secondary);
    font-size: 12px;
  }
  .body {
    padding: 16px 20px;
    min-height: 200px;
  }
  h3 {
    margin: 0 0 8px;
    font-size: 14px;
    color: var(--text-primary);
  }
  .hint {
    margin: 0 0 12px;
    color: var(--text-secondary);
    font-size: 12px;
  }
  .root-add {
    display: flex;
    gap: 6px;
    margin-bottom: 8px;
  }
  .root-add {
    align-items: center;
  }
  .root-add input {
    flex: 1;
    background: var(--color-well);
    border: 1px solid var(--color-ctl-line);
    box-shadow: var(--kit-well-shadow), 0 1px 0 var(--kit-lit-edge);
    border-radius: var(--kit-r-sm);
    color: var(--text-primary);
    padding: 4px 8px;
    font-size: 13px;
  }
  .roots {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .roots li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    border-top: 1px solid var(--border);
  }
  .roots li.empty {
    color: var(--text-secondary);
    font-style: italic;
  }
  .path {
    flex: 1;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  select {
    width: 100%;
    background: var(--color-well);
    border: 1px solid var(--color-ctl-line);
    box-shadow: var(--kit-well-shadow), 0 1px 0 var(--kit-lit-edge);
    border-radius: var(--kit-r-sm);
    color: var(--text-primary);
    padding: 6px 10px;
    font-size: 13px;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 20px;
    border-top: 1px solid var(--border);
  }
  .grow {
    flex: 1;
  }
</style>
