/**
 * ⛔ The docs site's gate, ported from Freally Flipcopy's `scripts/site.test.mjs`
 * (run with `node --test`, because this repository's root has no Vitest):
 *
 *  - every relative link and source on every page resolves;
 *  - nothing is requested from a third party (no CDN, analytics, tracker or
 *    embedded font) — the only absolute URLs are links a reader clicks;
 *  - dark only: no light palette, no theme switch, no theme button;
 *  - the family's design tokens, the hero icon at 96px, and no link to a bug
 *    report in the footer (reports come only from the app);
 *  - the 18 catalogs pass the locale rules (`scripts/lib/locales.mjs`: the same
 *    keys, actually translated, no mojibake), English is exactly what the
 *    markup says, and a translated string keeps its markup and its code;
 *  - each language's catalogue script exists for `site.js` to load;
 *  - the changelog is keyed block by block and translated whole.
 *
 * That the generated parts (the ladder, the changelog, the catalogue scripts,
 * the search index) are current is `npm run site:check`'s
 * (`scripts/build-docs-site.mjs --check`); that nothing offers a download before
 * 1.0.0 is `npm run site:no-downloads`'s.
 */

import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { DOCS } from './lib/common.mjs';
import { CODES, onlyInvariant, problems } from './lib/locales.mjs';
import { textOf } from './lib/markdown.mjs';

const PAGES = ['index.html', 'features.html', 'documentation.html', 'changelog.html'];
const read = (...parts) => readFileSync(join(DOCS, ...parts), 'utf8').replace(/\r\n/g, '\n');
const html = Object.fromEntries(PAGES.map((p) => [p, read(p)]));
const SITE_JS = read('site.js');
const SEARCH_JS = read('search.js');
const STYLES = read('styles.css');

/** Words that are the same in every language on purpose: names and standards. */
const INVARIANT = [
  'Freally Sourcerer',
  'Freally',
  'Sourcerer',
  'Everything',
  'voidtools',
  'Windows',
  'macOS',
  'Linux',
  'NTFS',
  'FSEvents',
  'inotify',
  'fanotify',
  'LUFS',
  'PDF',
  'JSON',
  'NDJSON',
  'CSV',
  'YAML',
  'SQLite',
  'CI',
  '→',
];

/**
 * Strings that are correctly the same as English in one language, each with
 * its reason — per locale and per key, never a blanket word list, and the
 * locale rules fail when an excuse outlives the match it excuses.
 */
const SAME_AS_ENGLISH = {
  de: { 'ladder.version': '"Version" is the German word.' },
  fr: {
    'ladder.version': '"Version" is the French word.',
    'nav.documentation': '"Documentation" is the French word.',
    'docs.title': '"Documentation" is the French word.',
  },
};

/** The part of `changelog.html` the generator writes. */
const changelogBody = (page) =>
  page.slice(page.indexOf('<!-- CHANGELOG:START'), page.indexOf('<!-- CHANGELOG:END'));

/** Inner HTML as the catalogs hold it: whitespace collapsed. */
const normal = (inner) => inner.replace(/\s+/g, ' ').trim();

/**
 * `data-i18n-attr="placeholder:search.placeholder"` as `[[attribute, key]]`,
 * both halves trimmed — exactly `attrPairs` in `docs/site.js`.
 */
const attrPairs = (value) =>
  value.split(',').map((pair) => {
    const [attr, key] = pair.split(':');
    return [attr.trim(), key.trim()];
  });

/**
 * Every key the pages carry, with the English the markup holds: `data-i18n`
 * (its text), `data-i18n-attr` (the attribute) and `data-i18n-html` outside the
 * generated changelog (its inner HTML, for the strings that carry code).
 */
function markupEnglish() {
  const out = new Map();
  for (const [page, source] of Object.entries(html)) {
    const own = page === 'changelog.html' ? source.replace(changelogBody(source), '') : source;
    for (const m of own.matchAll(/<(\w+)[^>]*?\sdata-i18n="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g)) {
      out.set(m[2], textOf(m[3]));
    }
    for (const m of own.matchAll(
      /<(\w+)[^>]*?\sdata-i18n-html="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g,
    )) {
      out.set(m[2], normal(m[3]));
    }
    for (const m of own.matchAll(/<\w+[^>]*data-i18n-attr="([^"]+)"[^>]*>/g)) {
      for (const [attr, key] of attrPairs(m[1])) {
        const value = new RegExp(`\\s${attr}="([^"]*)"`).exec(m[0])?.[1] ?? '';
        out.set(key, textOf(value));
      }
    }
  }
  return out;
}

/** The keys whose English carries markup: they are filled as HTML. */
function htmlKeys() {
  const keys = new Set();
  for (const source of Object.values(html)) {
    for (const m of source.matchAll(/\sdata-i18n-html="([^"]+)"/g)) {
      if (!m[1].startsWith('changelog.')) keys.add(m[1]);
    }
  }
  return keys;
}

/** The markup of an HTML string: its tags in order, and the text of each code and kbd. */
const markupOf = (s) => ({
  tags: [...s.matchAll(/<\/?([a-z]+)\b[^>]*>/g)].map((m) => m[0].replace(/\s+/g, ' ')).sort(),
  literal: [...s.matchAll(/<(code|kbd)>([\s\S]*?)<\/\1>/g)].map((m) => m[0]).sort(),
});

const catalog = (code) => JSON.parse(read('i18n', `${code}.json`));

describe('the docs site: files and requests', () => {
  for (const page of PAGES) {
    it(`${page} links only files that exist`, () => {
      const local = [...html[page].matchAll(/\b(?:href|src|poster)="([^"]+)"/g)]
        .map((m) => m[1])
        .filter((url) => !/^[a-z]+:|^\/\/|^#/i.test(url))
        .map((url) => url.replace(/[?#].*$/, ''));
      assert.ok(local.length > 3);
      for (const url of local) assert.ok(existsSync(join(DOCS, url)), url);
    });

    it(`${page} loads nothing from a third party`, () => {
      const loads = [
        ...html[page].matchAll(/<(?:script|img|video|source|iframe|link)\b[^>]*>/g),
      ].map((m) => m[0]);
      const remote = loads.filter((tag) => /\b(?:src|href|poster)="(?:[a-z]+:)?\/\//i.test(tag));
      assert.deepEqual(remote, []);
    });

    it(`${page} wears the Sourcerer icon and the family's header, nav and footer`, () => {
      assert.match(html[page], /<img src="sourcerer-icon\.png" alt="" width="28" height="28" \/>/);
      const nav = [...html[page].matchAll(/<nav class="site-nav"[\s\S]*?<\/nav>/g)][0]?.[0] ?? '';
      const links = [...nav.matchAll(/href="([^"]+)"/g)].map((m) => m[1]);
      assert.deepEqual(links, ['index.html', 'features.html', 'documentation.html', 'changelog.html']);
      assert.match(nav, /<select class="locale"/);
      assert.match(html[page], /<meta name="color-scheme" content="dark" \/>/);
    });

    // ⛔ Owner: reports come only from the app, never from a link on the site.
    it(`${page} has no link in its footer`, () => {
      const footer = /<footer[\s\S]*?<\/footer>/.exec(html[page])?.[0] ?? '';
      assert.ok(footer.length > 0);
      assert.doesNotMatch(footer, /<a\b/);
      assert.doesNotMatch(footer, /report/i);
    });
  }

  it('the home and features pages show the icon at 96px', () => {
    for (const page of ['index.html', 'features.html']) {
      assert.match(html[page], /<img class="mark" src="sourcerer-icon\.png" alt="" width="96" height="96" \/>/);
    }
    assert.match(STYLES, /\.hero img\.mark \{\s*width: 96px;\s*height: 96px;/);
  });

  it('carries the new icon set, and none of the old ones', () => {
    for (const name of [
      'favicon.ico',
      'favicon-32.png',
      'favicon-48.png',
      'favicon-96.png',
      'favicon-192.png',
      'apple-touch-icon.png',
      'sourcerer-icon.png',
    ]) {
      assert.ok(existsSync(join(DOCS, name)), name);
    }
    for (const old of ['icon.png', 'freally_app_icon.png', 'freally_app_icon.original.png']) {
      assert.ok(!existsSync(join(DOCS, old)), old);
    }
  });

  it('the scripts build no absolute URL to load', () => {
    for (const [name, source] of [
      ['site.js', SITE_JS],
      ['search.js', SEARCH_JS],
    ]) {
      const code = source.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
      assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i, name);
      assert.doesNotMatch(code, /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket/, name);
    }
  });

  it('the stylesheet imports nothing and embeds no font', () => {
    // Comments may name what the sheet refuses to do.
    const css = STYLES.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /@import|@font-face|url\(\s*['"]?(?:https?:)?\/\//);
  });

  it('is published as-is (no Jekyll)', () => {
    assert.ok(existsSync(join(DOCS, '.nojekyll')));
  });

  it("uses the family's token values (Freally Flipcopy's, ground #090c09)", () => {
    const FAMILY = {
      '--color-bg': '#090c09',
      '--color-surface': '#131813',
      '--color-surface-2': '#1a211a',
      '--color-border': '#27302a',
      '--color-primary': '#79d920',
      '--color-primary-hot': '#8cf523',
      '--color-on-primary': '#090c09',
      '--color-signal': '#22d3ee',
      '--color-text': '#e8eaf0',
      '--color-text-2': '#9aa3b2',
      '--color-text-3': '#858fa0',
      '--color-success': '#4ade80',
      '--color-warning': '#fbbf24',
      '--color-error': '#f87171',
    };
    for (const [name, value] of Object.entries(FAMILY)) {
      assert.equal(new RegExp(`${name}:\\s*(#[0-9a-f]{6})`, 'i').exec(STYLES)?.[1], value, name);
    }
  });
});

/**
 * ⛔ DARK ONLY (owner): one palette, `color-scheme: dark`, and nothing on the
 * site that could make a second theme — Flipcopy's `theme.dark-only.test.ts`
 * patterns, held over this site's pages, stylesheet and scripts.
 */
describe('the docs site: dark only', () => {
  const files = readdirSync(DOCS).filter((name) => /\.(html|css|js)$/.test(name));
  /** Built from pieces so this file's own text is not a match. */
  const LIGHT = ['li', 'ght'].join('');
  const FORBIDDEN = [
    [new RegExp(`prefers-color-scheme\\s*:\\s*${LIGHT}`), 'a light colour-scheme query'],
    [new RegExp(`color-scheme\\s*:\\s*${LIGHT}`), 'a light color-scheme'],
    [new RegExp(`content="${LIGHT}`), 'a light color-scheme meta'],
    [/\[data-theme/, 'a theme attribute selector'],
    [/data-theme\s*=/, 'a theme attribute'],
    [new RegExp(`--${LIGHT}-`), 'a light token'],
    [/setAttribute\(\s*['"]data-theme/, 'code that switches themes'],
    [/class="theme"/, 'a theme button'],
  ];

  it('reads real files', () => {
    for (const name of ['index.html', 'styles.css', 'site.js', 'search.js']) {
      assert.ok(files.includes(name), name);
    }
  });

  it('declares exactly one :root, and it is dark', () => {
    const css = STYLES.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.deepEqual(
      [...css.matchAll(/^:root\b[^{]*\{/gm)].map((m) => m[0].trim()),
      [':root {'],
    );
    assert.match(css, /:root\s*\{\s*color-scheme:\s*dark;/);
  });

  it('nothing anywhere can switch to a second theme', () => {
    const offenders = files.flatMap((name) => {
      const text = read(name);
      return FORBIDDEN.filter(([pattern]) => pattern.test(text)).map(([, what]) => `${name}: ${what}`);
    });
    assert.deepEqual(offenders, []);
  });
});

/** ⛔ Owner: never "free forever" — free today, and future versions may be sold. */
describe('the docs site: free today, never a promise', () => {
  it('no page and no English string says "free forever"', () => {
    for (const [name, text] of [...Object.entries(html), ['i18n/en.json', read('i18n', 'en.json')]]) {
      assert.doesNotMatch(text, /free[\s-]+forever|forever free/i, name);
    }
  });

  it('the home and features pages say it is free today and may be sold', () => {
    const notice = catalog('en')['notice.price'];
    assert.match(notice, /free today/);
    assert.match(notice, /may be sold/);
    for (const page of ['index.html', 'features.html']) {
      assert.match(html[page], /data-i18n="notice\.price"/, page);
    }
  });
});

describe('the docs site: 18 languages', () => {
  const english = markupEnglish();
  const catalogs = Object.fromEntries(
    readdirSync(join(DOCS, 'i18n'))
      .filter((f) => f.endsWith('.json'))
      .map((f) => f.replace(/\.json$/, ''))
      .map((code) => [code, catalog(code)]),
  );

  it('the picker offers exactly the 18, English first', () => {
    const picker = [...SITE_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(picker, CODES);
    assert.match(SITE_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
  });

  it('en.json is exactly the English on the pages', () => {
    for (const [key, value] of english) assert.equal(catalogs.en?.[key], value, key);
  });

  it('the 18 catalogs pass the locale rules: same keys, translated, no mojibake', () => {
    // A key is used when a page carries it, or `search.js` writes it itself.
    const used = new Set([
      ...english.keys(),
      ...Object.keys(catalogs.en ?? {}).filter((key) => SEARCH_JS.includes(`'${key}'`)),
    ]);
    assert.deepEqual(
      problems(catalogs, used, { preserved: INVARIANT, sameAsEnglish: SAME_AS_ENGLISH }),
      [],
    );
  });

  it('a string with markup keeps its tags and its code in every language', () => {
    const keys = htmlKeys();
    assert.ok(keys.size > 10);
    const wrong = [];
    for (const code of CODES.filter((c) => c !== 'en')) {
      for (const key of keys) {
        const text = catalogs[code]?.[key];
        if (typeof text !== 'string') continue; // the locale rules report it
        const [want, got] = [markupOf(catalogs.en[key]), markupOf(text)];
        if (JSON.stringify(want) !== JSON.stringify(got)) wrong.push(`${code} ${key}`);
      }
    }
    assert.deepEqual(wrong, []);
  });

  it('a string without markup is plain text in every language', () => {
    const keys = htmlKeys();
    const wrong = [];
    for (const [code, strings] of Object.entries(catalogs)) {
      for (const [key, text] of Object.entries(strings)) {
        if (!keys.has(key) && /<[a-z/]/i.test(text)) wrong.push(`${code} ${key}`);
      }
    }
    assert.deepEqual(wrong, []);
  });

  it('each language but English has the catalogue script site.js loads', () => {
    assert.ok(SITE_JS.includes("'i18n/' + code + '.js'"));
    for (const code of CODES.filter((c) => c !== 'en')) {
      assert.ok(existsSync(join(DOCS, 'i18n', `${code}.js`)), `i18n/${code}.js`);
    }
    assert.ok(!existsSync(join(DOCS, 'i18n', 'en.js')), 'English is the markup');
  });
});

/**
 * ⛔ One changelog section per released rung, newest first, and the whole
 * changelog in every language the site has.
 */
describe('the changelog', () => {
  const changelog = read('CHANGELOG.md');
  const headings = [...changelog.matchAll(/^## \[(\d+\.\d+\.\d+[^\]]*)\]/gm)].map((m) => `v${m[1]}`);
  const done = JSON.parse(read('ladder.json'))
    .rungs.filter((rung) => rung.state === 'done')
    .map((rung) => rung.version);

  it('has a section of its own for every rung the ladder calls done', () => {
    for (const version of done) assert.ok(headings.includes(version), `CHANGELOG.md has no ${version}`);
  });

  it('lists each version once, newest first', () => {
    assert.equal(new Set(headings).size, headings.length);
    const order = (v) =>
      v
        .slice(1)
        .split(/[.-]/)
        .map((n) => Number.parseInt(n, 10) || 0);
    const sorted = [...headings].sort((a, b) => {
      const [x, y] = [order(a), order(b)];
      for (let i = 0; i < 3; i += 1) if (x[i] !== y[i]) return y[i] - x[i];
      return 0;
    });
    assert.deepEqual(headings, sorted);
  });

  const CHANGELOG_I18N = join(DOCS, 'i18n', 'changelog');
  const blocks = JSON.parse(read('i18n', 'changelog', 'en.json'));

  it('keys every heading, paragraph and item on the page, and en.json is exactly those', () => {
    const body = changelogBody(html['changelog.html']);
    const unkeyed = [...body.matchAll(/<(h[2-6]|p|li)(\s[^>]*)?>/g)]
      .filter((m) => !/\sdata-i18n-html="/.test(m[2] ?? ''))
      .map((m) => m[0]);
    assert.deepEqual(unkeyed, []);
    const keys = new Set([...body.matchAll(/data-i18n-html="([^"]+)"/g)].map((m) => m[1]));
    assert.deepEqual([...keys].sort(), Object.keys(blocks).sort());
  });

  it('is translated whole in every language, keeping its code, link targets and bold', () => {
    const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
    const targets = (s) => [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
    const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
    // A block with nothing to translate — a version and a date — may stay as it is.
    const fixed = (s) => onlyInvariant(s.replace(/`[^`]+`/g, ' ').replace(/[*_]/g, ''), INVARIANT);
    for (const code of CODES.filter((c) => c !== 'en')) {
      const translated = JSON.parse(readFileSync(join(CHANGELOG_I18N, `${code}.json`), 'utf8'));
      assert.deepEqual(Object.keys(translated), Object.keys(blocks), `${code}: the keys of en.json, in its order`);
      for (const [key, english] of Object.entries(blocks)) {
        const text = translated[key];
        assert.equal(typeof text, 'string', `${code} ${key}`);
        assert.ok(text.trim() !== '' && (text !== english || fixed(english)), `${code} ${key} is translated`);
        assert.deepEqual(spans(text), spans(english), `${code} ${key}: code spans`);
        assert.deepEqual(targets(text), targets(english), `${code} ${key}: link targets`);
        assert.equal(bolds(text), bolds(english), `${code} ${key}: bold`);
      }
    }
  });

  it('is filled by site.js as HTML, and given back its English', () => {
    assert.ok(SITE_JS.includes("root.querySelectorAll('[data-i18n-html]')"));
    assert.match(SITE_JS, /strings === null \? englishMarkup :/);
    assert.match(SITE_JS, /\.innerHTML = markup;/);
  });
});
