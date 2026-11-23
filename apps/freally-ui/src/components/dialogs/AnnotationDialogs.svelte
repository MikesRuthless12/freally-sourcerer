<script lang="ts">
  // Build 8 (TASK-044 to TASK-046): the three dialogs that give files what a
  // person adds to them: tags, a note, a collection's name. One component,
  // because they share their look; which one is open, and on which files,
  // is `annotationsStore.editing`. Nothing is saved until OK; Cancel,
  // Escape and the window's close keep things as they were.
  import Modal from "../common/Modal.svelte";
  import HardButton from "../hardware/HardButton.svelte";
  import { annotationsStore, parseTags } from "../../lib/stores/annotations.svelte";
  import { t } from "../../lib/i18n/t";

  const MAX_NOTE = 4096;
  const editing = $derived(annotationsStore.editing);

  // ── Tags ──
  let typedTags = $state("");
  let removed = $state<string[]>([]);
  /** Every tag the chosen files carry, with how many of them carry it. */
  const carried = $derived.by(() => {
    if (editing?.kind !== "tags") return [];
    const counts = new Map<string, { tag: string; count: number }>();
    for (const f of editing.files)
      for (const tag of f.tags) {
        const k = tag.toLowerCase();
        const at = counts.get(k);
        if (at) at.count += 1;
        else counts.set(k, { tag, count: 1 });
      }
    return [...counts.values()];
  });
  const isRemoved = (tag: string) => removed.includes(tag.toLowerCase());
  function toggleRemoved(tag: string) {
    const k = tag.toLowerCase();
    removed = removed.includes(k) ? removed.filter((r) => r !== k) : [...removed, k];
  }

  // ── Note ──
  let note = $state("");

  // ── Collection name ──
  let name = $state("");
  const nameError = $derived(name.includes('"') ? t("collection-name-quote") : "");
  const nameOk = $derived(name.trim().length > 0 && !nameError);

  // Each dialog starts from what the files carry now.
  $effect(() => {
    const e = annotationsStore.editing;
    typedTags = "";
    removed = [];
    note = e?.kind === "note" ? e.note : "";
    name = e?.kind === "collection-rename" ? e.name : "";
  });

  const close = () => annotationsStore.close();

  async function submit() {
    const e = annotationsStore.editing;
    if (!e) return;
    let done = true;
    if (e.kind === "tags") {
      const add = parseTags(typedTags);
      if (add.length > 0 || removed.length > 0)
        done = await annotationsStore.editTags(e.paths, add, removed);
    } else if (e.kind === "note") {
      if (note !== e.note) done = await annotationsStore.setNote(e.path, note);
    } else if (e.kind === "collection-new") {
      if (!nameOk) return;
      done = await annotationsStore.addToCollection(name.trim(), e.paths);
    } else {
      if (!nameOk) return;
      if (name.trim() !== e.name) done = await annotationsStore.renameCollection(e.name, name.trim());
    }
    if (done) close();
  }
</script>

<Modal
  open={editing?.kind === "tags"}
  onClose={close}
  labelledBy="tags-dialog-title"
  dismissOnBackdrop={false}
  testId="tags-dialog"
  style="width: 440px; padding: 20px 24px 16px;"
>
  {#if editing?.kind === "tags"}
    <h2 id="tags-dialog-title">
      {editing.paths.length === 1
        ? t("tags-title-one", { name: editing.paths[0].split(/[\\/]/).pop() ?? "" })
        : t("tags-title-many", { count: editing.paths.length })}
    </h2>
    <form
      onsubmit={(ev) => {
        ev.preventDefault();
        void submit();
      }}
    >
      <div class="carried" data-testid="tags-carried">
        {#if carried.length === 0}
          <p class="hint">{t("tags-none")}</p>
        {:else}
          {#each carried as c (c.tag.toLowerCase())}
            <span class="chip" class:removed={isRemoved(c.tag)}>
              {c.tag}{#if editing.paths.length > 1}<span class="of">{c.count}/{editing.paths.length}</span>{/if}
              <button
                type="button"
                class="x"
                aria-label={isRemoved(c.tag) ? t("tags-keep", { tag: c.tag }) : t("tags-remove", { tag: c.tag })}
                onclick={() => toggleRemoved(c.tag)}>{isRemoved(c.tag) ? "↺" : "×"}</button
              >
            </span>
          {/each}
        {/if}
      </div>
      <label class="stack">
        <span>{t("tags-add-label")}</span>
        <input
          type="text"
          bind:value={typedTags}
          list="tags-in-use"
          placeholder={t("tags-add-placeholder")}
          autocomplete="off"
          data-testid="tags-input"
        />
      </label>
      <datalist id="tags-in-use">
        {#each annotationsStore.tags as tc (tc.tag)}
          <option value={tc.tag}></option>
        {/each}
      </datalist>
      <p class="hint">{t("tags-hint")}</p>
      <footer>
        <button type="button" class="freally-textbutton" onclick={close}>{t("settings-cancel")}</button>
        <HardButton primary type="submit">{t("settings-ok")}</HardButton>
      </footer>
    </form>
  {/if}
</Modal>

<Modal
  open={editing?.kind === "note"}
  onClose={close}
  labelledBy="note-dialog-title"
  dismissOnBackdrop={false}
  testId="note-dialog"
  style="width: 480px; padding: 20px 24px 16px;"
>
  {#if editing?.kind === "note"}
    <h2 id="note-dialog-title">{t("note-title", { name: editing.name })}</h2>
    <form
      onsubmit={(ev) => {
        ev.preventDefault();
        void submit();
      }}
    >
      <label class="stack">
        <span>{t("note-label")}</span>
        <textarea bind:value={note} rows="8" maxlength={MAX_NOTE} data-testid="note-input"></textarea>
      </label>
      <p class="hint">
        {t("note-hint")}
        <span class="count">{note.length} / {MAX_NOTE}</span>
      </p>
      <footer>
        <button type="button" class="freally-textbutton" onclick={close}>{t("settings-cancel")}</button>
        <HardButton primary type="submit">{t("settings-ok")}</HardButton>
      </footer>
    </form>
  {/if}
</Modal>

<Modal
  open={editing?.kind === "collection-new" || editing?.kind === "collection-rename"}
  onClose={close}
  labelledBy="collection-dialog-title"
  dismissOnBackdrop={false}
  testId="collection-dialog"
  style="width: 420px; padding: 20px 24px 16px;"
>
  {#if editing?.kind === "collection-new" || editing?.kind === "collection-rename"}
    <h2 id="collection-dialog-title">
      {editing.kind === "collection-new"
        ? t("collection-new-title")
        : t("collection-rename-title", { name: editing.name })}
    </h2>
    <form
      onsubmit={(ev) => {
        ev.preventDefault();
        void submit();
      }}
    >
      <label class="stack">
        <span>{t("collection-name-label")}</span>
        <input type="text" bind:value={name} maxlength="128" autocomplete="off" data-testid="collection-name" />
      </label>
      {#if nameError}<p class="error" role="alert">{nameError}</p>{/if}
      <footer>
        <button type="button" class="freally-textbutton" onclick={close}>{t("settings-cancel")}</button>
        <HardButton primary type="submit" disabled={!nameOk}>{t("settings-ok")}</HardButton>
      </footer>
    </form>
  {/if}
</Modal>

<style>
  h2 {
    margin: 0 0 14px;
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
  }
  .stack > span {
    color: var(--text-secondary);
  }
  input,
  textarea {
    padding: 6px 8px;
    background: var(--bg-canvas);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 13px;
    font-family: inherit;
  }
  textarea {
    resize: vertical;
    min-height: 120px;
  }
  input:focus,
  textarea:focus {
    outline: none;
    border-color: var(--accent-cyan);
  }
  .carried {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-height: 26px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 4px 2px 8px;
    border: 1px solid var(--border);
    border-radius: 12px;
    font-size: 12px;
    color: var(--text-primary);
    background: var(--bg-surface);
  }
  .chip.removed {
    text-decoration: line-through;
    color: var(--text-secondary);
  }
  .of {
    font-size: 11px;
    color: var(--text-secondary);
  }
  .x {
    border: 0;
    background: transparent;
    color: var(--text-secondary);
    font-size: 13px;
    line-height: 1;
    padding: 0 4px;
    border-radius: 8px;
  }
  .x:hover {
    color: var(--text-primary);
  }
  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--text-secondary);
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .count {
    font-variant-numeric: tabular-nums;
  }
  .error {
    margin: 0;
    font-size: 12px;
    color: var(--color-error);
  }
  footer {
    margin-top: 8px;
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 8px;
  }
</style>
