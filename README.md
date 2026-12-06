# Freally Sourcerer

> **One search. Every source. Every OS.**
>
> One search bar that conjures any file from any source on any OS — instant filename, full-text, audio attributes, and fuzzy-name matches, all from the same realtime journal-fed index.

[![license](https://img.shields.io/badge/license-AGPL--3.0--only-79d920)](LICENSE.md)
[![version](https://img.shields.io/badge/version-0.33.0-79d920)](#status)
[![platforms](https://img.shields.io/badge/platforms-Win%20%7C%20macOS%20%7C%20Linux-success)](#)
[![rust](https://img.shields.io/badge/rust-2024%20edition-orange)](https://www.rust-lang.org)

---

**Freally Sourcerer is the next *Everything*** — but for Windows, macOS, *and* Linux, with full-text content search, audio-attribute search, file properties and fuzzy-name matching all riding on the same realtime journal-fed index. It's what voidtools' *Everything* would be if it had been written for the world that exists today.

**Free, forever, and dual-licensed:** AGPL-3.0-only, with a closed-source commercial licence on request (freallyproducts@gmail.com). There are no downloads: build it from source on your own machine ([Building from source](#building-from-source)). Where it stands, version by version: [the road to 1.0](https://freallyproducts.com/freally-sourcerer/).

---

## What Freally Sourcerer does

Every operating system ships a search box, and they're all variously broken. Spotlight indexes content but not technical attributes. Windows Search is slow and uneven. Linux ships nothing in particular. *Everything* (voidtools) solved instant filename search on Windows fifteen years ago and has remained Windows-locked ever since.

Freally Sourcerer is the cross-platform answer. A single Rust core subscribes to the OS filesystem journal — **NTFS USN on Windows, FSEvents on macOS, inotify+fanotify on Linux** — and maintains a unified on-disk index. Five query lenses read from the same index:

1. **Filename lens** — instant filename / glob / regex search on multi-million-file disks. Sub-16 ms results.
2. **Content lens** — full-text search across documents, code, archives (peeks inside without extracting), JSON / CSV / YAML. *Built; not yet connected to the search bar (on the road to 1.0).*
3. **Audio lens** — query by length, LUFS, codec, sample rate, channels, silence ratio, peak alignment. The first general-purpose audio-attribute searcher.
4. **Property lens** — query what the file's own header says: `width:>1920`, `camera-model:R5`, `author:lovelace`, `binary-type:arm64`, `broken-link:`. Eighty-three properties, music tags and sample-pack chunks among them, read lazily and cached until the file changes.
5. **Similarity lens** — find names close to what you typed, by the letter pairs they share. *"I named it something like…"* actually works: a one-word search lists them under *You might mean*, each with how alike it is, `similar:` asks for them directly, and a search that finds nothing offers the closest real name.

You type, and Freally Sourcerer streams matches from every lens in parallel: today the file-name, audio, property and similarity lenses, and the content lens once it is connected.

### The magic moment

*As version 1.0 shows it, every lens connected.* Open Freally Sourcerer on a fresh install. It crawls in the background. A few minutes later, the index is hot. You type **one character** in the search bar — and within 16 ms the result panel fills with filename matches, content snippets from PDFs and code, audio files matching by attribute, and fuzzy-name suggestions for things you might have meant.

A second character narrows it instantly. *That* is the moment.

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Freally Sourcerer                                             ⚙  ⤴    │
├──────────────────────────────────────────────────────────────────────────┤
│ 🔍  proj_                                                                │
├──────────────────────────────────────────────────────────────────────────┤
│  📄  FILES (2,471)                          ⏱ 14 ms                     │
│  ─ /Documents/projects/                                                  │
│  ─ /Documents/projects/freally/README.md                               │
│  ─ /Documents/notes/projects-launch-plan.md                              │
│  …                                                                       │
│                                                                          │
│  📝  CONTENT (38)                           ⏱ 22 ms                     │
│  ─ /notes/2026-05-06-brainstorm.md          "…the project lead…"         │
│  ─ /Inbox/exports/freally-roadmap.pdf     "…project pricing model…"    │
│  …                                                                       │
│                                                                          │
│  🎵  AUDIO (3)                              ⏱ 8 ms                      │
│  ─ /Music/sessions/project-theme.flac       44.1 kHz · −16 LUFS · 2:14  │
│  …                                                                       │
│                                                                          │
│  ✨  YOU MIGHT MEAN (4)                     ⏱ 11 ms                     │
│  ─ "Project-AppIdeas-Brainstorm.md"         similarity 0.91             │
│  …                                                                       │
└──────────────────────────────────────────────────────────────────────────┘
```

---

## Why "the next *Everything*"

*Everything* by voidtools is a cult-favorite Windows utility for instant filename search. Mac and Linux users have envied it for fifteen years. Multiple half-attempts have shipped — `mdfind`, `fsearch`, `recoll`, Albert — and none has captured both the speed *and* the cross-platform reach. Freally Sourcerer's framing is direct: **the next *Everything*, but cross-platform, and with content / audio / fuzzy lenses on top.**

The "Sourcerer" name plays on three threads simultaneously:

- **Sorcerer** — wizardry, summoning. You wave a wand (your keyboard) and files appear.
- **Source** — *source* of data. Sourcerer fans out across every source on disk.
- **Source code** — directly relevant to the developer audience that loves *Everything*.

---

## Feature parity with *Everything* — and then some

The aim is **every** feature voidtools' *Everything* offers, on **all three** operating systems, plus the lenses *Everything* lacks. Each row says what ships today; a row marked *planned* is on the road to 1.0, not in the app yet.

### Filename search parity (matches *Everything* 1:1)

| Capability | *Everything* (Win) | **Freally Sourcerer (Win + macOS + Linux)** |
|---|---|---|
| Real-time journal-fed index | ✅ NTFS USN | ✅ NTFS USN + macOS FSEvents + Linux inotify+fanotify |
| Sub-second results on multi-million-file disks | ✅ | ✅ — the target is 16 ms; [measured below](#search-performance), including where it is missed |
| Literal substring match | ✅ | ✅ |
| Wildcard (`*`, `?`) | ✅ | ✅ |
| Regex | ✅ | ✅ (Rust `regex` crate, PCRE-style flavor) |
| Boolean: `AND`, `OR`, `NOT`, `!` prefix | ✅ | ✅ |
| Search modifiers: `size:`, `date:`, `ext:`, `attrib:`, `content:`, `path:`, `parent:`, `child:`, … | ✅ | ✅ — superset (adds `lufs:`, `codec:`, `length:`, `similar:`) |
| Match case / whole-word / path / diacritics toggles | ✅ | ✅ |
| Sort by name / path / size / date / type / extension | ✅ | ✅ |
| Multi-column results | ✅ | ✅ |
| Bookmarks / saved searches | ✅ | ✅ |
| Quick filters (audio / video / image / document / executable / archive) | ✅ | ✅ — superset (custom filter authoring) |
| File operations: open / reveal / copy path / properties / delete | ✅ | ✅ — OS-native on each platform |
| Drag-and-drop from results | ✅ | ✅ |
| Result preview pane | ✅ (Win) | ✅ (cross-platform; uses native preview APIs) |
| Optional thumbnails | ✅ | ✅ |
| Global hotkey | ✅ | ✅ — per-OS configurable |
| Tray / menu-bar icon | ✅ | ✅ — Windows' notification area, macOS's menu bar, and Linux desktops that show indicators |
| Run history (sort by Run Count, Date Run) | ✅ | ✅ — counted when you open a result from the app; never in Privacy Mode |
| Multiple languages | ✅ (~40) | ✅ — 18 ship (see [Languages](#languages)) |
| Highlighting in results | ✅ | ✅ |
| Service mode (background daemon) | ✅ (Win Service) | ✅ — Win Service / launchd agent / systemd user unit |
| HTTP server for browser search | ✅ | Not built: there is no web page to search from; another PC's Sourcerer, or `curl`, asks the HTTPS API (v0.33.0) |
| ETP/FTP server for remote search | ✅ | ✅ v0.33.0: an HTTPS API with a token, off by default, answering only your home network (Options › Search From Another PC; Tools › Connect to Another Sourcerer…) |
| CLI | ✅ (`es.exe`) | ✅ — `freally` CLI on every OS, and `freally tui` in a terminal |
| URL protocol handler (`everything://`) | ✅ | ✅ — `freally://` |
| Database file format | ✅ | ✅ — its own index, on your own disk |
| Volume / path / extension excludes | ✅ | ✅ |
| Network folder indexing | ✅ (limited) | ✅ v0.33.0: rescanned on a schedule (every 30 minutes unless you change it), since a share has no change journal to watch |

### Freally Sourcerer's additions (the *"and then some"*)

| Lens | Capability |
|---|---|
| **Content** | Full-text search across documents (PDF, Office, txt, md), code, archive contents (peeks inside without extraction), structured data (JSON, CSV, YAML). *Built; not yet connected to the search bar.* |
| **Audio** | Search audio files by length, sample rate, codec, channels, average LUFS, peak amplitude, silence ratio, dynamic range — the first general-purpose audio-attribute searcher. |
| **Properties** | Search what a file's own header says: image dimensions and EXIF, video codec and duration, document author and page count, binary architecture and signature, installer version, shortcut target, archive entry count, font scripts, mail headers, SQLite schema, music tags, sample-pack loops and tempo. Eighty-three properties, read lazily on the first query that asks and cached until the file changes. |
| **Similarity** | Find names close to what you typed, by the letter pairs they share. *"I named it something like…"* actually works: *You might mean* lists them for a one-word search, and `similar:` asks for them directly. |
| **Cross-platform** | Feature parity — Win, macOS, Linux. Same query DSL, same UI, same on-disk index format. |
| **Privacy** | No telemetry, no AI services, no account. The index never leaves the machine; on its own the app goes online only to ask whether there is a newer version, and that can be switched off. |
| **Light + dark themes** | System (default) / Light / Dark, live-switching, both pre-built into the token set. |
| **Full settings dialog** | Modeled on *Everything*'s Options panel — left-tree nav, right detail pane, OK / Cancel / Apply — with cross-OS volume detection (NTFS / ReFS / APFS / HFS+ / ext4 / Btrfs / ZFS / XFS / F2FS), per-volume journal settings, lens controls, network panel, theme picker. |

The combination is the moat. *Everything* solves filename search for one OS. Freally Sourcerer solves filename + content + audio + properties + fuzzy across three.

---

## Brand mark — the icon

A magnifying glass in **Freally green** (`#79d920`, the family's one accent) on a near-black rounded square, a white reflection arc on its lens. The masters are `images/freally-main.png` and `.jpg`; every size the app and its installers carry (`.ico` on Windows, `.icns` on macOS, the hicolor PNG set on Linux) is cut from them.

---

## Architecture in one breath

```
┌─ OS Journal Subscribers ─┐    ┌─ Freally Core (Rust, OS-agnostic) ─────┐
│  Windows: NTFS USN       │    │  Event normalizer                        │
│  macOS:   FSEvents       │ ─▶ │  Indexer (Tantivy + custom name index)   │ ─▶  IPC / HTTPS / CLI / Tauri UI
│  Linux:   inotify/fanot. │    │  Extractor pipeline · Query engine       │
└──────────────────────────┘    └──────────────────────────────────────────┘
```

A single `freally-indexd` daemon owns the on-disk index, subscribes to the OS journal, and runs the extractor pipeline. The Tauri 2 + Svelte 5 UI and the `freally` CLI are thin clients over the same query engine, and so will be the HTTPS API server (planned, off by default). The installer carries all three programs.

The full crate boundary map lives in `docs/ARCHITECTURE.md`, which is not
tracked in this repository.

---

## Status

The current release is **v0.33.0** (5 December 2026), built and tagged: your home network. Another of your PCs can search this one when you turn the server on (HTTPS, a token you copy, private addresses only), Tools › Connect to Another Sourcerer… searches another, network folders are rescanned on a schedule, drives' catalogues can be renamed and forgotten, and Run in background keeps Sourcerer in the tray. Before it, **v0.32.0** (23 November 2026): the command line and the terminal. The next, **v1.0.0**, is the goal. A version that is done is built and tagged, never a download: **there are no downloads before version 1.0.0**, and none is offered anywhere.

Where every version stands, done and still to come, is on the site: [the road to 1.0](https://freallyproducts.com/freally-sourcerer/). What changed in each is in [`docs/CHANGELOG.md`](docs/CHANGELOG.md).

---

## Search performance

**Read the machine before you read the numbers.** These were measured on one
laptop, and the same binary on the same data measured **two to three times
slower** on that same laptop a few hours earlier, purely because other
applications were resident. Free memory moves these figures more than CPU does.
Treat them as a shape, not a promise.

### The machine

| | Windows | Linux |
| --- | --- | --- |
| CPU | Intel Core i9-13900HX — 24 cores / 32 threads, 2.2 GHz base | same host |
| RAM | 15.7 GB total, **~7 GB free** during the run | Docker VM allocated **8.16 GB** |
| OS | Windows 11 Home 26200 | `ubuntu:22.04`, glibc 2.35, Docker Desktop 29.7.2 |
| Toolchain | rustc 1.97.1, `--release` | rustc 1.97.1, `--release` |
| Fixture | on the system NVMe | on a Docker named volume |

Docker Desktop runs Linux through WSL2, not QEMU. QEMU only enters for
*cross-architecture* images, and timing anything under emulation measures the
emulator — so these Linux figures are native `linux/amd64`.

### Results

Every number is P50 / P99 in milliseconds over 200 runs of a complete query —
parse, candidate walk, predicate evaluation, and hydration of the page returned.
`cand` is how many indexed names the candidate walk handed the filter; it is
**not** the corpus size.

**Read the scenarios in hot/rare pairs.** `-hot` searches a term 5 % of the
corpus carries at every size; `-rare` searches one that appears roughly once
per √N names, which is what a specific word on a real disk looks like. An
earlier fixture drew from twenty words whatever its size, so *every* scenario
was a worst case and no realistic search existed in the table at all. Both
belong here: the rare pair says what a user's typical search costs, the hot
pair says what the worst case costs, and neither answers for the other.

**One million files, Windows** — measured on an already-built fixture, so no
write-back is in flight:

| scenario | query | P50 | P99 | cand |
| --- | --- | ---: | ---: | ---: |
| `literal-rare` | `lighthouse` | **1.78** | 2.59 | 485 |
| `compound` | `report ext:pdf size:>1mb` | 12.88 | 16.17 | 99 733 |
| `ext-union` | `ext:json;csv` | 15.07 | 20.36 | 100 000 |
| `modifier` | `ext:json` | 16.09 | 19.65 | 100 000 |
| `typing` | `report`, one character at a time | 18.33 | 25.56 | 99 733 |
| `literal-hot` | `report` | 21.77 | 28.37 | 99 733 |
| `regex-anchor` | `regex:^report-` | 22.98 | 26.97 | 99 733 |
| `wildcard` | `*.rs` | 33.42 | 57.91 | 100 000 |
| `path-hot` | `report path:report` | 42.97 | 77.24 | 99 733 |

**Two hundred thousand files, Linux** (`ubuntu:22.04` under Docker on the same
host) — every scenario inside the 8 ms / 16 ms target:

| scenario | P50 | P99 |
| --- | ---: | ---: |
| `compound` | 0.67 | 0.90 |
| `literal-hot` | 2.86 | 4.02 |
| `typing` | 2.90 | 4.32 |
| `regex-anchor` | 2.91 | 4.37 |
| `literal-rare` | 2.93 | 5.79 |
| `modifier` | 3.25 | 4.80 |
| `path-filter` | 3.54 | 5.62 |
| `wildcard` | 5.34 | 7.14 |

Memory: peak resident **757 MB at two million rows**.

### What these say, including the unflattering part

**A realistic search is about a millisecond and stays there.** `literal-rare`
matches 485 files out of a million and costs 1.78 ms, most of which is fetching
the rows to display. That cost is bounded by how many results you asked for, not
by how big the disk is — which is why it barely moves between one and two
million files.

**A term matching 5 % of the disk is not, and that is a real workload.** Someone
with five million files searching `img` or `2024` hits it. Those queries stop at
the 100 000-candidate ceiling, so they do not degrade further as the corpus
grows, but 100 000 rows in 8 ms needs ~80 ns a row and the walk currently spends
roughly three cache misses there. That is the next piece of work, and it is not
a 5 M problem — it is visible at one million.

**The 8 ms / 16 ms target is met at 200 000 files and missed above it** for
every scenario except the rare pair. It is specified at five million and has not
been measured there; see below.

**Two optimizations were built, measured, and thrown away** — both faster on
paper, both slower in fact, and both for the same reason. A bounded top-`limit`
heap during the walk (3.6 → 4.2 ms of survivor-side cost), and holding survivors
as row ids so the page comparator could read names in place with no copy at all
(`literal-hot` 21.8 → 41.6 ms — every scenario with more survivors than `limit`
regressed and every scenario with fewer did not, which is the signature that
names the comparator). The copy was never the expensive part; the access pattern
was. Both attempts are written into the code so nobody re-derives them.

### Reproducing them

```bash
cargo bench -p freally-query --bench filename_lens                  # 50 000 rows, temp dir
FREALLY_BENCH_COUNT=1000000 cargo bench -p freally-query --bench filename_lens
FREALLY_BENCH_LADDER=1000000,2000000,5000000 \
FREALLY_BENCH_DIR=/tmp/freally-fixture \
  cargo bench -p freally-query --bench filename_lens
```

`FREALLY_BENCH_DIR` keeps the fixture and records its progress beside it, so a
run that is interrupted — or a ladder that would otherwise take hours to rebuild
— resumes where it stopped. Defaults are `limit = 1000` and
`candidate_cap = 100 000`. The Linux image is
`scripts/docker/bench-linux.Dockerfile`; run it with **no `--memory` cap**, or you
measure the cap.

---

## Building from source

> Freally Sourcerer is free software under the GNU Affero General Public License, version 3 only ([`LICENSE.md`](LICENSE.md)); a closed-source commercial licence is offered on request (freallyproducts@gmail.com).

**Prerequisites**

- Rust 2024 edition (`rustup install stable`; toolchain pinned in `rust-toolchain.toml`)
- Node.js 22+ and pnpm 10+ for the Tauri UI
- Platform deps:
  - **Linux:** `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libssl-dev`, `patchelf`
  - **macOS:** Xcode Command Line Tools
  - **Windows:** Visual Studio Build Tools with the C++ workload + WebView2 (preinstalled on Windows 10/11)

**Build the workspace**

```bash
cargo build --workspace
cargo test --workspace
cargo run -p xtask -- i18n-lint
```

**Build the desktop app (debug)**

```bash
cd apps/freally-ui
pnpm install
pnpm tauri build --debug
```

CI runs on the owner's machine, never on a push: `npm run ci:local` (every gate on Windows) and `npm run ci:linux` (the same gates in a Linux container, Docker Desktop). macOS is checked on a Mac.

---

## Privacy

There is no telemetry, and nothing about your files or your searches is sent anywhere: the index never leaves your machine. On its own the app goes online for one thing, to ask whether there is a newer version (once a day unless you change it, and you can switch it off). The HTTPS API server, when it comes, is opt-in and off by default.

Bug reports are offered only when the app fails or crashes: a **Report** button opens Freally Sourcerer's report page in your browser, showing exactly what the report carries (where in the app it failed, the version and your OS, with your home folder written `~`). The app sends nothing itself, and nothing is sent unless you send it from that page.

The full threat model and dependency policy live in `docs/SECURITY.md`, which
is not tracked in this repository.

---

## Languages

Freally Sourcerer ships in 18 languages. The entire UI — menu bar, status bar, settings dialog (every panel), first-run wizard, preview pane, bookmarks — switches live when the locale is changed in **Settings → Locale**. Arabic automatically flips the layout to right-to-left.

| Locale | Language | Native name |
|---|---|---|
| `en` | English | English |
| `es` | Spanish | Español |
| `de` | German | Deutsch |
| `fr` | French | Français |
| `it` | Italian | Italiano |
| `nl` | Dutch | Nederlands |
| `pl` | Polish | Polski |
| `pt-BR` | Portuguese (Brazil) | Português |
| `tr` | Turkish | Türkçe |
| `vi` | Vietnamese | Tiếng Việt |
| `id` | Indonesian | Bahasa Indonesia |
| `ru` | Russian | Русский |
| `uk` | Ukrainian | Українська |
| `ar` | Arabic (RTL) | العربية |
| `hi` | Hindi | हिन्दी |
| `ja` | Japanese | 日本語 |
| `ko` | Korean | 한국어 |
| `zh-CN` | Chinese (Simplified) | 简体中文 |

All 18 locale files live at `locales/<code>/freally.ftl` and stay in lockstep on key set — a CI test (`tests/unit/i18n.test.ts`) fails the build if any locale drifts. Per-locale status is tracked in `docs/I18N_TODO.md`, which is not part of this repository.

---

## License

**AGPL-3.0-only, dual-licensed.** © 2026 Mike Weaver. Freally Sourcerer is free software under the GNU Affero
General Public License, version 3 only ([`LICENSE.md`](LICENSE.md)): use it, study it, change it and share it,
with your source always offered to your users, a network service included. For anyone who wants to build it into
a closed-source product instead, a commercial licence is available on request from freallyproducts@gmail.com; it
covers the author's own code only (third-party parts keep their own terms) and never the Freally name or icons
([`TRADEMARKS.md`](TRADEMARKS.md)). Sourcerer stays free for everyone, forever. Code from others can't be merged
until a contributor licence agreement exists ([`CONTRIBUTING.md`](CONTRIBUTING.md)).

Compiled binaries include third-party libraries under their original permissive licences (MIT / Apache-2.0 / BSD / ISC / CC0 / Unlicense / Unicode / Zlib / MPL-2.0). AGPL, GPL, SSPL, BUSL, CC-BY-NC, and CC-BY-SA dependencies are hard-banned by the project's `cargo-deny` policy. See [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

---

## Project documents

| File | Purpose |
|------|---------|
| [`LICENSE.md`](LICENSE.md) | The GNU Affero General Public License, version 3 (AGPL-3.0-only); a commercial licence on request |
| [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) | Third-party dependency attributions |
| [`docs/CHANGELOG.md`](docs/CHANGELOG.md) | Keep-a-Changelog release notes |
| [Documentation](https://freallyproducts.com/freally-sourcerer/documentation.html) | Full user documentation, on the site |
| [`docs/EVERYTHING_MIGRATION_GUIDE.md`](docs/EVERYTHING_MIGRATION_GUIDE.md) | Coming from voidtools' Everything — what transfers, what is new, what will surprise you |
| [`docs/MENU_REFERENCE.md`](docs/MENU_REFERENCE.md) | Every menu item and its shortcut — generated from the menu spec |

`docs/ARCHITECTURE.md`, `docs/SECURITY.md` and `docs/I18N_TODO.md` were
listed here until v0.23.1. They were pulled out of git history in the
2026-05-11 IP scrub (`.gitignore:81`) and are local-only by design, so the
links resolved for nobody.

---

*Freally Sourcerer is © 2026 Mike Weaver. "Freally" and the Freally magnifying-glass mark are trade-marks of Mike Weaver. *Everything* is a trade-mark of voidtools, used here only as a comparator.*
