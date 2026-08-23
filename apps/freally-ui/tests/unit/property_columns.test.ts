// SRC-N06 / SRC-N07 — the client half of the property lens.
//
// Three things are worth pinning here, and each one is a thing that
// would fail silently otherwise:
//
//   1. The column-id namespace. `prop:width` has to round-trip, and a
//      built-in id has to *not* look like a property, or the six fixed
//      columns would start reading from `hit.props`.
//   2. The wire shape of `query.run`'s new field, for the same reason
//      `query_wire.test.ts` exists: Tauri drops arguments the Rust
//      command does not declare, silently.
//   3. The registry's derived labels, because they are what the header
//      renders in every locale.

import { describe, it, expect, beforeEach } from "vitest";
import { setIpcMock } from "../../src/lib/ipc/client";
import * as query from "../../src/lib/ipc/query";
import {
  AUTO_LAYOUTS,
  PROPERTIES,
  propertyByKey,
  propertyColumnId,
  propertyKeyOf,
  propertyLabel
} from "../../src/lib/properties";

let last: { cmd: string; args: Record<string, unknown> } | null = null;

beforeEach(() => {
  last = null;
  setIpcMock(<T,>(cmd: string, args?: Record<string, unknown>) => {
    last = { cmd, args: args ?? {} };
    return Promise.resolve({ handle: "h1" } as T);
  });
});

describe("property column ids", () => {
  it("round-trips a registry key through the prop: namespace", () => {
    expect(propertyColumnId("width")).toBe("prop:width");
    expect(propertyKeyOf("prop:width")).toBe("width");
    expect(propertyKeyOf("prop:aspect-ratio")).toBe("aspect-ratio");
  });

  it("does not mistake a built-in column for a property", () => {
    for (const id of ["name", "path", "size", "modified", "type", "ext"]) {
      expect(propertyKeyOf(id)).toBeNull();
    }
  });
});

describe("the registry", () => {
  it("has no duplicate keys", () => {
    const keys = PROPERTIES.map((p) => p.key);
    expect(new Set(keys).size).toBe(keys.length);
  });

  it("derives a readable label from every key", () => {
    expect(propertyLabel("width")).toBe("Width");
    expect(propertyLabel("aspect-ratio")).toBe("Aspect ratio");
    expect(propertyLabel("camera-model")).toBe("Camera model");
    // Every key produces something non-empty, since the header has no
    // fallback to fall back to.
    for (const spec of PROPERTIES) {
      expect(propertyLabel(spec.key).length).toBeGreaterThan(0);
    }
  });

  it("resolves every key it lists", () => {
    for (const spec of PROPERTIES) {
      expect(propertyByKey(spec.key)?.key).toBe(spec.key);
    }
    expect(propertyByKey("widht")).toBeUndefined();
  });

  it("names only real properties in the automatic layouts", () => {
    // A layout naming a key that does not exist would add a column that
    // is blank forever.
    for (const [kind, keys] of Object.entries(AUTO_LAYOUTS)) {
      for (const key of keys) {
        expect(propertyByKey(key), `${kind} layout names ${key}`).toBeDefined();
      }
    }
  });
});

describe("query.run wire shape — property columns", () => {
  it("sends the requested property keys camelCased", async () => {
    await query.run("alpha", { property_columns: ["width", "camera-model"] });
    expect(last?.cmd).toBe("query_run");
    expect(last?.args.propertyColumns).toEqual(["width", "camera-model"]);
  });

  it("sends an empty list when no property column is on screen", async () => {
    await query.run("alpha");
    // Not `undefined`: the daemon reads the field, and an absent one
    // would be indistinguishable from a client too old to send it.
    expect(last?.args.propertyColumns).toEqual([]);
  });
});

describe("query.stats wire shape", () => {
  it("sends the same match mode the search ran under", async () => {
    await query.stats("alpha", {
      strict_everything: true,
      search_opts: { match_case: true, match_whole_word: true }
    });
    expect(last?.cmd).toBe("query_stats");
    expect(last?.args.source).toBe("alpha");
    expect(last?.args.strictEverything).toBe(true);
    expect(last?.args.searchOpts).toMatchObject({
      match_case: true,
      whole_word: true
    });
  });
});
