// ⛔ An installed copy must still find its upgrade after the app id moved
// (owner, 2026-10-02: every Freally app's identifier is now
// `com.freallyproducts.<app>`; Sourcerer's was `io.mikeweaver.freally`).
//
// ▶ **The MSI's UpgradeCode.** Without `bundle.windows.wix.upgradeCode`,
// tauri-bundler derives it — `src/bundle/windows/msi/mod.rs` in 2.9.1, the
// bundler `@tauri-apps/cli` 2.11.1 carries (2.8.1 and 2.9.4 read the same):
//
//     Uuid::new_v5(&Uuid::NAMESPACE_DNS,
//                  format!("{}.exe.app.x64", &settings.product_name()).as_bytes())
//
// and `tauri inspect wix-upgrade-code` prints the same derivation. A different
// code is a different product to Windows Installer: the new MSI (and the
// updater, which runs it) would install beside the copy already there instead
// of replacing it. It comes from the product name, not the identifier, so the
// move alone does not change it; it is pinned so that nothing else can — the
// value every release so far ("Freally Sourcerer", 0.22.0 … 0.23.2) carried.
//
// ▶ **The publisher** is the other half: unset, the bundler takes the
// identifier's second segment, which was `mikeweaver` and would have become
// `freallyproducts`, and both installers keep the install folder under
// `Software\<publisher>`. It stays `mikeweaver`.

import { describe, it, expect } from "vitest";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const conf = JSON.parse(
  readFileSync(join(__dirname, "..", "..", "src-tauri", "tauri.conf.json"), "utf8")
);

/** RFC 4122 § 4.3: a name-based (SHA-1) UUID, as the `uuid` crate's `new_v5`. */
function uuidV5(namespace: string, name: string): string {
  const hash = createHash("sha1")
    .update(Buffer.from(namespace.replaceAll("-", ""), "hex"))
    .update(name, "utf8")
    .digest()
    .subarray(0, 16);
  hash[6] = (hash[6] & 0x0f) | 0x50;
  hash[8] = (hash[8] & 0x3f) | 0x80;
  const hex = hash.toString("hex");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/** `Uuid::NAMESPACE_DNS`. */
const NAMESPACE_DNS = "6ba7b810-9dad-11d1-80b4-00c04fd430c8";

/** The product name every release so far was built under. */
const SHIPPED_AS = "Freally Sourcerer";

describe("the installers find the copy already installed", () => {
  it("derives a name-based UUID exactly as the uuid crate does", () => {
    // The `uuid` crate's documented example, and Python's `uuid5`.
    expect(uuidV5(NAMESPACE_DNS, "python.org")).toBe("886313e1-3b8a-5372-9b90-0c9aee199e5d");
  });

  it("pins the MSI's UpgradeCode to the one the bundler derived", () => {
    const pinned = conf.bundle?.windows?.wix?.upgradeCode;
    expect(pinned).toBe(uuidV5(NAMESPACE_DNS, `${SHIPPED_AS}.exe.app.x64`));
    expect(pinned).toBe("fb92b6c6-6af9-5e65-83b3-21122078cd54");
  });

  it("keeps the publisher the old identifier gave it", () => {
    expect(conf.identifier).toBe("com.freallyproducts.sourcerer");
    expect(conf.bundle?.publisher).toBe("io.mikeweaver.freally".split(".")[1]);
  });
});
