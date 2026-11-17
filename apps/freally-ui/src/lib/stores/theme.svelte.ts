// Theme store — system | light | dark tri-state. Applies <html data-theme>.
//
// ⛔ The attribute is always written (the fleet's rule: the app writes
// `data-theme` on <html>, and an app that offers System resolves it and
// writes the attribute). `system` is a way of choosing between the two
// themes, not a third one: it shows what the system shows, and follows it
// when it changes. Until 2026-11-16 `system` removed the attribute and left
// the choice to `prefers-color-scheme` in the app's own tokens, which a
// kit's stylesheet cannot see (the plot kit's screens stayed dark in a
// light app).
//
// Persistence lives in settingsStore (single source of truth). This store
// is a reactive view + DOM applier so the theme flips instantly without
// blocking on the IPC round-trip; bootstrap.ts seeds `choice` from
// settingsStore.state.theme on first paint.

export type ThemeChoice = "system" | "light" | "dark";

/** The system's own theme, where the page can ask for it. */
function systemQuery(): MediaQueryList | null {
  return typeof window !== "undefined" && typeof window.matchMedia === "function"
    ? window.matchMedia("(prefers-color-scheme: dark)")
    : null;
}

/** The theme `choice` shows: dark where the system cannot be asked, as the window's first frame is. */
function resolve(choice: ThemeChoice): "light" | "dark" {
  if (choice !== "system") return choice;
  const query = systemQuery();
  return query && !query.matches ? "light" : "dark";
}

function applyToDom(choice: ThemeChoice) {
  if (typeof document === "undefined") return;
  document.documentElement.setAttribute("data-theme", resolve(choice));
}

class ThemeStore {
  choice = $state<ThemeChoice>("system");
  /** The system query being listened to, so a change of the system's theme is heard once. */
  #watching: MediaQueryList | null = null;
  #onSystem = () => {
    if (this.choice === "system") applyToDom("system");
  };

  set(next: ThemeChoice) {
    this.choice = next;
    applyToDom(next);
    this.#watch();
  }

  cycle() {
    const order: ThemeChoice[] = ["system", "light", "dark"];
    const idx = order.indexOf(this.choice);
    this.set(order[(idx + 1) % order.length]!);
  }

  #watch() {
    const query = systemQuery();
    this.#watching?.removeEventListener("change", this.#onSystem);
    this.#watching = query;
    query?.addEventListener("change", this.#onSystem);
  }
}

export const themeStore = new ThemeStore();
