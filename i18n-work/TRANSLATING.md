# Translating Freally Sourcerer's docs site — brief for one language

You are translating part of the public website of **Freally Sourcerer** (a
desktop app: cross-platform instant file search — filename, content, audio,
property and similarity lenses over a journal-fed index; "the next Everything"
for Windows, macOS and Linux). The site speaks 18 languages. You do **one**
language, named in your task as `<code>` (e.g. `de`, `pt-BR`, `zh-CN`).

This branch is a work branch. Do not change anything except the output files
named below.

## Job 1 — the changelog

- **Input:** `docs/i18n/changelog/en.json` — 480 blocks, `key → English
  Markdown`, in page order. Each value is one heading, paragraph or list item
  of `docs/CHANGELOG.md`.
- **Output:** `docs/i18n/changelog/<code>.json` — the same keys, in the same
  order, each value that block translated into your language.

### How to work

1. `node i18n-work/split.mjs` writes `i18n-work/in/part-01.json` …
   `part-24.json` (about 8,000 characters of English each).
2. For each part, read it and write its translation as
   `i18n-work/out/<code>/part-NN.json` (same keys, translated values; valid
   JSON, UTF-8 — escape `"` as `\"` inside values). Do every part; do not skip
   or summarise any block, however long or technical.
3. `node i18n-work/merge.mjs <code>` writes `docs/i18n/changelog/<code>.json`.
4. `node i18n-work/validate.mjs <code>` must end with `OK`. Fix every ERROR.
   Every WARNING (a value identical to English) must be a block that genuinely
   cannot be translated — otherwise translate it.

### Rules

- **A real, natural translation** that a native reader would write for
  software release notes — complete sentences, same meaning, nothing added,
  nothing left out, nothing summarised. Not word-for-word calques.
- **Keep the Markdown exactly:** every `` `code span` `` byte-for-byte (never
  translate or change anything inside backticks), the same number of `**`
  (translate the words between them), `*italic*` markers, and every link's
  target `[text](url)` (translate only the text). One value stays one line:
  no added line breaks, headings, lists or tables.
- **Leave as they are:** product and project names (Freally, Freally
  Sourcerer, Everything, voidtools, Listary, Tantivy, Tauri, Svelte, SQLite,
  GitHub, Windows, macOS, Linux, NTFS, FSEvents, inotify, fanotify, …),
  identifiers (`SRC-M17`, `TASK-098`, `CRH7`, PRD §8.28 …), version numbers,
  file names and paths, command names, units and numbers.
- **Translate** the words in tags such as **[all platforms]**, **[Windows-only]**,
  **[docs]** (e.g. German **[alle Plattformen]**, **[nur Windows]**), and
  headings such as *Added / Changed / Fixed / Security / Removed /
  Documentation / Known gaps*.
- **Version headings:** keep `[0.23.2]` as it is, translate the title after it,
  and write the date the way your language writes dates
  (`[0.20.1] — 2026-07-10` → German `[0.20.1] — 10. Juli 2026`, Japanese
  `[0.20.1] — 2026年7月10日`). `[Unreleased]` keeps its brackets with the word
  translated (`[Unveröffentlicht]`).
- **App vocabulary:** when a block names something in the app's interface (a
  menu, a menu item, a Settings panel, a button), use the app's own
  translation from `locales/<code>/freally.ftl`, so the site and the app agree.
- **Register:** address the reader the way `locales/<code>/freally.ftl` does.
- Arabic is right to left; write it naturally and leave code spans as they are.

### Deliver

- `git add docs/i18n/changelog/<code>.json` — **only that file** (never
  `i18n-work/out` or anything else) — commit with the message
  `i18n(<code>): the docs site's changelog`, and push the branch to
  `site-i18n-<code>` on origin (`git push origin HEAD:site-i18n-<code>`; retry
  on a network error).
- Reply with: the commit SHA, the validator's last line, and every WARNING it
  printed with the reason that block stays English.

## Job 2 — the pages (sent to you later, as a second message)

- First get the inputs: `git fetch origin site-i18n-input && git checkout
  FETCH_HEAD -- docs/i18n/en.json docs/i18n/<code>.json i18n-work/` (your
  committed changelog stays as it is).
- **Input:** `docs/i18n/en.json` — 455 strings, `key → English plain text`, for
  the Home, Features, Documentation and Changelog pages, in page order.
- **Seed:** `docs/i18n/<code>.json` already holds about 117 of them: the
  shortcut table's menu labels (`docs.keys.*`, copied from the app's own
  `locales/<code>/freally.ftl`, so they match the app exactly) and strings the
  family's other sites already publish. **Keep those as they are**, and add a
  translation for every key still missing.
- **Output:** `docs/i18n/<code>.json` — every key of `en.json` (order does not
  matter), each translated.
- **Rules:** as for the changelog, but these are plain text — no Markdown, no
  HTML. Keep exactly as written: product names (Freally Sourcerer, Everything,
  voidtools, Listary, FileLocator Pro, X1 Search, Alfred, Raycast, Spotlight,
  Gety …), modifiers and query examples (`size:>50mb`, `lufs:<-14`, `dm:`,
  `ext:c;cpp;h`, `name^:`, `regex:^report-\d+`, `wenjian`, `foo-bar` …), file
  and folder names (`portable.flag`, `Data`, `node_modules`, `.efu`, `.m3u8` …),
  command-line text (`freally search`, `--json`, `-0`, `xargs -0` …),
  placeholders such as `{path}`, `{n:03}`, `$1`, keyboard shortcuts
  (`Ctrl+Shift+F`, `⌘+Enter`, `F3`), prices and numbers. Name app menus,
  menu items and Settings panels exactly as `locales/<code>/freally.ftl` does
  (e.g. Tools → Index maintenance → Index Health…, Settings → Indexes →
  Exclude). Quotation marks inside a string are fine (escape them in JSON).
- `node i18n-work/validate.mjs <code>` must end with `OK`; it now checks both
  files. Commit `docs/i18n/<code>.json` alone, with the message
  `i18n(<code>): the docs site's pages`, on top of Job 1, and push to the same
  branch (`git push origin HEAD:site-i18n-<code>`).
- Reply with the commit SHA, the validator's last line and every WARNING with
  its reason.
