<script lang="ts">
  // Right-click menu on a result row. Build 1 introduces it because
  // SRC-M04/M05/M06 all describe verbs that belong on a result, and
  // there was nowhere to put them: the app had a menu bar and keyboard
  // shortcuts, but no per-row menu.
  import type { AppHandler, CustomCommand, QuoteStyle } from "../../lib/ipc/types";
  import * as files from "../../lib/ipc/files";
  import * as shell from "../../lib/ipc/shell_verbs";
  import { annotationsStore } from "../../lib/stores/annotations.svelte";
  import { contentViewStore } from "../../lib/stores/content_view.svelte";
  import { contextMenuStore } from "../../lib/stores/context_menu.svelte";
  import { customCommandsStore } from "../../lib/stores/custom_commands.svelte";
  import { deleteToTrash } from "../../lib/delete_files";
  import { selectionStore } from "../../lib/stores/selection.svelte";
  import { toastStore } from "../../lib/stores/toast.svelte";
  import { t } from "../../lib/i18n/t";

  let root = $state<HTMLDivElement | null>(null);
  let handlers = $state<AppHandler[]>([]);
  let handlersLoaded = $state(false);

  const target = $derived(contextMenuStore.target);
  /** Paths the verbs act on: the whole selection when the clicked row
   *  is part of it, otherwise just the clicked row. Matches how every
   *  file manager resolves a right-click. */
  const targetPaths = $derived.by(() => {
    if (!target) return [];
    const selected = selectionStore.paths();
    return selected.includes(target.path) && selected.length > 1 ? selected : [target.path];
  });

  // Pure function of the target — derived rather than assigned inside
  // the effect below, so editing a command in Settings while the menu
  // is open doesn't leave a stale list.
  const commands = $derived<CustomCommand[]>(
    target ? customCommandsStore.forPath(target.path) : []
  );

  // Enumerating handlers is a shell round-trip, so it waits until the
  // menu is actually open for a specific file.
  $effect(() => {
    const path = target?.path;
    handlersLoaded = false;
    handlers = [];
    if (!path || target?.remote) return;
    let cancelled = false;
    shell
      .openWithCandidates(path)
      .then((list) => {
        if (!cancelled) {
          handlers = list;
          handlersLoaded = true;
        }
      })
      .catch(() => {
        if (!cancelled) handlersLoaded = true;
      });
    return () => {
      cancelled = true;
    };
  });

  // Build 8: the collections the clicked file is in, read when the menu
  // opens for it, so it can be taken out of them.
  let inCollections = $state<string[]>([]);
  $effect(() => {
    const path = target?.path;
    inCollections = [];
    if (!path || target?.remote) return;
    let cancelled = false;
    annotationsStore
      .of([path])
      .then(([file]) => {
        if (!cancelled) inCollections = file?.collections ?? [];
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  });

  $effect(() => {
    if (target && root) root.focus();
  });

  /** Runs an action on the row the menu was opened on, and the paths it
   *  stands for. Both are taken before the menu closes: closing clears the
   *  menu's row, so read after it they were gone (found 2026-11-17: every
   *  action failed or copied an empty list). */
  async function guard(
    label: string,
    fn: (row: NonNullable<typeof target>, paths: string[]) => Promise<void>
  ) {
    const row = target;
    const paths = targetPaths;
    contextMenuStore.close();
    if (!row) return;
    try {
      await fn(row, paths);
    } catch (e) {
      toastStore.error(t("verb-failed", { verb: label, error: String(e) }), e);
    }
  }

  function copyList(style: QuoteStyle) {
    return guard(t("ctx-copy-path-list"), async (_row, paths) => {
      await shell.copyPathList(paths, style);
      toastStore.show(t("toast-copied-paths", { count: paths.length }));
    });
  }

  function onKeydown(ev: KeyboardEvent) {
    if (ev.key === "Escape") {
      ev.preventDefault();
      contextMenuStore.close();
    }
  }
</script>

<svelte:window
  onresize={() => contextMenuStore.close()}
  onblur={() => contextMenuStore.close()}
/>

{#if target}
  <!-- Click-away layer. Pointer-only: Escape on the menu itself closes
       it for keyboard users, so this needs no interactive role. -->
  <div
    class="scrim"
    role="presentation"
    onpointerdown={() => contextMenuStore.close()}
    oncontextmenu={(e) => {
      e.preventDefault();
      contextMenuStore.close();
    }}
  ></div>

  <div
    bind:this={root}
    class="menu"
    role="menu"
    tabindex="-1"
    aria-label={t("ctx-menu-label")}
    style="left: {contextMenuStore.x}px; top: {contextMenuStore.y}px;"
    onkeydown={onKeydown}
  >
    {#if target.remote}
    <!-- Build 13 (TASK-071): a row another PC found is that PC's file: its name and path can
         be copied, and nothing here opens, previews or changes it. -->
    <span class="hint">{t("results-remote-badge-title")}</span>
    <div class="group" role="group" aria-label={t("ctx-copy-path-list")}>
      <span class="group-title">{t("ctx-copy-path-list")}</span>
      <button type="button" role="menuitem" onclick={() => copyList("lines")}>
        {t("ctx-quote-lines")}
      </button>
      <button type="button" role="menuitem" onclick={() => copyList("quoted")}>
        {t("ctx-quote-quoted")}
      </button>
    </div>
    {:else}
    <button
      type="button"
      role="menuitem"
      onclick={() => guard(t("ctx-open"), (row) => files.open(row.path))}
    >
      {t("ctx-open")}
    </button>
    <button
      type="button"
      role="menuitem"
      onclick={() => guard(t("ctx-reveal"), (row) => files.reveal(row.path))}
    >
      {t("ctx-reveal")}
    </button>

    <!-- SRC-M01 -->
    <button
      type="button"
      role="menuitem"
      onclick={() =>
        guard(t("ctx-view-hits"), (row) => contentViewStore.show(row.path, row.name))}
    >
      {t("ctx-view-hits")}
    </button>

    <div class="sep" role="separator"></div>

    <!-- SRC-M04 -->
    <div class="group" role="group" aria-label={t("ctx-open-with")}>
      <span class="group-title">{t("ctx-open-with")}</span>
      {#if !handlersLoaded}
        <span class="hint">{t("ctx-loading")}</span>
      {:else if handlers.length === 0}
        <span class="hint">{t("ctx-open-with-none")}</span>
      {:else}
        {#each handlers as h (h.id)}
          <button
            type="button"
            role="menuitem"
            onclick={() => guard(h.name, (row) => shell.openWith(row.path, h.id))}
          >
            {h.name}
          </button>
        {/each}
      {/if}
    </div>

    <div class="sep" role="separator"></div>

    <!-- SRC-M05 -->
    <button
      type="button"
      role="menuitem"
      onclick={() =>
        guard(t("ctx-copy-contents"), async (row) => {
          await shell.copyFileContents(row.path);
          toastStore.show(t("toast-copied-contents", { name: row.name }));
        })}
    >
      {t("ctx-copy-contents")}
    </button>
    <button
      type="button"
      role="menuitem"
      onclick={() =>
        guard(t("ctx-copy-as-file"), async (_row, paths) => {
          await shell.copyFilesAsObjects(paths);
          toastStore.show(t("toast-copied-files", { count: paths.length }));
        })}
    >
      {t("ctx-copy-as-file")}
    </button>
    <div class="group" role="group" aria-label={t("ctx-copy-path-list")}>
      <span class="group-title">{t("ctx-copy-path-list")}</span>
      <button type="button" role="menuitem" onclick={() => copyList("lines")}>
        {t("ctx-quote-lines")}
      </button>
      <button type="button" role="menuitem" onclick={() => copyList("quoted")}>
        {t("ctx-quote-quoted")}
      </button>
      <button type="button" role="menuitem" onclick={() => copyList("space_separated")}>
        {t("ctx-quote-space")}
      </button>
      <button type="button" role="menuitem" onclick={() => copyList("escaped")}>
        {t("ctx-quote-escaped")}
      </button>
    </div>

    <div class="sep" role="separator"></div>

    <!-- SRC-M06 -->
    <button
      type="button"
      role="menuitem"
      onclick={() => guard(t("ctx-terminal-here"), (row) => shell.openTerminalHere(row.path))}
    >
      {t("ctx-terminal-here")}
    </button>
    {#each commands as c (c.id)}
      <button
        type="button"
        role="menuitem"
        onclick={() => guard(c.name, (row) => shell.runCustomCommand(c.id, row.path))}
      >
        {c.name || c.program}
      </button>
    {/each}

    <div class="sep" role="separator"></div>

    <!-- Build 8 (TASK-044 to TASK-046): what a person gives the clicked file, or the selection it
         is part of. Kept beside the index, never in the files. -->
    <button
      type="button"
      role="menuitem"
      onclick={() => guard(t("ctx-tags"), (_row, paths) => annotationsStore.openTags(paths))}
    >
      {t("ctx-tags")}
    </button>
    <button
      type="button"
      role="menuitem"
      onclick={() => guard(t("ctx-note"), (row) => annotationsStore.openNote(row.path, row.name))}
    >
      {t("ctx-note")}
    </button>
    <div class="group" role="group" aria-label={t("ctx-add-to-collection")}>
      <span class="group-title">{t("ctx-add-to-collection")}</span>
      {#each annotationsStore.collections as c (c.name)}
        <button
          type="button"
          role="menuitem"
          onclick={() =>
            guard(c.name, async (_row, paths) => {
              await annotationsStore.addToCollection(c.name, paths);
            })}
        >
          {c.name}
        </button>
      {/each}
      <button
        type="button"
        role="menuitem"
        onclick={() =>
          guard(t("ctx-new-collection"), async (_row, paths) => annotationsStore.openNewCollection(paths))}
      >
        {t("ctx-new-collection")}
      </button>
    </div>
    {#if inCollections.length > 0}
      <div class="group" role="group" aria-label={t("ctx-remove-from-collection")}>
        <span class="group-title">{t("ctx-remove-from-collection")}</span>
        {#each inCollections as name (name)}
          <button
            type="button"
            role="menuitem"
            onclick={() =>
              guard(name, async (_row, paths) => {
                await annotationsStore.removeFromCollection(name, paths);
              })}
          >
            {name}
          </button>
        {/each}
      </div>
    {/if}

    <div class="sep" role="separator"></div>

    <!-- Build 7 (TASK-041A): what the docs always said is here. The clicked row, or the
         selection it is part of, asked first. -->
    <button type="button" role="menuitem" onclick={() => guard(t("ctx-delete"), (_row, paths) => deleteToTrash(paths))}>
      {t("ctx-delete")}
    </button>
    {/if}
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 70;
  }
  .menu {
    position: fixed;
    z-index: 71;
    min-width: 220px;
    max-width: 320px;
    max-height: 70vh;
    overflow-y: auto;
    padding: 4px;
    border: 1px solid var(--color-ctl-line);
    border-radius: var(--kit-r-md);
    background: var(--color-menu-bg);
    box-shadow: var(--kit-raise);
    animation: kit-open var(--kit-t-open) var(--kit-ease);
  }
  .menu:focus-visible {
    outline: 2px solid var(--accent-cyan);
    outline-offset: -2px;
  }
  .menu button {
    display: block;
    width: 100%;
    text-align: left;
    background: transparent;
    border: 0;
    color: var(--text-primary);
    font-size: 12px;
    padding: 5px 10px;
    border-radius: 4px;
    cursor: pointer;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .menu button:hover,
  .menu button:focus-visible {
    background: var(--bg-surface);
    outline: none;
  }
  .sep {
    height: 1px;
    margin: 4px 6px;
    background: var(--border);
  }
  .group {
    display: block;
  }
  .group-title,
  .hint {
    display: block;
    padding: 4px 10px;
    font-size: 11px;
    color: var(--text-secondary);
  }
  .group button {
    padding-left: 20px;
  }
</style>
