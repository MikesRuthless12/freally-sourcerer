/**
 * ⛔ The docs site's gate. The site is built by the Freally site kit —
 * `docs/kit/`, copied whole and byte-identical from `Freally Bugs/site-kit/kit`
 * — from `docs/site.json`, `docs/src/*.html`, `docs/ladder.json`,
 * `docs/CHANGELOG.md` and the catalogs in `docs/i18n/`. Run with
 * `node --test` (this repository's root has no dependencies to install).
 *
 * `npm run site:check` (`node docs/kit/build.mjs --check`) already fails on a
 * kit that differs from its seal, on generated pages or catalogues that are out
 * of date, on a key a language lacks, on a broken link, on an inline script
 * and on anything loaded from another origin. This file holds the owner's
 * rules over what the kit built:
 *
 *  - every relative link and source resolves, and nothing is requested from a
 *    third party (no CDN, analytics, tracker or remote font);
 *  - every page wears the Sourcerer icon and the kit's shell: the four pages in
 *    the navigation and the 18-language picker;
 *  - dark only: one palette, no light scheme, no theme switch;
 *  - free today, never a promise: the kit's notice ("future versions may be
 *    sold") is on every page, and nothing says "free forever" except the
 *    notice's own "might not be free forever";
 *  - no downloads: the kit's "no downloads yet" is on the home page, and the
 *    ladder's pills say "Done" (links are `npm run site:no-downloads`'s);
 *  - reports come only from the app: no page links to a report page;
 *  - the Features page keeps its comparison with the commercial tools;
 *  - the 18 catalogs pass the locale rules (`scripts/lib/locales.mjs`: the
 *    same keys, actually translated, no mojibake), and a translated string
 *    keeps its markup and its code;
 *  - the changelog has a section per finished rung, newest first, keyed block
 *    by block and translated whole;
 *  - the footer names the version `Cargo.toml` builds.
 */

import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, it } from "node:test";

import { textOf } from "../docs/kit/markdown.mjs";
import { DOCS, walk, workspaceVersion } from "./lib/common.mjs";
import { CODES, onlyInvariant, problems } from "./lib/locales.mjs";

const PAGES = [
    "index.html",
    "features.html",
    "documentation.html",
    "changelog.html",
];
const read = (...parts) =>
    readFileSync(join(DOCS, ...parts), "utf8").replace(/\r\n/g, "\n");
const html = Object.fromEntries(PAGES.map((p) => [p, read(p)]));
const SITE = JSON.parse(read("site.json"));
const KIT_JS = read("kit", "kit.js");
const KIT_CSS = read("kit", "kit.css");

/** Words that are the same in every language on purpose: names and standards. */
const INVARIANT = [
    "Freally Sourcerer",
    "Freally",
    "Sourcerer",
    "Everything",
    "voidtools",
    "Windows",
    "macOS",
    "Linux",
    "NTFS",
    "FSEvents",
    "inotify",
    "fanotify",
    "LUFS",
    "PDF",
    "JSON",
    "NDJSON",
    "CSV",
    "YAML",
    "SQLite",
    "CI",
    "→",
];

/**
 * Strings that are correctly the same as English in one language, each with
 * its reason — per locale and per key, never a blanket word list, and the
 * locale rules fail when an excuse outlives the match it excuses.
 */
const SAME_AS_ENGLISH = {};

/** A comment in a stylesheet or a script may name what the file refuses to do. */
const uncommented = (source) =>
    source.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, "");

/**
 * Every site key the pages carry — `data-i18n`, `data-i18n-html`,
 * `data-i18n-attr` and `data-cycle` — without the kit's own (`kit.*`) and the
 * changelog's blocks (`changelog.*`), which have catalogs of their own.
 */
function siteKeys() {
    const keys = new Set();
    for (const source of Object.values(html)) {
        for (const m of source.matchAll(
            /\sdata-(?:i18n|i18n-html|cycle)="([^"]+)"/g,
        ))
            keys.add(m[1]);
        for (const m of source.matchAll(/\sdata-i18n-attr="([^"]+)"/g)) {
            for (const pair of m[1].split(","))
                keys.add(pair.split(":")[1].trim());
        }
    }
    return new Set(
        [...keys].filter(
            (key) => !key.startsWith("kit.") && !key.startsWith("changelog."),
        ),
    );
}

/** The site keys whose English carries markup: they are filled as HTML. */
function htmlKeys() {
    const keys = new Set();
    for (const source of Object.values(html)) {
        for (const m of source.matchAll(/\sdata-i18n-html="([^"]+)"/g)) {
            if (!m[1].startsWith("kit.") && !m[1].startsWith("changelog."))
                keys.add(m[1]);
        }
    }
    return keys;
}

/** The markup of an HTML string: its tags in order, and the text of each code and kbd. */
const markupOf = (s) => ({
    tags: [...s.matchAll(/<\/?([a-z]+)\b[^>]*>/g)]
        .map((m) => m[0].replace(/\s+/g, " "))
        .sort(),
    literal: [...s.matchAll(/<(code|kbd)>([\s\S]*?)<\/\1>/g)]
        .map((m) => m[0])
        .sort(),
});

const catalog = (code) => JSON.parse(read("i18n", `${code}.json`));

/** A generated catalogue script's strings (`window.FREALLY_I18N[code] = {…}`). */
function catalogueScript(code) {
    const source = read("i18n", `${code}.js`);
    const marker = `[${JSON.stringify(code)}] = `;
    const at = source.indexOf(marker);
    assert.ok(
        at > 0,
        `i18n/${code}.js does not fill window.FREALLY_I18N[${code}]`,
    );
    return JSON.parse(
        source
            .slice(at + marker.length)
            .trim()
            .replace(/;$/, ""),
    );
}

/** A PNG's width and height, from its header. */
function pngSize(path) {
    const bytes = readFileSync(path);
    assert.equal(bytes.toString("latin1", 1, 4), "PNG", `${path} is not a PNG`);
    return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
}

describe("the docs site: files and requests", () => {
    for (const page of PAGES) {
        it(`${page} links only files that exist`, () => {
            const local = [
                ...html[page].matchAll(/\b(?:href|src|poster)="([^"]+)"/g),
            ]
                .map((m) => m[1])
                .filter((url) => !/^[a-z]+:|^\/\/|^#/i.test(url))
                .map((url) => url.replace(/[?#].*$/, ""));
            assert.ok(local.length > 3);
            for (const url of local)
                assert.ok(existsSync(join(DOCS, url)), url);
        });

        it(`${page} loads nothing from a third party`, () => {
            const loads = [
                ...html[page].matchAll(
                    /<(?:script|img|video|audio|source|iframe|link|embed|object)\b[^>]*>/g,
                ),
            ].map((m) => m[0]);
            const remote = loads.filter((tag) =>
                /\b(?:src|href|poster|data)="(?:[a-z]+:)?\/\//i.test(tag),
            );
            assert.deepEqual(remote, []);
        });

        it(`${page} is the kit's page, wearing the Sourcerer icon`, () => {
            assert.match(
                html[page],
                /<html lang="en" dir="ltr" class="no-js" data-page="[a-z]+" data-product="sourcerer"[\s>]/,
            );
            // The browser itself refuses anything from another origin, and any inline script.
            assert.match(
                html[page],
                /<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self';[^"]*" \/>/,
            );
            assert.match(
                html[page],
                /<link rel="stylesheet" href="kit\/kit\.css" \/>/,
            );
            assert.match(html[page], /<script src="kit\/kit\.js"><\/script>/);
            assert.match(
                html[page],
                /<img src="sourcerer-icon\.png" alt="" width="28" height="28" \/>/,
            );
            const nav =
                /<nav class="site-nav"[\s\S]*?<\/nav>/.exec(html[page])?.[0] ??
                "";
            const links = [...nav.matchAll(/href="([^"]+)"/g)].map((m) => m[1]);
            assert.deepEqual(links, [
                "index.html",
                "features.html",
                "documentation.html",
                "changelog.html",
            ]);
            assert.match(html[page], /<select class="locale"/);
            assert.match(
                html[page],
                /<meta name="color-scheme" content="dark" \/>/,
            );
            assert.match(
                html[page],
                /<meta name="theme-color" content="#090c09" \/>/,
            );
        });

        // ⛔ Owner: bug reports come only from the app, never from a link on the site.
        it(`${page} links no report page, and its footer offers none`, () => {
            assert.doesNotMatch(html[page], /<a\b[^>]*\shref="[^"]*report/i);
            const footer =
                /<footer[\s\S]*?<\/footer>/.exec(html[page])?.[0] ?? "";
            assert.ok(footer.length > 0);
            assert.doesNotMatch(footer, /report/i);
        });
    }

    it("the home page shows the icon in its hero, and the icon is at least 96px", () => {
        assert.match(
            html["index.html"],
            /<div class="hero__core"><img src="sourcerer-icon\.png" alt="" width="200" height="200" \/>/,
        );
        assert.equal(SITE.icon, "sourcerer-icon.png");
        const [width, height] = pngSize(join(DOCS, SITE.icon));
        assert.equal(width, height, "the icon is square");
        assert.ok(width >= 96, `the icon is ${width}px`);
    });

    it("carries the new icon set, and none of the old ones", () => {
        for (const name of [
            "favicon.ico",
            "favicon-32.png",
            "favicon-48.png",
            "favicon-96.png",
            "favicon-192.png",
            "apple-touch-icon.png",
            "sourcerer-icon.png",
        ]) {
            assert.ok(existsSync(join(DOCS, name)), name);
        }
        for (const old of [
            "icon.png",
            "freally_app_icon.png",
            "freally_app_icon.original.png",
        ]) {
            assert.ok(!existsSync(join(DOCS, old)), old);
        }
    });

    it("nothing of the old site's own machinery is left beside the kit", () => {
        for (const old of ["styles.css", "site.js", "search.js"]) {
            assert.ok(!existsSync(join(DOCS, old)), old);
        }
    });

    it("the kit's script builds no absolute URL to load and talks to no server", () => {
        const code = uncommented(KIT_JS);
        assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i);
        assert.doesNotMatch(
            code,
            /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket|EventSource/,
        );
    });

    it("the kit's stylesheet imports nothing, and its fonts are this site's own files", () => {
        // An inline SVG (`url("data:…")`) is part of the sheet, not a request.
        const css = uncommented(KIT_CSS).replace(
            /url\(\s*(['"])data:[\s\S]*?\1\s*\)/g,
            "",
        );
        assert.doesNotMatch(css, /@import/);
        const urls = [...css.matchAll(/url\(\s*['"]?([^'")]+)['"]?\s*\)/g)].map(
            (m) => m[1],
        );
        assert.ok(urls.length > 0);
        for (const url of urls) {
            assert.doesNotMatch(url, /^(?:[a-z]+:)?\/\/|^data:/i, url);
            assert.ok(existsSync(join(DOCS, "kit", url)), url);
        }
    });

    it("is published as-is (no Jekyll)", () => {
        assert.ok(existsSync(join(DOCS, ".nojekyll")));
    });

    it("uses the family's ground and lime (the apps' #090c09 and #79d920)", () => {
        const root = /^:root \{[\s\S]*?^\}/m.exec(KIT_CSS)?.[0] ?? "";
        assert.match(root, /--bg-base:\s*#090c09;/);
        assert.match(root, /--accent:\s*#79d920;/);
        assert.match(root, /--accent-bright:\s*#8cf523;/);
    });
});

/**
 * ⛔ DARK ONLY (owner): one palette, `color-scheme: dark`, and nothing on the
 * site that could make a second theme — Freally Flipcopy's
 * `theme.dark-only.test.ts` patterns, held over every page, stylesheet and
 * script the site publishes, the kit's included.
 */
describe("the docs site: dark only", () => {
    const files = [
        ...walk(DOCS, { ext: new Set([".html", ".css", ".js", ".mjs"]) }),
    ]
        .filter((path) => !relative(DOCS, path).split(/[\\/]/).includes("src"))
        .map((path) => relative(DOCS, path).split("\\").join("/"));
    /** Built from pieces so this file's own text is not a match. */
    const LIGHT = ["li", "ght"].join("");
    const FORBIDDEN = [
        [
            new RegExp(`prefers-color-scheme\\s*:\\s*${LIGHT}`),
            "a light colour-scheme query",
        ],
        [new RegExp(`color-scheme\\s*:\\s*${LIGHT}`), "a light color-scheme"],
        [new RegExp(`content="${LIGHT}`), "a light color-scheme meta"],
        [/\[data-theme/, "a theme attribute selector"],
        [/data-theme\s*=/, "a theme attribute"],
        [new RegExp(`--${LIGHT}-`), "a light token"],
        [/setAttribute\(\s*['"]data-theme/, "code that switches themes"],
        [/class="theme"/, "a theme button"],
    ];

    it("reads real files", () => {
        for (const name of [
            "index.html",
            "kit/kit.css",
            "kit/kit.js",
            "search-index.js",
            "i18n/de.js",
        ]) {
            assert.ok(files.includes(name), name);
        }
    });

    it("declares exactly one :root, and it is dark", () => {
        const css = uncommented(KIT_CSS);
        assert.deepEqual(
            [...css.matchAll(/^:root\b[^{]*\{/gm)].map((m) => m[0].trim()),
            [":root {"],
        );
        assert.match(css, /:root\s*\{\s*color-scheme:\s*dark;/);
    });

    it("nothing anywhere can switch to a second theme", () => {
        const offenders = files.flatMap((name) => {
            const text = /\.(css|js|mjs)$/.test(name)
                ? uncommented(read(name))
                : read(name);
            return FORBIDDEN.filter(([pattern]) => pattern.test(text)).map(
                ([, what]) => `${name}: ${what}`,
            );
        });
        assert.deepEqual(offenders, []);
    });
});

/** ⛔ Owner: never "free forever" — free today, and future versions may be sold. */
describe("the docs site: free today, never a promise", () => {
    const KIT_EN = JSON.parse(read("kit", "i18n", "en.json"));
    /** The kit's notice says it *might not* be free forever; that is the one allowed use. */
    // ⛔ Owner, 2026-11-30: free, forever, never "free today" or "may be sold" (this test said the
    // opposite until 2026-12-04); free software under the GNU AGPL since 2026-12-04.
    it("no page and no English string says it is free only today, proprietary, or its source private", () => {
        for (const [name, text] of [
            ...Object.entries(html),
            ["i18n/en.json", read("i18n", "en.json")],
            ["site.json", read("site.json")],
        ]) {
            assert.doesNotMatch(
                text,
                /free today|free to use today|may be sold|might not be free|all rights reserved|proprietary|source code is private/i,
                name,
            );
        }
    });

    it("every page says it is free, forever, and free software under the GNU AGPL", () => {
        assert.match(KIT_EN["kit.price"], /free, forever/);
        for (const page of PAGES) {
            assert.match(
                html[page],
                /<p class="fineprint" data-i18n="kit\.price">Freally Sourcerer is free, forever: no paid tiers, no ads, nothing to buy\.<\/p>/,
                page,
            );
            assert.match(
                html[page],
                /Free software under the GNU AGPL, version 3\. © Mike Weaver\. Free to use, forever\./,
                page,
            );
        }
    });
});

/** ⛔ Owner: no downloads before 1.0.0, and the road to it says "Done". */
describe("the docs site: no downloads, and the ladder says Done", () => {
    const ladder = JSON.parse(read("ladder.json"));

    it("the home page says there are no downloads yet", () => {
        // The kit's line since 26c6a5b444bc (the owner, 2026-12-04): no claim about the source.
        assert.match(
            html["index.html"],
            /<strong data-i18n="kit\.noDownloads">There are no downloads yet\.<\/strong>/,
        );
    });

    it('every finished rung wears a "Done" pill, and every rung is on the page', () => {
        const rungs = [
            ...html["index.html"].matchAll(
                /<li class="rung rung--(\w+)[^"]*"><code class="rung__ver">([^<]+)<\/code><span class="state state-\1" data-i18n="kit\.ladder\.\1">([^<]+)<\/span>/g,
            ),
        ];
        assert.deepEqual(
            rungs.map((m) => [m[2], m[1]]),
            ladder.rungs.map((rung) => [rung.version, rung.state]),
        );
        const done = rungs.filter((m) => m[1] === "done");
        assert.ok(done.length > 0);
        for (const m of done) assert.equal(m[3], "Done", m[2]);
    });
});

describe("the docs site: the Features page compares", () => {
    const page = html["features.html"];

    it("keeps the comparison with the commercial tools, with its legend", () => {
        const table =
            /<table class="compare" id="compare-table">[\s\S]*?<\/table>/.exec(
                page,
            )?.[0] ?? "";
        assert.ok(table.length > 0);
        const columns = [
            ...table.matchAll(/<th scope="col"[^>]*>([\s\S]*?)<\/th>/g),
        ].map((m) => textOf(m[1]));
        assert.equal(columns[1], "Freally Sourcerer 1.0");
        assert.ok(columns.length >= 8, `${columns.length} columns`);
        assert.ok([...table.matchAll(/<tr>/g)].length >= 10);
        for (const state of ["yes", "part", "no", "unknown"])
            assert.match(
                page,
                new RegExp(`<span class="mark mark--${state}"></span>`),
            );
    });

    it("draws its marks, never with tick or cross characters", () => {
        assert.doesNotMatch(page, /[✓✔✗✘◐]/u);
    });
});

describe("the docs site: 18 languages", () => {
    const used = siteKeys();
    const catalogs = Object.fromEntries(
        readdirSync(join(DOCS, "i18n"))
            .filter((f) => f.endsWith(".json"))
            .map((f) => f.replace(/\.json$/, ""))
            .map((code) => [code, catalog(code)]),
    );

    it("the picker offers exactly the 18, English first, Arabic right to left", () => {
        const picker = [...KIT_JS.matchAll(/\{ code: '([\w-]+)'/g)].map(
            (m) => m[1],
        );
        assert.deepEqual(picker, CODES);
        assert.match(KIT_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
    });

    it("en.json holds exactly the keys the pages carry", () => {
        assert.deepEqual(
            Object.keys(catalogs.en ?? {}).sort(),
            [...used].sort(),
        );
    });

    it("the 18 catalogs pass the locale rules: same keys, translated, no mojibake", () => {
        assert.deepEqual(
            problems(catalogs, used, {
                preserved: INVARIANT,
                sameAsEnglish: SAME_AS_ENGLISH,
            }),
            [],
        );
    });

    it("a string with markup keeps its tags and its code in every language", () => {
        const keys = htmlKeys();
        assert.ok(keys.size > 10);
        const wrong = [];
        for (const code of CODES.filter((c) => c !== "en")) {
            for (const key of keys) {
                const text = catalogs[code]?.[key];
                if (typeof text !== "string") continue; // the locale rules report it
                const [want, got] = [
                    markupOf(catalogs.en[key]),
                    markupOf(text),
                ];
                if (JSON.stringify(want) !== JSON.stringify(got))
                    wrong.push(`${code} ${key}`);
            }
        }
        assert.deepEqual(wrong, []);
    });

    it("a string without markup is plain text in every language", () => {
        const keys = htmlKeys();
        const wrong = [];
        for (const [code, strings] of Object.entries(catalogs)) {
            for (const [key, text] of Object.entries(strings)) {
                if (!keys.has(key) && /<[a-z/]/i.test(text))
                    wrong.push(`${code} ${key}`);
            }
        }
        assert.deepEqual(wrong, []);
    });

    it("each language but English has the catalogue script the kit loads, holding the whole site", () => {
        assert.ok(KIT_JS.includes("'i18n/' + code + '.js'"));
        const blocks = Object.keys(
            JSON.parse(read("i18n", "changelog", "en.json")),
        );
        for (const code of CODES.filter((c) => c !== "en")) {
            const strings = catalogueScript(code);
            const missing = [
                ...used,
                ...blocks,
                "kit.ladder.done",
                "kit.price",
                "kit.noDownloads",
            ].filter(
                (key) =>
                    typeof strings[key] !== "string" ||
                    strings[key].trim() === "",
            );
            assert.deepEqual(missing, [], `i18n/${code}.js`);
        }
        assert.ok(
            !existsSync(join(DOCS, "i18n", "en.js")),
            "English is the markup",
        );
    });
});

/**
 * ⛔ One changelog section per released rung, newest first, and the whole
 * changelog in every language the site has.
 */
describe("the changelog", () => {
    const changelog = read("CHANGELOG.md");
    const headings = [
        ...changelog.matchAll(/^## \[(\d+\.\d+\.\d+[^\]]*)\]/gm),
    ].map((m) => `v${m[1]}`);
    const done = JSON.parse(read("ladder.json"))
        .rungs.filter((rung) => rung.state === "done")
        .map((rung) => rung.version);

    it("is the page site.json names", () => {
        assert.equal(SITE.changelog, "CHANGELOG.md");
        assert.ok(SITE.pages.includes("changelog"));
    });

    it("has a section of its own for every rung the ladder calls done", () => {
        for (const version of done)
            assert.ok(
                headings.includes(version),
                `CHANGELOG.md has no ${version}`,
            );
    });

    it("lists each version once, newest first", () => {
        assert.equal(new Set(headings).size, headings.length);
        const order = (v) =>
            v
                .slice(1)
                .split(/[.-]/)
                .map((n) => Number.parseInt(n, 10) || 0);
        const sorted = [...headings].sort((a, b) => {
            const [x, y] = [order(a), order(b)];
            for (let i = 0; i < 3; i += 1)
                if (x[i] !== y[i]) return y[i] - x[i];
            return 0;
        });
        assert.deepEqual(headings, sorted);
    });

    const blocks = JSON.parse(read("i18n", "changelog", "en.json"));

    it("keys every heading, paragraph and item on the page, and en.json is exactly those", () => {
        const page = html["changelog.html"];
        const body = page.slice(
            page.indexOf('<div class="releases">'),
            page.indexOf("</main>"),
        );
        assert.ok(body.length > 1000);
        const unkeyed = [...body.matchAll(/<(h[2-6]|p|li)(\s[^>]*)?>/g)]
            .filter((m) => !/\sdata-i18n-html="/.test(m[2] ?? ""))
            .map((m) => m[0]);
        assert.deepEqual(unkeyed, []);
        const keys = new Set(
            [...body.matchAll(/data-i18n-html="([^"]+)"/g)].map((m) => m[1]),
        );
        assert.deepEqual([...keys].sort(), Object.keys(blocks).sort());
    });

    it("is translated whole in every language, keeping its code, link targets and bold", () => {
        const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
        const targets = (s) =>
            [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
        const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
        // A block with nothing to translate — a version and a date — may stay as it is.
        const fixed = (s) =>
            onlyInvariant(
                s.replace(/`[^`]+`/g, " ").replace(/[*_]/g, ""),
                INVARIANT,
            );
        for (const code of CODES.filter((c) => c !== "en")) {
            const translated = JSON.parse(
                read("i18n", "changelog", `${code}.json`),
            );
            assert.deepEqual(
                Object.keys(translated),
                Object.keys(blocks),
                `${code}: the keys of en.json, in its order`,
            );
            for (const [key, english] of Object.entries(blocks)) {
                const text = translated[key];
                assert.equal(typeof text, "string", `${code} ${key}`);
                assert.ok(
                    text.trim() !== "" && (text !== english || fixed(english)),
                    `${code} ${key} is translated`,
                );
                assert.deepEqual(
                    spans(text),
                    spans(english),
                    `${code} ${key}: code spans`,
                );
                assert.deepEqual(
                    targets(text),
                    targets(english),
                    `${code} ${key}: link targets`,
                );
                assert.equal(
                    bolds(text),
                    bolds(english),
                    `${code} ${key}: bold`,
                );
            }
        }
    });

    it("is filled by the kit as HTML, and given back its English", () => {
        assert.ok(KIT_JS.includes("querySelectorAll('[data-i18n-html]')"));
        assert.match(KIT_JS, /strings === null \? englishMarkup :/);
        assert.match(KIT_JS, /\.innerHTML = markup;/);
    });
});

describe("the docs site: the version it names", () => {
    it("is the version Cargo.toml builds, in site.json and in every page's footer", () => {
        const version = `v${workspaceVersion()}`;
        assert.equal(SITE.version, version, 'docs/site.json "version"');
        const shown = new RegExp(
            `<span class="status" data-i18n="kit\\.status\\.devVersion">In development · ${version.replace(/\./g, "\\.")}</span>`,
        );
        for (const page of PAGES) assert.match(html[page], shown, page);
    });
});
