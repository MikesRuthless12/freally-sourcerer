import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, FIXTURES, found, test } from "./window";

/**
 * Build 9 (TASK-053): a file found by the checksum a person was given, on the
 * release app. Each checksum is worked out here from the fixture's own bytes,
 * so the spec never assumes them; the app reads only the files the rest of
 * the search keeps, through Build 7's content hashing.
 */
const sum = (algorithm: string, name: string) =>
  createHash(algorithm).update(readFileSync(join(FIXTURES, name))).digest("hex");

test("sha256:, sha1: and md5: find a file by its checksum, with the rest of the search @hashes", async ({
  window: page
}) => {
  const name = "srcfx-notes-alpha.txt";
  for (const [key, algorithm] of [
    ["sha256", "sha256"],
    ["sha1", "sha1"],
    ["md5", "md5"]
  ] as const) {
    const prefix = sum(algorithm, name).slice(0, 12);
    await expect
      .poll(() => found(page, `srcfx ${key}:${prefix}`), { timeout: 30_000 })
      .toEqual([name]);
  }
  // The whole checksum, in capitals, as some tools print it.
  expect(await found(page, `srcfx sha256:${sum("sha256", name).toUpperCase()}`)).toEqual([name]);
  // One that matches no file finds nothing.
  expect(await found(page, "srcfx sha256:00000000")).toEqual([]);
});
