// ⛔⛔ NOTHING MOVES WHILE IDLE (the owner, 2026-11-22, for every Freally app: "if it costs that
// much of the cpu core plus some gpu, let's ensure we stop that as a global rule on all my apps").
// An endless animation keeps the window drawing for good; File Manager's idle window kept a third
// of a core and the GPU busy, and every copy on the PC ran slower while it was open. So the app's
// own stylesheets and `<style>` blocks may run an animation forever only under a working state,
// named here with why: motion only while something happens. The synced kits keep their own (each
// stops on its own: the ring once it has caught up, the intro with its window).
//
// The release app is held to it too: the app leg's `@still-idle` (`e2e/app/still.spec.ts`).

import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = resolve("src");
const SYNCED = /[\\/](ui-kit|plot-kit|cursor-kit|eula-kit|intro-kit)[\\/]/;

/** Every endless animation the app may run, by file and selector, and the work it runs during. */
const WORKING: Record<string, string> = {
  // The indexer always answers "indexed" (`index_state`), so this is only while the app is still
  // connecting to it, retried every second.
  "components/statusbar/StatusBar.svelte .pip.indexing .dot": "connecting to the indexer"
};

function files(dir: string, kinds: RegExp): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return files(path, kinds);
    return kinds.test(entry.name) && !SYNCED.test(path) ? [path] : [];
  });
}

const where = (file: string) => relative(SRC, file).replaceAll("\\", "/");

/** `file selector` for every rule that runs an animation forever. */
function endless(): string[] {
  return files(SRC, /\.(css|svelte)$/).flatMap((file) => {
    let css = readFileSync(file, "utf8");
    if (file.endsWith(".svelte")) css = /<style[^>]*>([\s\S]*?)<\/style>/.exec(css)?.[1] ?? "";
    css = css.replace(/\/\*[\s\S]*?\*\//g, "");
    return [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)]
      .filter((m) => /\banimation(-iteration-count)?\s*:[^;]*\binfinite\b/.test(m[2]!))
      .flatMap((m) => m[1]!.split(",").map((s) => `${where(file)} ${s.trim().replace(/\s+/g, " ")}`));
  });
}

describe("nothing moves while idle", () => {
  it("an animation runs forever only under a working state, named with why", () => {
    expect(endless().sort()).toEqual(Object.keys(WORKING).sort());
  });

  it("no script animation runs forever", () => {
    const forever = files(SRC, /\.(ts|js|svelte)$/).filter((file) =>
      /iterations\s*:\s*Infinity/.test(readFileSync(file, "utf8"))
    );
    expect(forever.map(where)).toEqual([]);
  });
});
