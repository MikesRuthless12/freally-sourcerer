# Freally Sourcerer

> **One search. Every source. Every OS.**
>
> One search bar that conjures any file from any source on any OS — instant filename, full-text, audio attributes, and fuzzy-name matches, all from the same realtime journal-fed index.

[![ci](https://github.com/MikesRuthless12/freally-sourcerer/actions/workflows/ci.yml/badge.svg)](https://github.com/MikesRuthless12/freally-sourcerer/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-All%20Rights%20Reserved-d33)](LICENSE.md)
[![version](https://img.shields.io/badge/version-0.23.1-blue)](#status)
[![platforms](https://img.shields.io/badge/platforms-Win%20%7C%20macOS%20%7C%20Linux-success)](#)
[![rust](https://img.shields.io/badge/rust-2024%20edition-orange)](https://www.rust-lang.org)

---

**Freally is the next *Everything*** — but for Windows, macOS, *and* Linux, with full-text content search, audio-attribute search, and fuzzy-name matching all riding on the same realtime journal-fed index. It's what voidtools' *Everything* would be if it had been written for the world that exists today.

---

## What Freally does

Every operating system ships a search box, and they're all variously broken. Spotlight indexes content but not technical attributes. Windows Search is slow and uneven. Linux ships nothing in particular. *Everything* (voidtools) solved instant filename search on Windows fifteen years ago and has remained Windows-locked ever since.

Freally is the cross-platform answer. A single Rust core subscribes to the OS filesystem journal — **NTFS USN on Windows, FSEvents on macOS, inotify+fanotify on Linux** — and maintains a unified on-disk index. Five query lenses read from the same index:

1. **Filename lens** — instant filename / glob / regex search on multi-million-file disks. Sub-16 ms results.
2. **Content lens** — full-text search across documents, code, archives (peeks inside without extracting), JSON / CSV / YAML.
3. **Audio lens** — query by length, LUFS, codec, sample rate, channels, silence ratio, peak alignment. The first general-purpose audio-attribute searcher.
4. **Property lens** — query what the file's own header says: `width:>1920`, `camera-model:R5`, `author:lovelace`, `binary-type:arm64`, `broken-link:`. Seventy-two properties, read lazily and cached until the file changes.
5. **Similarity lens** — find near-duplicate filenames via bigram MinHash. *"I named it something like…"* actually works.

You type, and Freally streams matches across all five lenses in parallel.

### The magic moment

Open Freally on a fresh install. It crawls in the background. A few minutes later, the index is hot. You type **one character** in the search bar — and within 16 ms the result panel fills with filename matches, content snippets from PDFs and code, audio files matching by attribute, and fuzzy-name suggestions for things you might have meant.

A second character narrows it instantly. *That* is the moment.

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Freally                                                       ⚙  ⤴    │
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

*Everything* by voidtools is a cult-favorite Windows utility for instant filename search. Mac and Linux users have envied it for fifteen years. Multiple half-attempts have shipped — `mdfind`, `fsearch`, `recoll`, Albert — and none has captured both the speed *and* the cross-platform reach. Freally's framing is direct: **the next *Everything*, but cross-platform, and with content / audio / fuzzy lenses on top.**

The "Freally" name plays on three threads simultaneously:

- **Sorcerer** — wizardry, summoning. You wave a wand (your keyboard) and files appear.
- **Source** — *source* of data. Freally fans out across every source on disk.
- **Source code** — directly relevant to the developer audience that loves *Everything*.

---

## Feature parity with *Everything* — and then some

Freally ships **every** feature voidtools' *Everything* offers, on **all three** operating systems, plus the lenses *Everything* lacks. The bar is parity-or-better on day one, not over time.

### Filename search parity (matches *Everything* 1:1)

| Capability | *Everything* (Win) | **Freally (Win + macOS + Linux)** |
|---|---|---|
| Real-time journal-fed index | ✅ NTFS USN | ✅ NTFS USN + macOS FSEvents + Linux inotify+fanotify |
| Sub-second results on multi-million-file disks | ✅ | ✅ — sub-16 ms gate |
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
| Multiple languages | ✅ (~40) | ✅ — 18 ship (see [Languages](#languages)), others by community |
| Highlighting in results | ✅ | ✅ |
| Service mode (background daemon) | ✅ (Win Service) | ✅ — Win Service / launchd agent / systemd user unit |
| HTTP server for browser search | ✅ | ✅ |
| ETP/FTP server for remote search | ✅ | ✅ — modern variant: HTTPS API with token auth |
| CLI | ✅ (`es.exe`) | ✅ — `freally` CLI on every OS |
| URL protocol handler (`everything://`) | ✅ | ✅ — `freally://` |
| Database file format | ✅ | ✅ — open-spec, documented |
| Volume / path / extension excludes | ✅ | ✅ |
| Network folder indexing | ✅ (limited) | ✅ — first-class on all three OSes |

### Freally's additions (the *"and then some"*)

| Lens | Capability |
|---|---|
| **Content** | Full-text search across documents (PDF, Office, txt, md), code, archive contents (peeks inside without extraction), structured data (JSON, CSV, YAML). |
| **Audio** | Search audio files by length, sample rate, codec, channels, average LUFS, peak amplitude, silence ratio, dynamic range — the first general-purpose audio-attribute searcher. |
| **Properties** | Search what a file's own header says: image dimensions and EXIF, video codec and duration, document author and page count, binary architecture and signature, installer version, shortcut target, archive entry count, font scripts, mail headers, SQLite schema. Seventy-two properties, read lazily on the first query that asks and cached until the file changes. |
| **Similarity** | Find near-duplicate filenames via bigram MinHash. *"I named it something like…"* actually works. |
| **Cross-platform** | Feature parity — Win, macOS, Linux. Same query DSL, same UI, same on-disk index format. |
| **Privacy** | Zero outbound calls. The index never leaves the machine. No telemetry, no AI services, no account. |
| **Light + dark themes** | System (default) / Light / Dark, live-switching, both pre-built into the token set. |
| **Full settings dialog** | Modeled on *Everything*'s Options panel — left-tree nav, right detail pane, OK / Cancel / Apply — with cross-OS volume detection (NTFS / ReFS / APFS / HFS+ / ext4 / Btrfs / ZFS / XFS / F2FS), per-volume journal settings, lens controls, network panel, theme picker. |

The combination is the moat. *Everything* solves filename search for one OS. Freally solves filename + content + audio + fuzzy across three.

---

## Brand mark — the icon

The *Everything* icon is an instantly-recognizable cyan magnifying-glass on a dark square. Freally's icon is intentionally a **sibling** of that mark — same magnifying-glass silhouette, same centered composition — but in **soft baby blue (`#89CFF0`)** instead of *Everything*'s deeper cyan. That's the entire delta: same icon family, lighter / friendlier shade, signals *"this is the Everything family, and it's for every operating system."*

| Spec | Value |
|---|---|
| Silhouette | Same magnifying-glass as *Everything* — circular lens, diagonal handle going down-right, centered composition |
| Lens / handle | `#89CFF0` baby blue · highlight `#C8E8F8` · bevel shadow `#5FA8CD` |
| Canvas | `#0E1116` dark, rounded square (~22% corner radius) |
| Detail | Subtle white reflection arc on the upper-left of the lens (no other embellishments) |
| Delivery | `.icns` (macOS), `.ico` (Windows), Hicolor PNG-set (Linux), SVG master |

The icon is *not* a parody of *Everything* — it is a respectful sibling. Launch communications credit voidtools generously and explicitly position Freally as *"the next Everything, for every OS,"* not as a replacement or competitor.

---

## Architecture in one breath

```
┌─ OS Journal Subscribers ─┐    ┌─ Freally Core (Rust, OS-agnostic) ─────┐
│  Windows: NTFS USN       │    │  Event normalizer                        │
│  macOS:   FSEvents       │ ─▶ │  Indexer (Tantivy + custom name index)   │ ─▶  IPC / HTTPS / CLI / Tauri UI
│  Linux:   inotify/fanot. │    │  Extractor pipeline · Query engine       │
└──────────────────────────┘    └──────────────────────────────────────────┘
```

A single `freally-indexd` daemon owns the on-disk index, subscribes to the OS journal, and runs the extractor pipeline. The Tauri 2 + Svelte 5 UI, the `freally` CLI, and the optional HTTPS API server are thin clients over the same query engine.

The full crate boundary map lives in `docs/ARCHITECTURE.md`, which is not
tracked in this repository.

---

## Status

Freally is in active phased development. The Must-Have feature gate closed at
**v0.23.0** (Aug 3, 2026), and the current release is **v0.23.1** (Aug 19, 2026) —
a patch that repairs four faults that shipped silently in it. Installers for
Windows, macOS and Linux are on the
[releases page](https://github.com/MikesRuthless12/freally-sourcerer/releases/latest);
what changed in each is in [`docs/CHANGELOG.md`](docs/CHANGELOG.md).

- [x] Phase 0 — Cross-platform scaffold
- [x] Phase 1 — NTFS USN journal subscriber (Windows)
- [x] Phase 2 — FSEvents journal subscriber (macOS)
- [x] Phase 3 — inotify + fanotify journal subscriber (Linux)
- [x] Phase 4 — Index core (Tantivy + custom name index + SQLite WAL)
- [x] Phase 5 — Filename lens
- [x] Phase 6 — Filename similarity lens
- [x] Phase 7 — Format extractor framework
- [x] Phase 8 — Document extractors (plain-text + Markdown, PDF, Office docx/xlsx/pptx, source code in 32 languages, archive peek, JSON/CSV/YAML)
- [x] Phase 9 — Audio extractor (symphonia decode + EBU R128 LUFS / true peak / silence / dynamic range; `lufs:` / `codec:` / `length:` / `rate:` / `silence:` / `dr:` query modifiers)
- [x] Phase 10 — Query language + parser (hardened recursive-descent parser; `--strict-everything` mode; `name:` / `audio:` / `content:` / `similar:` lens prefixes; AND-children selectivity reorder + lens-routing optimizer; `parse_to_report` IPC with per-token spans + multi-error reporting; 300+ voidtools regression queries + 200+ Freally-DSL queries)
- [x] Phase 11 — Search UI / the magic moment (Tauri 2 + Svelte 5 desktop app: search bar with live tokenization + parse-error pill; lens-grouped results with drag-resize columns + saved profiles; quick-filter palette; bookmarks dropdown + organize dialog; first-run wizard; light/dark/system theme system; PRD §8.28 menu bar — full Everything-equivalent — both as macOS native menu and in-window menu on Win/Linux; PRD §8.29 status bar with all 7 segments + theme pip; preview pane + thumbnail column; global hotkey; `freally://` URL protocol; mock IPC layer that Phase 12 swaps for real `freally-indexd` RPC)
- [x] Phase 12 — Settings + real daemon IPC + custom-extractor framework + 18-locale i18n (`freally-rpc` length-prefixed JSON-RPC over UDS / named pipe with peer-uid / SDDL-DACL auth; `freally-indexd` library + binary refactor with `IndexdService` dispatching every PRD §8.30 method; `apps/freally-ui/src-tauri` rewired as RPC client — `commands/canned.rs` deleted; 26-panel Settings dialog wires every (E) and (+) control through `SettingsDialogModel`; `crates/freally-extractor-host` wasmtime sandbox + crash-counter trust state; `freally` CLI as second client of the same transport; full i18n pass — 18 locales translated into native languages, English-first combobox, live RTL flip for Arabic)
- [ ] Phase 13 — Performance + cross-platform packaging + auto-update
- [ ] Phase 14 — public launch

See [`docs/CHANGELOG.md`](docs/CHANGELOG.md) for per-phase notes.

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

> Freally's source is licensed for viewing only. See [`LICENSE.md`](LICENSE.md) before building or running. No redistribution rights are granted.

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

CI runs the same flow on `windows-latest`, `macos-14`, and `ubuntu-22.04` for every push and PR.

---

## Privacy

Zero outbound network calls by default. Freally never sends your filesystem layout — the index never leaves your machine. The HTTPS API server is opt-in. Auto-update is the single, opt-out exception.

Bug reports are offered only when the app fails or crashes: a **Report** button opens Freally Sourcerer's report page in your browser, showing exactly what the report carries (where in the app it failed, the version and your OS, with your home folder written `~`). The app sends nothing itself, and nothing is sent unless you send it from that page.

The full threat model and dependency policy live in `docs/SECURITY.md`, which
is not tracked in this repository.

---

## Languages

Freally ships in 18 languages. The entire UI — menu bar, status bar, settings dialog (every panel), first-run wizard, preview pane, bookmarks — switches live when the locale is changed in **Settings → Locale**. Arabic automatically flips the layout to right-to-left.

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

All 18 locale files live at `locales/<code>/freally.ftl` and stay in lockstep on key set — a CI test (`tests/unit/i18n.test.ts`) fails the build if any locale drifts. Community translations for additional locales are welcome via PR; per-locale status is tracked in `docs/I18N_TODO.md`, which is not part of this
repository.

---

## License

**All Rights Reserved — Mike Weaver.** Freally is proprietary software. You may not copy, distribute, modify, or re-host this work without prior written permission. See [`LICENSE.md`](LICENSE.md) for the full notice. Contributions are not actively solicited; any submission is governed by the assignment clause in `LICENSE.md`.

Compiled binaries include third-party libraries under their original permissive licences (MIT / Apache-2.0 / BSD / ISC / CC0 / Unlicense / Unicode / Zlib / MPL-2.0). AGPL, GPL, SSPL, BUSL, CC-BY-NC, and CC-BY-SA dependencies are hard-banned by the project's `cargo-deny` policy. See [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

---

## Project documents

| File | Purpose |
|------|---------|
| [`LICENSE.md`](LICENSE.md) | All Rights Reserved — Mike Weaver proprietary licence (DRAFT) |
| [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) | Third-party dependency attributions |
| [`docs/CHANGELOG.md`](docs/CHANGELOG.md) | Keep-a-Changelog release notes |
| [`docs/documentation.html`](https://mikesruthless12.github.io/freally-sourcerer/documentation.html) | Full user documentation |
| [`docs/EVERYTHING_MIGRATION_GUIDE.md`](docs/EVERYTHING_MIGRATION_GUIDE.md) | Coming from voidtools' Everything — what transfers, what is new, what will surprise you |
| [`docs/MENU_REFERENCE.md`](docs/MENU_REFERENCE.md) | Every menu item and its shortcut — generated from the menu spec |

`docs/ARCHITECTURE.md`, `docs/SECURITY.md` and `docs/I18N_TODO.md` were
listed here until v0.23.1. They were pulled out of git history in the
2026-05-11 IP scrub (`.gitignore:81`) and are local-only by design, so the
links resolved for nobody.

---

*Freally is © 2026 Mike Weaver. "Freally" and the Freally magnifying-glass mark are trade-marks of Mike Weaver. *Everything* is a trade-mark of voidtools, used here only as a comparator.*
