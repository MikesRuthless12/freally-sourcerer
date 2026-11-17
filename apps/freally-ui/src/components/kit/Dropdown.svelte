<script lang="ts" module>
  /** One choice in a dropdown. */
  export interface Choice<T extends string> {
    readonly value: T;
    readonly label: string;
    /** A second line beside it (a figure, a format) in the list only. */
    readonly detail?: string;
    readonly disabled?: boolean;
    /** For a language's own name, so a screen reader says it in that voice. */
    readonly lang?: string;
  }

  export const TYPE_AHEAD_MS = 500;
</script>

<script lang="ts" generics="T extends string">
  // ⛔⛔ THE DROPDOWN: ONE OF MANY — Freally Oscillate's `kit/Dropdown.tsx` (TASK-437B), ported to
  // Svelte 5 (Build 5.9, TASK-027). Direction C's selector window (a recessed field, its value, a
  // chevron behind a rule) opening a list in a floating layer, `role="listbox"`, the chosen option
  // ticked.
  //
  // ⚠ The keyboard, all of it: Enter, Space or ArrowDown opens (ArrowUp opens at the end); the
  // arrows, Home and End move; letters jump (type-ahead); Enter or Space chooses; Escape closes and
  // gives focus back to the field; Tab closes from the field's place; a press outside closes; and
  // the keys the list answers never reach the page's shortcuts. ⚠ The list is moved to `<body>`
  // and placed from the field (`layer.ts`), so no panel clips it and no dialog's glass holds it.
  // ⛔ Disabled means disabled: the field takes no press and the list never opens; its tooltip
  // says why.
  import { edge, nextEnabled, pageIsRtl, place, portal, uid } from "./layer";

  interface Props {
    /** Its name: the field's accessible name, shown above it unless `hideLabel`. */
    label: string;
    hideLabel?: boolean;
    disabled?: boolean;
    disabledReason?: string;
    testId?: string;
    /** The field's width (`150px`, `12em`); its content's by default. */
    width?: string;
    /** What it chooses, said more fully than its name: its tooltip, and a reader's description. */
    description?: string;
    /** The status bar's line for it, under the pointer. */
    hint?: string;
    value: T;
    options: readonly Choice<T>[];
    onChange: (value: T) => void;
  }

  let { label, hideLabel, disabled, disabledReason, testId, width, description, hint, value, options, onChange }: Props =
    $props();

  const id = uid("kit-dropdown");
  const listId = `${id}-list`;

  let open = $state(false);
  let active = $state(-1);
  let at = $state<{ left: number; top: number; minWidth: number } | null>(null);
  let field = $state<HTMLButtonElement | null>(null);
  let list = $state<HTMLUListElement | null>(null);
  let typed = { text: "", at: 0 };

  const rows = $derived(options.map((option) => ({ label: option.label, disabled: option.disabled === true })));
  const off = $derived(rows.map((row) => row.disabled));
  const selected = $derived(options.findIndex((option) => option.value === value));
  const tip = $derived(disabled === true && disabledReason !== undefined ? `${label} — ${disabledReason}` : description);

  function close(refocus: boolean) {
    open = false;
    at = null;
    if (refocus) field?.focus();
  }

  function openAt(row: number) {
    active = row >= 0 && off[row] !== true ? row : edge(off, 1);
    open = true;
  }

  // ⚠ Placed once drawn, so its real height decides above or below.
  $effect(() => {
    if (!open || field === null || list === null) return;
    const anchor = field.getBoundingClientRect();
    const size = list.getBoundingClientRect();
    const spot = place(
      anchor,
      { width: Math.max(size.width, anchor.width), height: size.height },
      { width: window.innerWidth, height: window.innerHeight },
      { rtl: pageIsRtl() }
    );
    at = { left: spot.left, top: spot.top, minWidth: anchor.width };
  });

  // ⛔ Focused once shown, never while hidden: Chromium and WebKit refuse the focus to a
  // `visibility: hidden` element, so its keys would go to the field.
  const placed = $derived(at !== null);
  $effect(() => {
    if (open && placed) list?.focus();
  });

  // ⛔ The active row in sight, on opening and as the keys move it: `aria-activedescendant` moves
  // no scroll in any engine.
  $effect(() => {
    if (open && placed && active >= 0) list?.children[active]?.scrollIntoView?.({ block: "nearest" });
  });

  // ⚠ A press outside, the window resizing, or a scroll that moves the field closes it: placed
  // `fixed` from the field, the list would float where the field was. Only a scroll of the page or
  // of a pane that HOLDS the field, never the list's own.
  $effect(() => {
    if (!open) return;
    const outside = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (target !== null && (list?.contains(target) || field?.contains(target))) return;
      close(false);
    };
    const scroll = (event: Event) => {
      const { target } = event;
      if (target === window || (target instanceof Node && field !== null && target.contains(field))) close(false);
    };
    const resize = () => close(false);
    document.addEventListener("pointerdown", outside, true);
    window.addEventListener("scroll", scroll, true);
    window.addEventListener("resize", resize);
    return () => {
      document.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("scroll", scroll, true);
      window.removeEventListener("resize", resize);
    };
  });

  /** Type-ahead: the next row whose label starts with what was typed. */
  function jump(key: string) {
    const now = Date.now();
    const text = now - typed.at < TYPE_AHEAD_MS ? typed.text + key : key;
    typed = { text, at: now };
    const wanted = text.toLocaleLowerCase();
    const start = text.length === 1 ? active + 1 : active;
    for (let i = 0; i < rows.length; i += 1) {
      const row = rows[(start + i) % rows.length];
      if (row !== undefined && !row.disabled && row.label.toLocaleLowerCase().startsWith(wanted)) {
        active = (start + i) % rows.length;
        return;
      }
    }
  }

  function choose(row: number) {
    const option = options[row];
    if (option === undefined) return;
    close(true);
    if (option.value !== value) onChange(option.value);
  }

  // ⛔ A key the list answers is the list's, kept from the page as well as from the browser.
  // ⛔ Tab gives the focus back to the field first, so the browser's own Tab moves on from the
  // field's place, never from the end of `<body>` where the list sits, nor out of a dialog's trap.
  function onListKey(event: KeyboardEvent) {
    const own = (): void => {
      event.preventDefault();
      event.stopPropagation();
    };
    switch (event.key) {
      case "ArrowDown":
        own();
        active = nextEnabled(off, active, 1);
        return;
      case "ArrowUp":
        own();
        active = nextEnabled(off, active, -1);
        return;
      case "Home":
        own();
        active = edge(off, 1);
        return;
      case "End":
        own();
        active = edge(off, -1);
        return;
      case "Enter":
      case " ":
        own();
        if (active >= 0 && off[active] !== true) choose(active);
        return;
      case "Escape":
        own();
        close(true);
        return;
      case "Tab":
        close(true);
        return;
      default:
        if (event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
          own();
          jump(event.key);
        } else if (!event.ctrlKey && !event.metaKey) {
          // ⛔ Nor a key it does not answer: the list sits outside every editor, so a key that
          // reached the page would act on what is behind it. Only a Ctrl/⌘ chord goes on.
          event.stopPropagation();
        }
    }
  }

  /**
   * ⛔ The list's keys, on the list itself and never by Svelte's delegation: the list sits on
   * `<body>`, outside the app's root, so a delegated handler would run at `document`, after the
   * page's own key listeners, too late for `stopPropagation` to keep a key from them.
   */
  function ownKeys(node: HTMLElement, handler: (event: KeyboardEvent) => void) {
    node.addEventListener("keydown", handler);
    return { destroy: () => node.removeEventListener("keydown", handler) };
  }

  /** The field's keys: open, from the start or the end. */
  function onFieldKey(event: KeyboardEvent) {
    if (disabled === true) return;
    if (event.key === "ArrowDown" || event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      openAt(selected);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      openAt(edge(off, -1));
    }
  }

  // ⚠ A key that opens the list prevents its default, so the browser makes no click of it.
  function onFieldPress() {
    if (disabled === true) return;
    if (open) close(false);
    else openAt(selected);
  }
</script>

<span class="freally-kit-dropdown" data-hint={hint}>
  <span id={`${id}-label`} class="freally-kit-eng" hidden={hideLabel === true}>{label}</span>
  <button
    bind:this={field}
    {id}
    type="button"
    class="freally-kit-selwin"
    style:inline-size={width}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls={open ? listId : undefined}
    aria-labelledby={`${id}-label ${id}`}
    aria-describedby={description === undefined ? undefined : `${id}-desc`}
    data-multi={false}
    data-value={value}
    data-tip={tip}
    data-testid={testId}
    {disabled}
    onclick={onFieldPress}
    onkeydown={onFieldKey}

  >
    <span class="freally-kit-selwin-value">{options[selected]?.label ?? ""}</span>
    {#if description !== undefined}
      <span id={`${id}-desc`} class="freally-visually-hidden">{description}</span>
    {/if}
    <span class="freally-kit-selwin-chevron" aria-hidden="true">
      <svg viewBox="0 0 12 12" aria-hidden="true" focusable="false">
        <polyline points="2.5,4.5 6,8 9.5,4.5" fill="none" stroke="currentColor" stroke-width="1.75" />
      </svg>
    </span>
  </button>
</span>

{#if open}
  <!-- ⚠ Hidden until placed, so it never shows a frame at the corner. -->
  <ul
    use:portal
    bind:this={list}
    id={listId}
    role="listbox"
    tabindex="-1"
    class="freally-kit-list"
    aria-labelledby={`${id}-label`}
    aria-activedescendant={active >= 0 ? `${id}-o${active}` : undefined}
    data-testid={testId === undefined ? undefined : `${testId}-list`}
    style:visibility={at === null ? "hidden" : undefined}
    style:left={`${at?.left ?? 0}px`}
    style:top={`${at?.top ?? 0}px`}
    style:min-inline-size={at === null ? undefined : `${at.minWidth}px`}
    use:ownKeys={onListKey}
  >
    {#each options as option, row (option.value)}
      <!-- ⚠ The keys are the listbox's (it holds the focus and names the active row), as the
           ARIA listbox pattern has them: a row takes only the pointer. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id={`${id}-o${row}`}
        role="option"
        class="freally-kit-option"
        data-value={option.value}
        aria-selected={row === selected}
        aria-disabled={option.disabled === true ? true : undefined}
        data-active={row === active}
        lang={option.lang}
        onpointermove={() => {
          if (option.disabled !== true) active = row;
        }}
        onclick={() => {
          if (option.disabled !== true) choose(row);
        }}
      >
        <span class="freally-kit-tick">
          <svg viewBox="0 0 16 16" aria-hidden="true" focusable="false">
            <polyline
              points="3.5,8.5 6.5,11.5 12.5,4.5"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        </span>
        {option.label}
        {#if option.detail !== undefined}
          <span class="freally-kit-option-detail">{option.detail}</span>
        {/if}
      </li>
    {/each}
  </ul>
{/if}
