#!/usr/bin/env node
/**
 * ⛔⛔ **THE DOCS SITE'S GENERATED PARTS** — ported from Freally Flipcopy's
 * generator, so the family's sites are built the same way.
 *
 * ▶ Four things on the site are derived from something else in the repository,
 * and each of them is a place a public page could quietly stop matching the
 * product:
 *
 *   1. **The ladder** on `index.html`, from `docs/ladder.json`.
 *   2. **`changelog.html`'s body**, from `docs/CHANGELOG.md`. One changelog,
 *      rendered twice — a second copy kept by hand is a second copy that goes
 *      stale, and the public one would be the stale one.
 *   3. **`i18n/<code>.js`**, one script per language from `docs/i18n/*.json`
 *      (and the changelog's translations in `docs/i18n/changelog/`), loaded by
 *      `site.js` only for the language a reader chose (a script, not a fetch,
 *      so the site works from `file://`).
 *   4. **`search-index.js`**, from the rendered pages themselves.
 *
 * ⛔ **`--check` is the gate and it writes nothing.** It regenerates in memory
 * and fails on any difference.
 *
 * ```
 * npm run site:build          # write
 * npm run site:check          # fail on drift
 * ```
 */

import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, unlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { DOCS } from './lib/common.mjs';
import { escapeHtml, renderInline, renderMarkdown, textOf } from './lib/markdown.mjs';

const CHECK = process.argv.includes('--check');

const problems = [];
const written = [];

/**
 * Writes, or in `--check` mode compares and records a problem. A Windows
 * checkout may hold CRLF; it is read as LF, which is what is written.
 */
function put(path, next, what) {
  let current = null;
  try {
    current = readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
  } catch {
    // ⚠ `null` means the file is not there yet — a real state, not an error.
  }
  if (current === next) return;
  if (CHECK) {
    problems.push(
      current === null
        ? `⛔ ${what} has never been generated (${path} is missing)`
        : `⛔ ${what} is out of date — ${path}`,
    );
    return;
  }
  writeFileSync(path, next, 'utf8');
  written.push(what);
}

/** A page as the generator compares it: LF line endings. */
const readPage = (path) => readFileSync(path, 'utf8').replace(/\r\n/g, '\n');

/** Replaces the text between two HTML comment markers. */
function betweenMarkers(source, name, replacement, path) {
  const start = `<!-- ${name}:START`;
  const end = `<!-- ${name}:END -->`;
  const from = source.indexOf(start);
  const to = source.indexOf(end);
  if (from === -1 || to === -1 || to < from) {
    problems.push(`⛔ ${path} has no ${name}:START / ${name}:END markers`);
    return source;
  }
  const afterStart = source.indexOf('-->', from) + '-->'.length;
  return source.slice(0, afterStart) + '\n' + replacement + '\n      ' + source.slice(to);
}

// ── 1. the ladder ───────────────────────────────────────────────────────────

/**
 * ⚠ Every rung's state is a word as well as a colour — a reader who cannot tell
 * the green from the grey still reads "Done".
 */
const STATE_WORDS = { done: 'Done', planned: 'Planned', goal: 'The goal', later: 'Later' };

function ladderRows() {
  const ladder = JSON.parse(readFileSync(join(DOCS, 'ladder.json'), 'utf8'));
  const rows = ['<tbody>'];
  for (const rung of ladder.rungs) {
    const word = STATE_WORDS[rung.state];
    if (word === undefined) {
      problems.push(
        `⛔ ${rung.version} has the state "${rung.state}", which is not one of ${Object.keys(STATE_WORDS).join(', ')}`,
      );
      continue;
    }
    rows.push('            <tr>');
    rows.push(`              <td><code>${escapeHtml(rung.version)}</code></td>`);
    rows.push(
      `              <td><span class="state state-${escapeHtml(rung.state)}" data-i18n="ladder.state.${escapeHtml(rung.state)}">${escapeHtml(word)}</span></td>`,
    );
    // Keyed like every other string, so the 18 catalogs translate the ladder
    // too; the site gate holds en.json to exactly this English.
    rows.push(
      `              <td data-i18n="ladder.rung.${escapeHtml(rung.version)}">${escapeHtml(rung.summary)}</td>`,
    );
    rows.push('            </tr>');
  }
  rows.push('          </tbody>');
  return rows.join('\n');
}

const indexPath = join(DOCS, 'index.html');
const indexNext = betweenMarkers(readPage(indexPath), 'LADDER', ladderRows(), 'docs/index.html');
put(indexPath, indexNext, 'the version ladder on index.html');

// ── 2. the changelog ────────────────────────────────────────────────────────

/**
 * ⛔ **The changelog in every language the site has.**
 *
 * ▶ Each heading, paragraph and list item is keyed by its own English —
 * `changelog.` and the first twelve hex digits of its SHA-256 — and carries the
 * key as `data-i18n-html`, which `site.js` fills with that language's HTML.
 * `docs/i18n/changelog/en.json` is GENERATED: every key and its English
 * Markdown, in page order, which is what a translation is made from.
 * `docs/i18n/changelog/<code>.json` is the translation: the same keys, each
 * block's Markdown in that language.
 *
 * ⚠ **A changed block is an untranslated block, by construction**: new English
 * is a new key. A language missing a key fails the build and names the block,
 * so the site never shows half a changelog in a language it says it speaks; a
 * translation of a block that is gone fails `--check` and is dropped by a build.
 */
const CHANGELOG_I18N = join(DOCS, 'i18n', 'changelog');
const changelogEnglish = new Map();
const changelogKey = (markdown) => {
  const key = `changelog.${createHash('sha256').update(markdown).digest('hex').slice(0, 12)}`;
  changelogEnglish.set(key, markdown);
  return key;
};

const changelogPath = join(DOCS, 'changelog.html');
const changelogLines = [];
let inCode = false;
for (const line of renderMarkdown(readFileSync(join(DOCS, 'CHANGELOG.md'), 'utf8'), {
  // ⚠ The document's own title is dropped: the page already has its `<h1>`, and
  // two `<h1>`s is an outline a screen reader cannot navigate.
  skipFirstHeading: true,
  blockKey: changelogKey,
}).split('\n')) {
  // ⚠ Indented to sit in the page's markup — except inside a code block, where
  // the spaces would become part of the code a reader sees and copies.
  changelogLines.push(inCode ? line : `      ${line}`);
  if (line.includes('<pre>')) inCode = true;
  if (line.includes('</pre>')) inCode = false;
}
const changelogBody = changelogLines.join('\n');
const changelogNext = betweenMarkers(
  readPage(changelogPath),
  'CHANGELOG',
  `      <h1 data-i18n="nav.changelog">Changelog</h1>\n${changelogBody}`,
  'docs/changelog.html',
);
put(changelogPath, changelogNext, "changelog.html's body");

if (!CHECK) mkdirSync(CHANGELOG_I18N, { recursive: true });
put(
  join(CHANGELOG_I18N, 'en.json'),
  `${JSON.stringify(Object.fromEntries(changelogEnglish), null, 2)}\n`,
  "the changelog's English blocks (i18n/changelog/en.json)",
);

/**
 * `code`'s changelog, as `{ key: HTML }` for its catalogue script — every block
 * the page has, or a problem naming each one it lacks.
 */
function changelogIn(code) {
  const path = join(CHANGELOG_I18N, `${code}.json`);
  const translated = existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : {};
  const html = {};
  for (const key of changelogEnglish.keys()) {
    const markdown = translated[key];
    if (typeof markdown !== 'string' || markdown.trim() === '') {
      problems.push(
        `⛔ the changelog has no ${code} for ${key}: "${changelogEnglish.get(key).slice(0, 70)}…" (docs/i18n/changelog/${code}.json)`,
      );
      continue;
    }
    html[key] = renderInline(markdown);
  }
  const gone = Object.keys(translated).filter((key) => !changelogEnglish.has(key));
  if (gone.length > 0) {
    const kept = Object.fromEntries(
      Object.entries(translated).filter(([key]) => changelogEnglish.has(key)),
    );
    put(
      path,
      `${JSON.stringify(kept, null, 2)}\n`,
      `the ${code} changelog without ${gone.length} block(s) it no longer has`,
    );
  }
  return html;
}

// ── 3. the catalogues ───────────────────────────────────────────────────────

const localeFiles = readdirSync(join(DOCS, 'i18n'))
  .filter((name) => name.endsWith('.json'))
  .sort();

const catalogues = {};
for (const name of localeFiles) {
  const code = name.replace(/\.json$/, '');
  catalogues[code] = JSON.parse(readFileSync(join(DOCS, 'i18n', name), 'utf8'));
}

/**
 * ⛔ **One script per language, loaded only by a reader who chose it.**
 *
 * ▶ `docs/i18n/<code>.js` adds that one catalogue to `window.SOURCERER_I18N`,
 * and `site.js` adds its `<script>` when the language is chosen. A script tag
 * rather than a `fetch`, so the site still works from `file://`.
 *
 * ⛔ **English has no script, and that is not a gap.** Every translatable node
 * ships its English text in the markup — that is what makes the site readable
 * with JavaScript off — and `site.js` reads it back from there.
 * `docs/i18n/en.json` stays on disk as the key set every other catalogue is
 * checked against (`scripts/site.test.mjs` reads the JSON files, not these).
 */
const catalogueScripts = new Set();
for (const [code, strings] of Object.entries(catalogues)) {
  if (code === 'en') continue;
  const name = `${code}.js`;
  catalogueScripts.add(name);
  const script = [
    `/* ⛔ GENERATED by scripts/build-docs-site.mjs from docs/i18n/${code}.json.`,
    ' * Do not edit by hand — `npm run site:check` fails if you do. */',
    // ⚠ Not pretty-printed: machine-written, machine-read, never diffed by a person.
    `(window.SOURCERER_I18N = window.SOURCERER_I18N || {})[${JSON.stringify(code)}] = ${JSON.stringify({ ...strings, ...changelogIn(code) })};`,
    '',
  ].join('\n');
  put(join(DOCS, 'i18n', name), script, `the ${code} catalogue script (i18n/${name})`);
}

/**
 * A generated file with nothing left to generate it — a language that was
 * removed — is stale: `--check` fails on it and a build deletes it, so the site
 * never serves a catalogue nobody maintains.
 */
const stale = readdirSync(join(DOCS, 'i18n'))
  .filter((name) => name.endsWith('.js') && !catalogueScripts.has(name))
  .map((name) => join(DOCS, 'i18n', name));
for (const path of stale) {
  if (CHECK) {
    problems.push(`⛔ ${path} is generated by nothing any more — run site:build to delete it`);
  } else {
    unlinkSync(path);
    written.push(`deleted ${path}`);
  }
}

// ── 4. the search index ─────────────────────────────────────────────────────

/**
 * ⛔ **Built from the RENDERED pages**, so a section that exists on the site is
 * findable and a section that does not is not.
 */
function sectionsOf(html, url) {
  const entries = [];
  // ⚠ Headings and the text that follows them, up to the next heading. Good
  // enough for a few hundred sections, and it needs no parser.
  const pattern = /<h([23])[^>]*\bid="([^"]+)"[^>]*>([\s\S]*?)<\/h\1>/g;
  const found = [];
  let match = pattern.exec(html);
  while (match !== null) {
    found.push({ at: match.index, end: pattern.lastIndex, id: match[2], title: textOf(match[3]) });
    match = pattern.exec(html);
  }
  for (let i = 0; i < found.length; i += 1) {
    const until = i + 1 < found.length ? found[i + 1].at : html.length;
    entries.push({
      url: `${url}#${found[i].id}`,
      heading: found[i].title,
      text: textOf(html.slice(found[i].end, until)).slice(0, 1200),
    });
  }
  return entries;
}

// ⚠ The in-memory versions of the two generated pages, in both modes: `put()`
// has either just written exactly these bytes or found them already on disk.
const pages = [
  ['index.html', indexNext],
  ['features.html', readPage(join(DOCS, 'features.html'))],
  ['documentation.html', readPage(join(DOCS, 'documentation.html'))],
  ['changelog.html', changelogNext],
];

const index = [];
for (const [url, html] of pages) index.push(...sectionsOf(html, url));

const searchJs = [
  '/*',
  ' * ⛔ GENERATED by scripts/build-docs-site.mjs from the rendered pages.',
  ' * Do not edit by hand.',
  ' *',
  ' * ⚠ There is no search service behind the box on this site. Typing in it',
  ' * contacts nothing — the index is this file, which the page already loaded.',
  ' */',
  `window.SOURCERER_SEARCH_INDEX = ${JSON.stringify(index, null, 1)};`,
  '',
].join('\n');
put(join(DOCS, 'search-index.js'), searchJs, 'the search index (search-index.js)');

// ── report ──────────────────────────────────────────────────────────────────

if (problems.length > 0) {
  process.stderr.write('\n⛔ THE DOCS SITE IS OUT OF DATE\n');
  for (const problem of problems) process.stderr.write(`  · ${problem}\n`);
  process.stderr.write('\nRun `npm run site:build` and commit the result.\n');
  process.exit(1);
}

if (CHECK) {
  process.stdout.write(
    `docs site: generated parts are current — ${localeFiles.length} locales, ` +
      `${index.length} indexed sections\n`,
  );
} else if (written.length === 0) {
  process.stdout.write('docs site: nothing changed\n');
} else {
  process.stdout.write(`docs site: wrote ${written.length} —\n`);
  for (const what of written) process.stdout.write(`  · ${what}\n`);
}
