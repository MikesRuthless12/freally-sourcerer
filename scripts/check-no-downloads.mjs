#!/usr/bin/env node
/**
 * ⛔ No downloads on the docs site before `v1.0.0` — ported from Freally
 * Flipcopy's gate of the same name.
 *
 * ▶ Owner, 2026-10-01: *"remove those download links now"* — v1.0.0 is when the
 * apps start selling. The old site's download menu (`docs/downloads.js` and the
 * release links on `docs/index.html`) is gone; this keeps it gone. While the
 * workspace version (`Cargo.toml`, `[workspace.package]`) is below 1.0.0, any
 * page, script or data file the site publishes that links a release asset, a
 * `releases/download` or `releases/latest` URL, an installer or a bundle, or
 * carries a `download` attribute fails the run. A gate, not a promise.
 *
 * At `v1.0.0` — the release itself, not a beta or a release candidate
 * (`scripts/lib/ladder.mjs`) — this passes whatever the site links, which is the
 * point.
 */

import { readFileSync } from 'node:fs';
import { relative } from 'node:path';
import { exit } from 'node:process';

import { DOCS, ROOT, walk, workspaceVersion } from './lib/common.mjs';
import { downloadsAllowed } from './lib/ladder.mjs';

const version = workspaceVersion();
if (downloadsAllowed(version)) {
  console.log(`check-no-downloads: version ${version} — downloads are allowed on the site`);
  exit(0);
}

/** The public site's files. The Markdown beside them is the repository's, not a page. */
const SITE_EXT = new Set(['.html', '.js', '.mjs', '.json', '.css', '.xml', '.txt', '.webmanifest']);

/** An installer, archive or bundle, by extension. */
const EXT = String.raw`\.(?:exe|msi|dmg|pkg|zip|tar\.gz|tgz|appimage|deb|rpm|snap|flatpak|nupkg)`;
const ASSET = new RegExp(String.raw`${EXT}\b`, 'i');
const RULES = [
  [/releases\/(?:download|latest)/i, 'a GitHub release asset URL'],
  // The attribute itself (`<a download …>`), not the word inside a URL.
  [/<a\b[^>]*\sdownload(?=[\s=>])/i, 'a download attribute'],
  [new RegExp(String.raw`href\s*=\s*["'][^"']*${EXT}["']`, 'i'), 'a link to an installer or bundle'],
  // The manifest named in prose (the changelog explains the updater) is not a link to it.
  [/(?:href|src)\s*=\s*["'][^"']*latest\.json/i, 'a link to the update manifest'],
  [/(?:href|src)\s*=\s*["'][^"']*downloads\.js/i, "the old site's download script"],
];

const findings = [];
let scanned = 0;
for (const file of walk(DOCS, { ext: SITE_EXT })) {
  scanned += 1;
  const where = relative(ROOT, file);
  readFileSync(file, 'utf8')
    .split('\n')
    .forEach((line, at) => {
      for (const [pattern, what] of RULES) {
        if (pattern.test(line)) findings.push(`${where}:${at + 1}: ${what}: ${line.trim().slice(0, 100)}`);
      }
      // Every URL on the line, not only the first.
      for (const [url] of line.matchAll(/https?:\/\/\S+/g)) {
        if (ASSET.test(url)) findings.push(`${where}:${at + 1}: an asset URL: ${url}`);
      }
    });
}

if (scanned === 0) {
  console.error('check-no-downloads: no site files found under docs/ — the gate is looking in the wrong place');
  exit(1);
}
if (findings.length) {
  console.error(`check-no-downloads: version ${version} is before 1.0.0, and the docs site offers a download:`);
  for (const f of findings) console.error(`  - ${f}`);
  console.error('There are no downloads on the site until v1.0.0.');
  exit(1);
}
console.log(`check-no-downloads: ${scanned} site files, no download before v1.0.0 (version ${version})`);
