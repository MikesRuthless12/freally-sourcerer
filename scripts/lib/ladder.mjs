/**
 * What the version ladder allows, decided in one place.
 */

/**
 * Whether the docs site may offer downloads at `version` (package.json's).
 *
 * ⛔ Only a plain release, `1.0.0` or later. The beta (`v1.0.0b`) and the
 * release candidate (`v1.0.0-rc`) sit *before* "v1.0.0 — the release" on the
 * ladder although their major version is already 1, so any pre-release
 * suffix keeps the site closed — and so does anything unreadable. The owner's
 * rule is "no downloads on the docs site before the v1.0.0 release"
 * (`check-no-downloads.mjs`).
 */
export function downloadsAllowed(version) {
  const release = /^(\d+)\.\d+\.\d+$/.exec(version);
  return release !== null && Number.parseInt(release[1], 10) >= 1;
}
