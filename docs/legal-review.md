# Legal review — Freally Sourcerer

Kept under the owner's rule *Always legal, always disclosed* (2026-11-30). Claude is not a lawyer: this records what was checked, against which licence or rule, and what was done. It is clean by construction: the owner's own work, others' only under a licence the AGPL-3.0 can include, everything disclosed. Written in full on 2026-12-05 for the owner's review before Sourcerer goes public (his word of 2026-12-04 night: hold for his morning review). **The gate:** nothing flagged is released. `scripts/check-legal-flags.mjs` reads the register below and refuses while any row says *flagged*; the release workflow and the shared gate list (`ci:local`, the Linux leg) run it, and `scripts/check-legal-flags.test.mjs` pins it.

## The register (2026-12-05)

| What | Verdict | Why |
|---|---|---|
| The live index of every disk, the journals (`freally-index`, `freally-indexd`, `freally-journal-win`/`-mac`/`-lin`) | cleared | the owner's own code over the operating systems' documented change journals (NTFS USN, FSEvents, fanotify/inotify); it reads metadata, never bypasses a permission |
| The elevated service (Windows) | cleared | the owner's own code; serves only the account that installed it, checks who calls (S-1, S-12) |
| File-name search, its query language (`freally-query`) | cleared | the owner's own code. **"At home if you come from Everything":** the site and the syntax help name voidtools' *Everything* to say Sourcerer understands the same kind of search; that is a nominative, factual mention and a behaviour (a query syntax), never their code, text or icon |
| The text inside files, what a file says about itself (`freally-properties`, `freally-extractors`, `freally-extractor-host`) | cleared | readers under MIT/Apache-2.0/BSD (`pdf-extract`, `lopdf`, `calamine`, `quick-xml`, `zip`, `sevenz-rust2`, `tar`, `zstd`, `lzma-rs`, `flate2`), run in a sandboxed helper. **Interoperability:** the user's own files only, no protection bypassed: no RAR (its unpacking licence doesn't allow the GPL), no password tried on an encrypted archive or document |
| Audio by how it sounds (`freally-audio`) | changed | loudness by the published EBU R128 / ITU-R BS.1770 standards (`ebur128`, MIT), true peak, silence. **2026-12-05:** the AAC decoder was taken out (later AAC patents may still run; the clean alternative, as MIDI Master and File Manager did); `deny.toml` bans it; WAV, AIFF, MP3 (patents expired 2017), FLAC, Ogg Vorbis, ALAC (released royalty-free by Apple under Apache-2.0) stay |
| Names that are only close (`freally-similarity`) | cleared | bigram MinHash with LSH, a technique published in 1997 whose patents have run out (Broder's US 5,909,677 expired 2016-06-18, US 6,119,124 expired 2018-03-26; read 2026-12-05) |
| Results, rename and undo, bookmarks, filters, lenses, preview, health, the command line (`freally-cli`), portable mode | cleared | the owner's own code; renames and moves act on the user's own files, on their command, with undo. Each searched on 2026-12-05 (below, *The whole-codebase check*) |
| The hover preview | **changed** (2026-12-05) | Apple's US 8,117,548 *Image preview* is live until 2027-09-29: a rollover preview, no other app opened, and either a window sized by the data or more content the longer the pointer stays. The square was always one size; until 2027-09-29 nothing in it moves or plays because the pointer rests (a picture drawn still, a sound or video waits for Play). The owner's choice, 2026-12-05. `hover_still.test.ts` |
| Sourcerer's own large preview (Space) | **changed** (2026-12-05) | it was titled *Quick Look*, Apple's name for macOS's own; it is the *Large Preview* now, in all 18 languages. ⚠ **Corrected the same night:** this row first said *"the other languages already used plain words"*. That was wrong: in 16 languages the app and the site gave Sourcerer's preview the same words macOS uses for its own (French *Coup d'œil*, Spanish *Vista rápida*, Korean *훑어보기*, Chinese *快速查看*, Russian *Быстрый просмотр*, Turkish *Hızlı Bakış* and others), so it was finished in all of them on 2026-12-05 (the app's `quicklook-title`, the site's *Previews* section, its features card and the v0.23.0 rung), during Build 13's closeout. *Open in macOS Quick Look* stays: a plain mention of macOS's |
| LAN, catalogs and Index Pro (`freally-http`, Build 13) | cleared | off until the user starts it; serves the user's own index to their own devices. Searched 2026-12-05: remote search of a machine's index (US 7,493,303 and US 8,122,028 expired 2025, US 7,130,841 expired 2022, US 6,976,053 expired 2019); certificate pinning on first use (SSH 1995, RFC 7469): no patent found; network folders rescanned on a schedule: no patent found |
| The Report button | changed | the fleet's no-server report (a GitHub issue or an email the person reads and sends). **2026-12-05:** its crate comes from the public Freally Bugs (`report-v1`), no longer from MIDI Master's private repository |
| The update check | cleared | the updater asks GitHub for the newest release; there is none (no installer on GitHub, ever: the owner, 2026-12-05), so it finds nothing until he says where updates live (freallyproducts.com, by the fleet's updater rule). It is the one HTTP client in what ships (`deny.toml`) |
| The intro, the title bar, the cursor, the EULA form, the UI kit | cleared | the owner's own, from the fleet's kits; the intro is the silent scanner over the owner's logo |
| The demo recordings (`docs/demos/*.webm`) | cleared | recordings of Sourcerer itself on the owner's machine, for the docs site |
| Fonts | cleared | Inter and JetBrains Mono on the docs site (SIL OFL 1.1, with their licences) |
| The docs site (`docs/`) | cleared | the fleet's site kit; the features page compares commercial desktop search tools from their makers' own pages, checked 2026-10-02 (nominative and dated; to be re-checked or dropped when stale); no download is offered (`scripts/check-no-downloads.mjs`) |
| Development tools | cleared | not shipped: Storybook and its `browser-assert` (whose package names no licence; development only, never in the app), Playwright, Vitest. **What guides Claude Code here** (never compiled, never in the app; each checked byte for byte against its source, 2026-12-05, and credited in `THIRD-PARTY-NOTICES.md` › *In the repository, never in the app*): `.claude/CLAUDE.md`, the *andrej-karpathy-skills* file by forrestchang (MIT, as that project states it; the licence text carried in the notices); `.claude/skills/frontend-design/`, Anthropic's (Apache-2.0, its `LICENSE.txt` beside it); `.claude/skills/security-audit-skill-main/`, Cloudflare's (MIT, its `LICENSE` beside it). A fourth skill on the owner's PC (`dark-luxury-design`) is excluded from git (`.git/info/exclude`) and was never committed. |

## The whole-codebase check (2026-12-05, night): patents, copyright, trademarks

The owner's word that night (relayed by Freally OS's and Freally Wavelyne's sessions), under his rule *Nothing of anyone else's*: the whole codebase and every branch and tag, the product's pages on freallyproducts.com, and every unfinished item of the roadmap and the build-prompts-guide. Patents were found by searching each technique, then each candidate's own Google Patents page was read for its status and its independent claims. Statuses are Google's (IFI Claims'), which say they are an assumption, not a legal conclusion; a search can only say nothing was found, never that a thing was never patented. Claude is not a lawyer.

### Patents, technique by technique

Every decision taken here, with the other side's facts first and Sourcerer's after, the workarounds offered and the owner's words: [`legal/decisions-2026-12-05.md`](legal/decisions-2026-12-05.md) (the owner's rule of 2026-12-05 night: a record of every workaround, hold, credit and rename, kept for good). ⚠ Corrected there the same night: the two WalkMe patents' ends were first written here as 2042 and 2041.

| Technique (where) | Searched for, and found | Verdict |
|---|---|---|
| The hover preview (`HoverPeek.svelte`, `PeekPlayer.svelte`) | Apple **US 8,117,548** *Image preview*, **active, adjusted expiry 2027-09-29**; its continuations US 8,990,737 (to 2026-09-14), US 9,678,926 (to 2026-01-31) and US 9,934,201 (fee lapsed, 2025-05-03) have expired. Microsoft US 7,159,188 expired 2024-11-03; HP US 6,160,554 expired 2018-03-19 | **changed**: every independent claim (1, 5, 6, 11, 18, 22) needs a rollover preview **and** either a window sized by the data (the square is always 640 px: absent) or more content the longer the pointer stays (a GIF animating, a sound or video playing: arguably present). The owner read it strictly, 2026-12-05: until 2027-09-29 the square shows a still picture and a sound or video waits for Play. The preview pane and the Space-key preview open by a selection or a key, never a rollover |
| Search by name over the NTFS master file table and change journal (`scanner.rs`, `freally-journal-win`) | the documented `FSCTL_ENUM_USN_DATA` and change journal; Symantec US 7,890,469 *File change log* expired (fee, adjusted 2024-11-27); no patent found on reading the MFT to build a name index | cleared |
| Search as you type, results narrowed per keystroke (`Narrowing`, the search box) | Google US 7,512,620 expired (adjusted 2026-04-26); US 8,019,741 expired 2024-11-13; X1 US 10,552,490 expired 2024-11-08 | cleared |
| The query language: words, modifiers (`ext:`, `tag:` …), the kinds filter (`freally-query`) | Apple **US 8,521,720** *Methods and systems for managing data*, **active to 2027-09-29**: it parses a query into keywords and non-keywords, gives each keyword a category (a file type among them), ORs keywords of a category together and ANDs them with the rest | cleared: Sourcerer never derives categories from the words typed; the kinds come from the person's own toggles (`parse_with_filter`), and an OR is only one the person writes. The rest of that 2004 family read on 2026-12-05 has expired (US 7,730,012, 7,437,358, 8,135,727, 8,229,889, 9,317,515, 9,767,161) |
| Saved searches watched for new matches: monitors, snapshots (`monitors.rs`, `snapshots.rs`) | the same Apple 2004 family (expired, above); US 8,209,349 *Integrated saved search results* expired (fee) | cleared |
| *You might mean*, a spelling suggestion when a search finds nothing (`suggest_correction`) | Optum **US 12,147,761**, **active to 2043-07-20**: needs a dictionary of correctly spelled words (or forced corrections), several spell-corrector models, and a choice among their suggestions by search-history frequency or model weight | cleared: Sourcerer has no dictionary, one method (shared trigrams, then edit distance over the person's own file names) and no search history in the choice. Amazon US 6,401,084 expired |
| Names that are only close: MinHash and LSH (`freally-similarity`) | Broder US 5,909,677 expired 2016-06-18; US 6,119,124 expired 2018-03-26 | cleared |
| Duplicates by content: size, the first 64 KiB, then the whole file (`content_hash.rs`, `dupe:content`) | Magnet Forensics **US 12,182,069**, **active to 2041-05-13**: size, a stored size threshold choosing whether to skip the partial hash, then comparing **only a portion of the partial hash's value**, then a full hash; its EP 3,910,511 was withdrawn. US 8,660,998 expired (fee) | cleared: Sourcerer compares the head's whole digest and hashes every same-size file's head (no threshold skips it); the module says so, to stay so |
| File hashes by prefix (`sha256:` …) | none found reading on a search by a checksum's first digits | cleared |
| CJK names by their reading (`phonetic.rs`) | none found (pinyin-initial search is long-standing practice: Everything, Emacs pinyin-search, Elasticsearch's analyzers) | cleared |
| Loudness, peak, silence (`freally-audio`, ITU-R BS.1770 / EBU R128) | the published standards; Dolby-family **US 9,154,102**, **active to 2032-05-01**, converts one loudness value into another by a fitted formula and stores it as playback metadata | cleared: Sourcerer measures and searches loudness; it converts nothing and normalises no playback |
| Audio classified against stored features | Sunhouse **US 10,283,101** (to 2035-09-25), read strictly by the owner | cleared: Sourcerer classifies no sound; its sample-pack fields are read from a WAV's own `smpl` and `acid` chunks |
| Sub-pixel text cached on the GPU | Microsoft **US 9,171,386** (to 2034) | cleared: Sourcerer draws no text itself; the webview's and the terminal's are theirs |
| Searching another PC's Sourcerer (`freally-http`, `remote.rs`) | US 7,493,303 and US 8,122,028 *remotely searching a local user index* expired 2025; US 7,130,841 expired 2022-06-27; US 6,976,053 expired 2019-10-14; certificate pinning on first use, token login, a lockout after wrong tokens: no patent found (SSH, 1995; RFC 7469) | cleared |
| Network folders rescanned on a schedule (`schedule.rs`, `network_paths.rs`) | none found | cleared |
| Bulk rename with preview and undo; tags, notes, collections; thumbnails; the tray; the global hotkey | long-standing practice (PowerRename, GNOME Files, Directory Opus, Adobe Bridge); none found | cleared |

### Copyright: every file not the owner's own, in every branch and tag

- **The intro's old beat**: `apps/freally-ui/src/intro-kit/scene-sourcerer/intro.wav` (two versions, 2026-11-17) and its melody (`music.json`, notes from a purchased loop) were made from purchased sample packs; the tip took them out on 2026-11-30 (`b26909c`), the history still holds them. ⛔ **Flagged: out of the history before this repository goes public** (the owner's rule of 2026-11-30); each file is listed to him first, and the removal rides with the address scrub's rewrite. ✅ **Resolved 2026-12-06** (his word: *"get rid of any old intro files/srub history of the old intro"*): no branch or tag reached the old intro's audio, melody, scene or tools any more, and the repository went public as a fresh one holding only the scrubbed history (no old commits, no pull-request refs); the old repository is kept private as `freally-sourcerer-archive`, and a GitHub Support request to purge its unreachable commits is drafted for him. No branch or tag reaches any audio file at all.
- The fonts on the site (Inter, JetBrains Mono): SIL OFL 1.1, their licences beside them (`docs/kit/fonts`). The icons, the site kit's art and family pictures, the hardware renders, the demo recordings and the screenshots: the owner's own.
- `.claude/` (credited in `THIRD-PARTY-NOTICES.md`); the file-hash tests' digests of "abc" (FIPS 180-4, public domain; RFC 1321): credited there too (2026-12-05).
- The fixtures the tests and the app leg read are made by the tests themselves; no outside sample, document or data set is in the repository.

### Trademarks

- **SOURCERER** is registered by others: Reg. 6,958,105 (class 9, EEG analysis software, 2023, live) and Serial 99,080,573 (classes 9 and 35, an event-discovery app, pending). **The owner's choice, 2026-12-05: keep "Freally Sourcerer"** (unrelated goods, always with his house mark); both recorded here, the pending one to be watched; the official USPTO search is his to run.
- *Quick Look* as the name of Sourcerer's own preview: **changed** (above). voidtools' *Everything*, Windows, macOS, Linux, Explorer, Finder: plain factual mentions. No brand name in a product, preset or feature name (searched 2026-12-05).

### The plan: every unfinished roadmap item

- **TASK-084B, the owner's guided pass**: WalkMe's **US 12,136,422** (active; anticipated to expire 2035-09-22) claims replaying a sequence **recorded while a user performed it**; WalkMe's **US 12,405,809** (active; adjusted expiry 2040-04-20) claims finding a GUI element by several alternative representations that must **all identify the same one element**. The pass is built so neither reads: its steps are written in `steps.json`, never recorded from a person; an element is found by its `data-testid`, with no agreement test across alternatives (the app leg's `.or()` locators take whichever matches).
- **TASK-076** (the content lens, archive contents without unpacking): no patent found; long-standing practice.
- **TASK-077, TASK-078** (code and knowledge lenses): nothing to read until TASK-075 writes their items; each is checked then, before code.
- **FUT-008** (Outlook mail files): built only from Microsoft's published `[MS-PST]` specification, under its Open Specification Promise.
- **FUT-009** (stemming): the Porter stemmer (1980), unpatented.
- **The build-prompts-guide** was recovered only in part after 2026-11-26 (its gaps marked): the owner was told; its unfinished prompts are the roadmap's tasks above.

## Third-party code

1,375 packages (the Rust and pnpm lock files, read 2026-12-05 by `Havoc Software\tools\agpl\licence_compat.py`): 1,341 permissive, 33 under MPL-2.0 or GPL-3.0/AGPL-3.0 that the AGPL-3.0 can include (Tauri's `cssparser` and `selectors`, `symphonia`'s crates, `option-ext`, `dtoa-short`, the build-time `lightningcss`, and the fleet's own crates), none that it can't. `cargo deny check licenses` enforces the allow-list on every build.

## The history (every pushed commit, every branch; checked 2026-12-05)

- **Authors:** all 419 pushed commits are the owner's (his own addresses, his GitHub account and freallyproducts@gmail.com) or Claude's at his direction; no outside contribution was ever merged.
- **No secret or key** (15 patterns; no key file was ever committed); the scan's "password" hits are interface strings and tests. **No personal data** beyond the owner's commit address, which he has said may be public (2026-11-30); the other addresses are npm packages' authors in the lock file and a skill's README. **No real person's name** (the 2,352 names of MIDI Master's former roster, exact case: the matches are ordinary words, "Case", "Chip", "Total", German "Solange"); **no sample-pack name**; **no paid-plan wording** at the tip.
- **Media:** the 13 demo recordings (above), nothing else.
- **Releases:** none. The one there was, a draft (v0.23.2), was saved to the owner's PC and deleted at his word on 2026-12-05 (with the fleet's 41 others). No Actions artifact is live, and `release.yml` uploads nothing since 2026-12-05 (*no installer on GitHub, ever*; `scripts/workflows.test.mjs`).

## Found and changed

- **2026-12-05 — the audio attributes decoded AAC:** out, and banned (above).
- **2026-12-06 — every copy of the old intro's sound deleted, on GitHub and on his PC** (his word): the sample maker's terms allow its sounds in music only, and Freally keeps nothing of anyone else's, in any repository, private or public, or on his machine. The 0.32.0 release build (it bundled the old beat), the old release drafts, every rewrite backup and bundle of the old history and the backup refs in this repository's git data went (1,597.6 MB); the old private repository is deleted rather than sent to GitHub Support. The record: [`legal/decisions-2026-12-06.md`](legal/decisions-2026-12-06.md).
- **2026-12-05 — a real producer's name in two planning documents:** `product-roadmap.md` and `Live-To-Do-List.md` described the old intro's beat (retired 2026-12-04) as *"<a producer's name>-type"*, against the rule that no real person's name goes into a public repository. Found during Build 13's closeout, after the whole-codebase check had missed it; the tip now says *a dark trap beat*. ⛔ **Flagged:** the history still holds it (from 2026-11-17), so it goes out of the history with the intro's old beat and the address scrub, before this repository goes public; each commit is listed to the owner first. ✅ **Resolved 2026-12-06**: rewritten out of every commit (one message; old versions of `product-roadmap.md`, `Live-To-Do-List.md` and `apps/freally-ui/tests/unit/splash_window.test.ts`), before the repository went public.
- **2026-12-05 — the report crate came from a private repository:** now from the public Freally Bugs (above), so a public Sourcerer builds.

## The licence: AGPL-3.0-only, with a commercial licence on request (2026-12-04)

- **What changed.** From 2026-12-04 the project's own code is under the GNU Affero General Public License,
  version 3 only (`LICENSE`, the text as gnu.org serves it). Before then it was All Rights Reserved (a draft proprietary licence, `LICENSE.md`), in a private repository; nothing was ever released, so no published version carries that licence. That licence also forbade training AI models on the code; the AGPL allows no added restriction, so that ban is gone. The owner's no-AI rule still holds for what Sourcerer itself contains (`scripts/check-no-ai.mjs`). The author also offers a closed-source
  commercial licence on request (freallyproducts@gmail.com), for anyone who wants to keep their changes
  closed; the app itself stays free for everyone. The owner's words: *"i want to ensure that anyone can
  modify it, but if they do they have to share their code"*; *"if they want my version then they have to
  contact me and buy a license from me"*; *"i am never planning on selling it"*; and for every repository,
  public and private: *"i want all my repos, public and private to adopt this dual-licensing"*.
- **Who can relicense.** Only the copyright holder. Every commit in this repository's history is the owner's
  (under his two author names) or written by Claude at his direction; no outside contribution has been merged.
  Checked 2026-12-04: of the 1,106 commits on every branch, 1,001 are authored by Mike Weaver (his own addresses) or Mike DoubleYou (his GitHub account, MikesRuthless12, for pull-request merges) and 105 by Claude at his direction; the only co-authors are Claude models.
- **Outside contributions.** None accepted without a contributor licence agreement, since the commercial
  licence needs the author to hold the copyright of all of the code (`CONTRIBUTING.md`, said in the README).
  There is no CLA yet, so pull requests are closed unmerged and the change is asked for as an issue.
- **AI-written code (an open question, disclosed).** Much of the code was written by Claude (an AI) at the
  owner's direction. The US Copyright Office's report of 29 January 2025 (*Copyright and Artificial
  Intelligence, Part 2: Copyrightability*) says copyright needs human authorship: purely AI-generated
  material is not protected, prompts alone generally don't make one its author, and a human's creative
  selection, arrangement and changes can be (upheld in *Thaler v. Perlmutter*, D.C. Cir., March 2025). How
  far the owner's own authorship reaches in this repository is unsettled. It bears on how far the AGPL (or
  a commercial licence) can be enforced, not on anyone's right to use the code. So a commercial licence is
  offered *as is*, says the code was written with AI assistance under his direction, and promises no more
  than he holds; his direction and decisions are recorded in the roadmaps, handoffs and commits.
- **Third-party parts** keep their own licences (`THIRD-PARTY-NOTICES.md` and `deny.toml`); a commercial licence covers the author's own code
  only, and never the Freally names or icons (`TRADEMARKS.md`, AGPL-3.0 § 7(e)). Every dependency's licence
  is one the AGPL-3.0 can include (GPL-3.0 code may be combined with it under § 13 of both). `deny.toml` still allows only permissive licences for third parties (it refuses the GPL-3.0 `kana` crate), so a closed commercial licence can ship every dependency; only the owner's own crates are AGPL. `freally-report` comes from MIDI Master's shared tag, the owner's own code (AGPL from its next tag).
- **Where it is said:** `LICENSE`, the manifests (`AGPL-3.0-only`), the README's top line and its *Licence*
  section, `CONTRIBUTING.md`, `TRADEMARKS.md`, `LICENSE.md` (its path kept: the packaging links to it), `EULA.md` (dated 2026-12-04, shown again: the AGPL's agreement, without the draft banner, restrictions, indemnity, termination or blank governing law), the About panel's licence and copyright lines in all 18 languages, `deny.toml`, the site's footer and free-forever lines in all 18 languages, and the changelog.
