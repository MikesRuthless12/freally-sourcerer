// What a search asks the daemon (found 2026-11-17 by /simplify): the kinds
// (Filters toolbar, sidebar, Search menu) used to be glued into the source,
// so Search › Enable Regex read `(picture: OR attrib:D) term` as one
// pattern and the empty search's `*` failed to compile, a silent "no
// matches"; and the statistics popover asked without the kinds at all, so
// it summed a different set of files than the one on screen. Pinned here:
// the term and the kinds cross apart, regex covers the term alone, and the
// search and its statistics ask the same thing.

import { beforeEach, describe, expect, it } from "vitest";

import { searchRequest } from "../../src/lib/stores/results.svelte";
import { settingsStore } from "../../src/lib/stores/settings.svelte";
import { ALL_TYPE_FILTERS, typeFilterStore } from "../../src/lib/stores/type_filter.svelte";

const regex = (on: boolean) =>
  void settingsStore.patch({ search_opts: { ...settingsStore.state.search_opts, enable_regex: on } });

beforeEach(() => {
  typeFilterStore.setFromIds([...ALL_TYPE_FILTERS]);
  regex(false);
});

describe("searchRequest", () => {
  it("sends the term and the kinds apart, regex on the term alone", () => {
    typeFilterStore.setFromIds(["picture"]);
    regex(true);
    const r = searchRequest("srcfx-.*-photo")!;
    expect(r.source).toBe("srcfx-.*-photo");
    expect(r.opts.filter).toBe("picture:");
    expect(r.opts.search_opts?.enable_regex).toBe(true);
  });

  it("everything, nothing typed: the whole index, never a regex", () => {
    regex(true);
    const r = searchRequest("   ")!;
    expect(r.source).toBe("*");
    expect(r.opts.filter).toBe("");
    expect(r.opts.search_opts?.enable_regex).toBe(false);
  });

  it("a kind, nothing typed: the kind alone", () => {
    typeFilterStore.setFromIds(["audio"]);
    regex(true);
    const r = searchRequest("")!;
    expect(r.source).toBe("");
    expect(r.opts.filter).toBe("audio:");
    expect(r.opts.search_opts?.enable_regex).toBe(false);
  });

  it("no kind at all: nothing to ask", () => {
    typeFilterStore.setFromIds([]);
    expect(searchRequest("srcfx")).toBeNull();
  });
});
