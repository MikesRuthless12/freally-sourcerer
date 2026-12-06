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
| Names that are only close (`freally-similarity`) | cleared | bigram MinHash with LSH, a technique published in 1997 whose patents have run out |
| Results, rename and undo, bookmarks, filters, lenses, preview, health, the command line (`freally-cli`), portable mode | cleared | the owner's own code; renames and moves act on the user's own files, on their command, with undo |
| LAN, catalogs and Index Pro (`freally-http`, Build 13) | cleared | off until the user starts it; serves the user's own index to their own devices |
| The Report button | changed | the fleet's no-server report (a GitHub issue or an email the person reads and sends). **2026-12-05:** its crate comes from the public Freally Bugs (`report-v1`), no longer from MIDI Master's private repository |
| The update check | cleared | the updater asks GitHub for the newest release; there is none (no installer on GitHub, ever: the owner, 2026-12-05), so it finds nothing until he says where updates live (freallyproducts.com, by the fleet's updater rule). It is the one HTTP client in what ships (`deny.toml`) |
| The intro, the title bar, the cursor, the EULA form, the UI kit | cleared | the owner's own, from the fleet's kits; the intro is the silent scanner over the owner's logo |
| The demo recordings (`docs/demos/*.webm`) | cleared | recordings of Sourcerer itself on the owner's machine, for the docs site |
| Fonts | cleared | Inter and JetBrains Mono on the docs site (SIL OFL 1.1, with their licences) |
| The docs site (`docs/`) | cleared | the fleet's site kit; the features page compares commercial desktop search tools from their makers' own pages, checked 2026-10-02 (nominative and dated; to be re-checked or dropped when stale); no download is offered (`scripts/check-no-downloads.mjs`) |
| Development tools | cleared | not shipped: Storybook and its `browser-assert` (whose package names no licence; development only, never in the app), Playwright, Vitest. **What guides Claude Code here** (never compiled, never in the app; each checked byte for byte against its source, 2026-12-05, and credited in `THIRD-PARTY-NOTICES.md` › *In the repository, never in the app*): `.claude/CLAUDE.md`, the *andrej-karpathy-skills* file by forrestchang (MIT, as that project states it; the licence text carried in the notices); `.claude/skills/frontend-design/`, Anthropic's (Apache-2.0, its `LICENSE.txt` beside it); `.claude/skills/security-audit-skill-main/`, Cloudflare's (MIT, its `LICENSE` beside it). A fourth skill on the owner's PC (`dark-luxury-design`) is excluded from git (`.git/info/exclude`) and was never committed. |

## Third-party code

1,375 packages (the Rust and pnpm lock files, read 2026-12-05 by `Havoc Software\tools\agpl\licence_compat.py`): 1,341 permissive, 33 under MPL-2.0 or GPL-3.0/AGPL-3.0 that the AGPL-3.0 can include (Tauri's `cssparser` and `selectors`, `symphonia`'s crates, `option-ext`, `dtoa-short`, the build-time `lightningcss`, and the fleet's own crates), none that it can't. `cargo deny check licenses` enforces the allow-list on every build.

## The history (every pushed commit, every branch; checked 2026-12-05)

- **Authors:** all 419 pushed commits are the owner's (his own addresses, his GitHub account and freallyproducts@gmail.com) or Claude's at his direction; no outside contribution was ever merged.
- **No secret or key** (15 patterns; no key file was ever committed); the scan's "password" hits are interface strings and tests. **No personal data** beyond the owner's commit address, which he has said may be public (2026-11-30); the other addresses are npm packages' authors in the lock file and a skill's README. **No real person's name** (the 2,352 names of MIDI Master's former roster, exact case: the matches are ordinary words, "Case", "Chip", "Total", German "Solange"); **no sample-pack name**; **no paid-plan wording** at the tip.
- **Media:** the 13 demo recordings (above), nothing else.
- **Releases:** none. The one there was, a draft (v0.23.2), was saved to the owner's PC and deleted at his word on 2026-12-05 (with the fleet's 41 others). No Actions artifact is live, and `release.yml` uploads nothing since 2026-12-05 (*no installer on GitHub, ever*; `scripts/workflows.test.mjs`).

## Found and changed

- **2026-12-05 — the audio attributes decoded AAC:** out, and banned (above).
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
