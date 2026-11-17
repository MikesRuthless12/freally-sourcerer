<script lang="ts">
  import { queryStore } from "../../lib/stores/query.svelte";
  import { resultsStore } from "../../lib/stores/results.svelte";
  import { searchOptsStore } from "../../lib/stores/search_opts.svelte";
  import { registry } from "../../lib/commands/registry.svelte";
  import { highlight, firstError } from "../../lib/tokenizer/highlight";
  import RegexBuilder from "./RegexBuilder.svelte";
  import { t } from "../../lib/i18n/t";

  let inputEl: HTMLInputElement | undefined = $state();
  // SRC-M20 — the builder is a popover beside the regex toggle.
  let builderOpen = $state(false);
  const regexOn = $derived(searchOptsStore.get("enable_regex"));

  const segments = $derived(highlight(queryStore.source, queryStore.report));
  const err = $derived(firstError(queryStore.report));

  async function onInput(ev: Event) {
    const v = (ev.target as HTMLInputElement).value;
    await queryStore.setSource(v);
    await resultsStore.run(v);
  }

  // The Search menu's own Enable Regex, which reads and searches again
  // under the new mode: the list on screen was for the old one.
  async function toggleRegex() {
    await registry.run("search.enable_regex");
  }

  function onKey(ev: KeyboardEvent) {
    if (ev.key === "Escape") {
      if (inputEl) inputEl.value = "";
      void queryStore.setSource("");
      void resultsStore.run("");
    }
  }
</script>

<div class="search-bar">
  <div class="input-wrap">
    <div class="mirror" aria-hidden="true">
      {#each segments as seg}
        <span class={seg.className} class:err={seg.isError}>{seg.text}</span>
      {/each}
    </div>
    <input
      bind:this={inputEl}
      type="text"
      spellcheck="false"
      autocomplete="off"
      autocapitalize="off"
      class="raw"
      data-testid="search-input"
      placeholder={t("search-placeholder")}
      aria-label={t("search-placeholder")}
      value={queryStore.source}
      oninput={onInput}
      onkeydown={onKey}
    />
    <div class="tools">
      <button
        type="button"
        class="tool"
        aria-pressed={regexOn}
        title={t("menu-search-enable-regex")}
        aria-label={t("menu-search-enable-regex")}
        data-testid="regex-toggle"
        onclick={toggleRegex}>.*</button
      >
      <button
        type="button"
        class="tool"
        aria-expanded={builderOpen}
        title={t("regex-builder-title")}
        aria-label={t("regex-builder-title")}
        data-testid="regex-builder-open"
        onclick={() => (builderOpen = !builderOpen)}>⌄</button
      >
    </div>
  </div>
  {#if builderOpen}
    <RegexBuilder onclose={() => (builderOpen = false)} />
  {/if}
  {#if err}
    <div class="error-pill" role="status">
      <span class="dot"></span>
      <span>{err.message}</span>
    </div>
  {/if}
</div>

<style>
  .search-bar {
    /* `position: relative` anchors the SRC-M20 builder popover. */
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 12px;
    background: var(--chassis-fill);
    border-bottom: 1px solid var(--chassis-edge);
    box-shadow: var(--chassis-shadow);
  }

  .tools {
    position: absolute;
    top: 50%;
    right: 6px;
    transform: translateY(-50%);
    display: flex;
    gap: 2px;
    /* Above the input so the buttons are clickable; the input's own
       padding-right keeps text from running underneath them. */
    z-index: 2;
  }
  .tool {
    min-width: 24px;
    height: 24px;
    padding: 0 5px;
    border: 1px solid transparent;
    border-radius: 4px;
    background: none;
    color: var(--text-secondary);
    font: 12px/1 var(--font-mono);
    cursor: pointer;
  }
  .tool:hover:not(:disabled) {
    background: var(--color-menu-hover);
    color: var(--color-text);
  }
  /* ⛔ The toggles' four looks (TASK-031B): on (and the builder open) is green, under the
     pointer too. */
  .tool[aria-pressed="true"],
  .tool[aria-pressed="true"]:hover:not(:disabled),
  .tool[aria-expanded="true"],
  .tool[aria-expanded="true"]:hover:not(:disabled) {
    border-color: var(--color-primary-ink);
    color: var(--color-primary-ink);
    background: color-mix(in srgb, var(--color-primary) 18%, transparent);
  }

  .input-wrap {
    position: relative;
    height: 36px;
  }

  .raw,
  .mirror {
    position: absolute;
    inset: 0;
    margin: 0;
    padding: 8px 12px;
    border: 1px solid var(--color-ctl-line);
    border-radius: var(--kit-r-md);
    background: var(--color-well);
    font: 14px/1.4 var(--font-mono);
    white-space: pre;
    overflow: hidden;
    box-shadow: var(--kit-well-shadow), 0 1px 0 var(--kit-lit-edge);
  }

  .raw {
    color: var(--text-primary);
    caret-color: var(--text-primary);
    background: var(--color-well);
    z-index: 1;
    outline: none;
    /* Room for the two tool buttons overlaid on the right. */
    padding-right: 64px;
  }
  .mirror {
    display: none;
  }
  .raw::placeholder {
    color: var(--text-secondary);
  }
  .raw:focus {
    border-color: var(--color-focus);
    box-shadow: var(--kit-well-shadow), var(--focus-glow);
  }

  .mirror {
    color: var(--text-primary);
    pointer-events: none;
    z-index: 0;
  }

  /* Token classes — keys used by lib/tokenizer/highlight.ts. */
  .mirror :global(.tok-literal) { color: var(--text-primary); }
  .mirror :global(.tok-quoted) { color: var(--success); }
  .mirror :global(.tok-wildcard) { color: var(--accent-cyan); font-weight: 600; }
  .mirror :global(.tok-regex) { color: var(--accent-violet); font-style: italic; }
  .mirror :global(.tok-modifier) { color: var(--accent-orange); font-weight: 600; }
  .mirror :global(.tok-quick-filter) { color: var(--lens-similarity); font-weight: 600; }
  .mirror :global(.tok-lens-prefix) { color: var(--lens-content); font-weight: 700; }
  .mirror :global(.tok-paren) { color: var(--text-secondary); }
  .mirror :global(.tok-operator) { color: var(--warning); font-weight: 600; }
  .mirror :global(.err) {
    text-decoration: underline wavy var(--danger);
    text-underline-offset: 3px;
  }

  .error-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 2px 8px;
    background: color-mix(in srgb, var(--danger) 15%, transparent);
    border: 1px solid var(--danger);
    border-radius: 4px;
    color: var(--danger);
    font-size: 12px;
    width: fit-content;
  }
  .error-pill .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--danger);
  }
</style>
