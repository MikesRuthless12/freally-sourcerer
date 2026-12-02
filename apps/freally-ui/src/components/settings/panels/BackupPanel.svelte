<script lang="ts">
  import { settingsStore } from "../../../lib/stores/settings.svelte";
  import Section from "../controls/Section.svelte";
  import { ask } from "@tauri-apps/plugin-dialog";
  import { call } from "../../../lib/ipc/client";
  import { t } from "../../../lib/i18n/t";

  let toast = $state("");

  // The shell opens the dialog and writes or reads the file itself, so the path is one it watched
  // the person pick (`text_files.rs`). Found 2026-11-23 by Build 8's app leg: these called the fs
  // plugin, which the app's capability never allowed, and each said "not allowed by ACL".
  const saveText = (contents: string, fileName: string, filter: string, extensions: string[]) =>
    call<string | null>("text_file_save", { contents, fileName, filter, extensions });
  const openText = (filter: string, extensions: string[]) =>
    call<string | null>("text_file_open", { filter, extensions });

  async function exportSettings() {
    try {
      const json = JSON.stringify(settingsStore.state, null, 2);
      const path = await saveText(json, "freally-settings.toml", "TOML", ["toml"]);
      if (path === null) return;
      toast = t("backup-toast-exported", { path });
    } catch (e) {
      toast = t("backup-toast-export-failed", { error: String(e) });
    }
    setTimeout(() => (toast = ""), 4000);
  }

  async function importSettings() {
    try {
      const raw = await openText("TOML", ["toml", "json"]);
      if (raw === null) return;
      const parsed = JSON.parse(raw);
      // A settings file can define custom commands, and a custom command
      // is a program to run — `run_custom_command` spawns its `program`
      // with its `args`. Importing one silently would turn "here is my
      // Freally setup" into a launcher the user never wrote, sitting in
      // every result's context menu under a name its author chose. So the
      // programs get named and the user gets asked; declining imports
      // everything else. That is the whole difference between installed
      // and consented.
      // `parsed` is `any` out of `JSON.parse`, so the element type has to
      // be stated or the callback below is an implicit `any`. `unknown`
      // rather than `string`: this is an untrusted file, and the only
      // thing done with the value is naming it back to the user.
      const incoming: Array<{ name?: unknown; program?: unknown; args?: unknown }> = Array.isArray(
        parsed?.custom_commands
      )
        ? parsed.custom_commands
        : [];
      if (incoming.length > 0) {
        // Each command whole: its name, its program and its arguments. The
        // program alone hid what it would be run with (`powershell`, not
        // `powershell -EncodedCommand ...`; Gemini's review, S-37).
        const named = incoming
          .filter((c) => typeof c?.program === "string" && c.program !== "")
          .map((c) => {
            const args = Array.isArray(c.args) ? c.args.filter((a): a is string => typeof a === "string") : [];
            const line = [c.program as string, ...args].join(" ");
            return typeof c.name === "string" && c.name !== "" ? `${c.name}: ${line}` : line;
          });
        const programs = [...new Set(named)].join("; ");
        if (!(await ask(t("backup-confirm-import-commands", { programs }), { kind: "warning" }))) {
          delete parsed.custom_commands;
        }
      }
      const before = settingsStore.state;
      await settingsStore.patch(parsed);
      if (!(await settingsStore.flush())) {
        // Not saved: the import is undone in the app too, and flush has
        // said why. It said "Imported settings" over the failure, the
        // values kept until the app closed (Gemini's review, S-37).
        settingsStore.state = before;
        return;
      }
      toast = t("backup-toast-imported");
    } catch (e) {
      toast = t("backup-toast-import-failed", { error: String(e) });
    }
    setTimeout(() => (toast = ""), 4000);
  }

  async function exportBookmarks() {
    try {
      const bookmarks = await call<unknown[]>("bookmarks_list");
      const bundle = JSON.stringify({ kind: "srcb", bookmarks }, null, 2);
      if ((await saveText(bundle, "freally-bookmarks.srcb", "Freally Bundle", ["srcb"])) === null) return;
      toast = t("backup-toast-bookmarks-exported");
    } catch (e) {
      toast = t("backup-toast-bookmarks-export-failed", { error: String(e) });
    }
    setTimeout(() => (toast = ""), 4000);
  }

  async function importBookmarks() {
    try {
      const raw = await openText("Freally Bundle", ["srcb", "json"]);
      if (raw === null) return;
      const parsed = JSON.parse(raw) as { bookmarks?: unknown[] };
      if (Array.isArray(parsed.bookmarks)) {
        for (const b of parsed.bookmarks) {
          await call("bookmarks_save", b as Record<string, unknown>);
        }
      }
      toast = t("backup-toast-bookmarks-imported");
    } catch (e) {
      toast = t("backup-toast-bookmarks-import-failed", { error: String(e) });
    }
    setTimeout(() => (toast = ""), 4000);
  }

  // Asked through the dialog plugin and awaited: Tauri's webview answers
  // `confirm()` later, as a Promise, which is always truthy, so a question
  // asked that way was ignored (found 2026-11-17: Reset all reset everything
  // whatever the answer, and declined custom commands were imported).
  async function resetAll() {
    if (!(await ask(t("backup-confirm-reset"), { kind: "warning" }))) return;
    await settingsStore.reset();
    toast = t("backup-toast-reset");
    setTimeout(() => (toast = ""), 4000);
  }
</script>

<h1>{t("settings-group-backup")}</h1>

<Section title={t("backup-section-settings")}>
  <button class="freally-textbutton" type="button" onclick={exportSettings}>{t("settings-backup-export")}</button>
  <button class="freally-textbutton" type="button" onclick={importSettings}>{t("settings-backup-import")}</button>
</Section>

<Section title={t("backup-section-bookmarks")}>
  <button class="freally-textbutton" type="button" onclick={exportBookmarks}>{t("settings-backup-export-bookmarks")}</button>
  <button class="freally-textbutton" type="button" onclick={importBookmarks}>{t("settings-backup-import-bookmarks")}</button>
</Section>

<Section title={t("backup-section-reset")}>
  <button type="button" class="freally-textbutton" onclick={resetAll}>{t("settings-backup-reset-all")}</button>
</Section>

{#if toast}<p class="toast">{toast}</p>{/if}

<style>
  h1 { margin: 0 0 4px; font-size: 18px; color: var(--text-primary); }
  button {
    margin-right: 8px;
  }

  .toast { margin-top: 12px; color: var(--accent-cyan); font-size: 12px; }
</style>
