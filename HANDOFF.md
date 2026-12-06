## ▶▶▶ RESUME HERE — 2026-12-06 afternoon (the owner at 96 % of his usage; it resets at 10 PM CST tonight)

His word, sent to every open session: *"you are being left unattended, keep going and full report when you are done...i am at 96% usage, so keep that in mind and update the handoff for this current session and all my other current sessions right now to keep theirs up-to-date with my task list and what will need to be done, but my usage limits reset at 10 PM CST tonight, so i will resume coding then if i need to"*.

**Done today (2026-12-06):** public as a fresh repository; the old private one (`freally-sourcerer-archive`) **deleted on GitHub** at his word (~12:10); every local copy of the old intro's sound and old history deleted (1,597.6 MB); the unlicensed `dark-luxury-design` skill deleted by him (`3b45fe9`); this C: copy is **identical to GitHub** but for build and test output (51 refs equal, nothing uncommitted). Records: `docs/legal/decisions-2026-12-06.md`, `docs/legal-review.md`.

**Open, in order:**
1. **TASK-074A, CI on GitHub's free runners: one red left, on macOS.** `ci.yml` runs on every push (never a tag), the hook refuses `[skip ci]` (`3d6276e`), macOS on `macos-latest` (`5b17664`: GitHub retired `macos-14`). Run `47682619154` on `5b17664`: **Windows green 28.4 min** (the first whole green on GitHub's Windows runner), **Linux green 14.3 min**, **macOS red** at *cargo nextest* (488 of 1316 run, 1 failed): `a_rename_the_app_made_is_found_by_its_new_name` (`crates/freally-indexd/tests/build_04_scanned_folder_is_searchable.rs:397`) — after the app's own rename, the new name is found **twice** (`["srcfx-after-name.txt", "srcfx-after-name.txt"]`). Likely cause, not yet proven: macOS's temp folder `/var/…` is a link to `/private/var/…`; the scanner canonicalizes the root (`scanner.rs:437`) while the rename is applied under the path as given (or FSEvents reports the `/private` path), so one file lands under two paths. Fix test-first (a root reached through a symlink, on Linux too), push, watch every OS green, then tick TASK-074A (roadmap, Live-To-Do, `docs/bug-fixes.md`). The runs of `26cf727` and `3b45fe9` ran too: read them.
2. **The legal check of Build 14's plan**, before any of its code (the section below).
3. **New global rules of today** (CLAUDE.md, by the Wavelyne session at his word): old private repositories go once their work is in a public one, asked first; what can't stay public, free and legal is removed (**to the Recycle Bin**, his yes first) with its record kept; a legal hold stops all deletion; dual licensing always stays possible. Sourcerer already meets all four (README line 16, `CONTRIBUTING.md`'s CLA, cargo-deny; Symphonia's MPL-2.0 named and separable).

## ▶▶▶ THE LEGAL REVIEW RULE — 2026-12-05 night (the owner's word, relayed by Freally OS; global and in every repo)

Before **any** task of a task list is worked on: list what is built and what the task list, the roadmap and the build-prompts-guide will build; check the patents in force against it (each near hit's own page: status, claims), every outside file's licence and every brand mention; take the findings to the owner with a recommendation; **build nothing until he okays them and chooses**; write each choice in the roadmap (his choice, dated, his words), in the build-prompts-guide where it changes the plan, and in the changelog, every verdict in `docs/legal-review.md`. Every feature update counts (chat, memory, this handoff, uncommitted work, the plan); only what the plan already shows clean passes without a new search. A patent licensed royalty-free to everyone is allowed; a paid licence never. His words and his choices so far: `product-roadmap.md` › *THE LEGAL REVIEW*. **Added later that night** (same section, 6 to 9): the two checks run at the same time; a new project is checked before its repository exists; several workarounds per finding, recommended first, each with its cost (free first, a paid one *for later, if money allows*); and a record of every decision in `docs/legal/` (theirs first, then ours, then his words), every held item a roadmap task. Tonight's records: `docs/legal/decisions-2026-12-05.md`; held: FUT-013 (the moving hover preview, after 2027-09-29), FUT-014 (AAC).

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-06 (Build 13 closed: `v0.33.0`; the owner's rules of 2026-12-05 night)

1. **The legal check of Build 14's plan, before any of its code** (`product-roadmap.md` › THE LEGAL REVIEW, his rules 1 to 13): Build 14 (`v1.0.0`) starts with TASK-075, the item list for the code and knowledge lenses, which needs his approval before any code. Before it is worked on: the two checks **at the same time** (a background agent may run each: what is built and planned; the patents in force), every near hit's own page read, the findings brought to him **together**, each with **several free, proven workarounds** (the recommended one first, how close each comes in numbers, a paid route only in `docs/legal/paid-options.md`); nothing built until he okays and chooses; each choice written in the roadmap, the build guide, the changelog, and a record in `docs/legal/` (theirs first, then ours, then his words). TASK-076 to 078 and TASK-083A are on that list.
2. **His answers owed** (`Live-To-Do-List.md` § 1): the installer's UAC click (`npm run app:install`, `0.33.0`); the history rewrite for the old intro's files (`intro.wav`, `music.json`) and a real producer's name in about ten old commits (listed in `docs/legal-review.md` › *Found wrong*; the rewrite tool takes them as `SCRUB_PATHS_OUT` and `SCRUB_MESSAGES`, as Freally File Manager prepared, and waits for his word); the tray icon by eye; the older item lists (Builds 8 to 12); the updater key's backup off this PC.
3. ✅ **Public since 2026-12-06 ~11:30** (his word: *"get this repo public first … then let's do it"*): https://github.com/MikesRuthless12/freally-sourcerer, a **fresh repository** holding only the scrubbed history (34 branches, 17 tags; no pull-request refs). The old one is **`freally-sourcerer-archive`, private**, kept (its two old pull requests pointed at commits with his addresses, which a push cannot remove). **The archive is deleted** (2026-12-06 ~12:10, rather than sent to GitHub Support; his word: *"if i can just delete the private repo … let's just do that"*); nothing in it was needed (its two secrets are the updater key, backed up on his PC). **Every local copy of the old history and the old intro's sound is deleted too** (his word; 1,597.6 MB: the 0.32.0 build, which bundled the old beat, the old release drafts, every rewrite backup and bundle, 212 backup refs in this repo's git data): `docs/legal/decisions-2026-12-06.md` says what and why. **Next for CI:** the fleet rule *GitHub's free public runners first*: `ci.yml` on every push, Windows, macOS and Linux, made fully green there (TASK-074A).

## ▶▶▶ BUILD 13 — closed 2026-12-06 (`v0.33.0` on `078e8a6`)

- **Built (2026-12-05 evening, after his answers at ~19:00):** the server another PC searches (`crates/freally-http`; off by default, HTTPS with its own certificate, a token shown once, private addresses only, a lockout after wrong tokens); Tools › Connect to Another Sourcerer… (the certificate compared, then pinned; rows opened there, never here); network folders rescanned on their schedule; Run in background real, off by default; the whole-codebase legal check (TASK-073B). Every step of the closeout ran: the Done block in `product-roadmap.md` says how, gate by gate.
- **Found and fixed while closing** (each in `docs/bug-fixes.md`): Settings' Cancel threw while the server's state was unknown (`fcfd60d`); clippy and rustfmt over Build 13's code (`fcfd60d`, `92f5a45`); the Linux no-listen test read `/proc`'s hex port (`4f55d24`); the app leg's inventory found *Make a new token* never driven (`6e1e2c2`); the Quick Look rename had reached only 2 of 18 languages (`a1e1018`); the pre-public audit's three: the site's *source code is private*, the packages' *proprietary* licence, the old store plan unmarked (`fb6aada`).
- **GitHub's hosted runs:** refused from 2026-12-06 03:29 UTC (*"recent account payments have failed or your spending limit needs to be increased"*): the account's free Actions minutes for private repositories are used up for the period. Under his $0 rule nothing was changed in billing; Linux ran locally (`ci:linux`), macOS has no result for 0.33.0. They come back with the next period, or free once the repository is public.
- **The machine tonight:** one heavy build at a time across the sessions (his word, relayed ~23:00), queued by message (File Manager, Wavelyne, Freally OS, Sourcerer). C: fell to 148.6 GB free (his 200 GB rule) and his *"Prune both"* freed 92.6 GB of Sourcerer's build intermediates (every binary and installer kept).
- **The site:** published alone (pages `6ef5517`): `publish.py` publishes every site at once, and Wavelyne asked that its one changed file wait for the owner, File Manager's 64 being its own. ⚠ The next real `publish.py` run will carry both: it waits for those sessions (Wavelyne's waits for the owner).

## ✅ DONE 2026-12-05 (TASK-073B): the whole codebase and every branch, checked for patents, copyright and trademarks (the owner's word; kept as the method for the next check)

The owner, 2026-12-05 (in Freally Wavelyne's chat): *"i also need to do it for "Takelight and Capture" in their handoff as the first task and for any future tasks to ensure that i am not copying anyone's exact work"*, *"or getting copyright claims/patent claims against me"*. The same night, through Freally OS's session: run a full patent, trademark and copyright check across the **entire codebase and its repository (every branch, public or private)**, and its website pages, under his global rule *Nothing of anyone else's*. Do it **before any other task**, *NOTHING MOVES WHILE IDLE* included.

1. **Patents: every feature and every technique,** not a sample.
   - List the app's features from its code, then search each one on Google Patents: granted and pending applications, US, EP and the other offices.
   - Read every near hit's independent claims, word for word, and by equivalent.
   - A live patent whose claim reads is never a question for him: change the feature until no claim reads, or take it out. Each change gets a test watched failing on the old code first, and he is told.
   - A reading that turns on how far a claim reaches (a construction question) goes to him in chat, with your recommendation.
   - Expired or lapsed patents are free: record the expiry.
2. **Copyright: every file that is not his own,** in every branch's history as well as the tip.
   - That means code, fonts, images, icons, audio, presets, data sets, word lists, test vectors and fixtures, documentation text, and any score or edition.
   - Each must carry a licence that allows the project's licence, and be credited in `THIRD-PARTY-NOTICES.md`; or it comes out.
   - Nothing copied from another product: code, text, art, names or sounds.
3. **Trademarks:** another's name only as a plain, factual mention ("loads VST3 plugins", "ASIO driver"). That rules out product, device, preset or style names built on a brand: no *"… -style"*, no model numbers used as names. Each of his own product names is checked on the USPTO's free search.
4. **The register:** every item goes into `docs/legal-review.md` as **cleared / changed / flagged**, with the patent numbers and their status (active to YYYY-MM-DD, expired, lapsed, pending), the licence of every outside file, and the date. Then tell him what was found, in plain words.

**⛔ The plan is checked too, before anything is built** (the owner, the same night: *"it needs to check the roadmap and the build-prompts-guide, and ensure that all 6 of those repos have them"*, for the six products on freallyproducts.com, *"including the OS"*). This project's roadmap and build-prompts-guide are part of this first task. Every task and prompt in them not yet done is checked the same way: what it will build, against patents, copyright and trademarks. An item that would read on a live patent, copy someone's work, or use a brand as a name is changed in the plan before any of it is built, and the register says so. ⚠ If this project's roadmap or its build-prompts-guide is missing or only a backup, tell the owner first: the check needs both.

**How (what worked in Freally Wavelyne and Freally OS that night):**
- Search in his Chrome on patents.google.com. A same-origin `fetch('/xhr/query?url=…&exp=')` returns the results as JSON.
- Each patent's own page, `https://patents.google.com/patent/<NUMBER>/en`, is plain HTML. It holds the status line and the claims (`div.claim`; the independent ones carry no `claim-ref`).
- Freally Wavelyne's `docs/legal-review.md` *Patents* row is a worked example. Four reads were changed there that night: Landr US 9,304,988, Ubisoft US 9,132,348, Sunhouse US 10,283,101 and Apple US 8,759,658.
- ⚠ **Sunhouse's US 10,283,101 B2** (in force to 2035-09-25) claims an audio event classified by comparing its features with stored ones. The owner read it strictly: no drum piece, chord or key is named from audio. Check every classifier against it.
- ⚠ **Microsoft's US 9,171,386** (to 2034) matters if the app renders sub-pixel text on the GPU itself; a browser engine's own text rendering is the engine's.

**⛔ Before any new task list is started, every item on it is checked first** (the owner, the same night: *"i want to do the checks before it starts the entire task list when you first create a task-list of new items because code is done by roadmap tasks, which are built by my build-prompts-guide tasks"*). When a session first makes a task list of new items (from the roadmap, whose tasks come from the build-prompts-guide), it checks every item before beginning any:
- what the item will add copies no one's exact work (code, text, art, sounds, data, names);
- its technique practises no live patent: searched and read, the result in the register;
- another's trademark appears only as a factual mention.

An item a live patent reads on is redesigned in the plan, or dropped, before code. Each task's *Verify* still names its check (the global rule *Nothing of anyone else's › Checked before every task list*).

> **Done in this session (2026-12-05 night):** the whole check ran as TASK-073B; its results are in `docs/legal-review.md` › *The whole-codebase check*, the changes committed with it. Left for the history rewrite before public: the old intro beat and melody (listed to the owner first).

---

## ▶▶▶ BEFORE GOING PUBLIC — 2026-12-05 morning (from the Havoc Software session, the owner's word)

> **Where each step stands, 2026-12-06 ~04:00 (this session, while he was away):**
> 1. ✅ The freally-bugs pin (2026-12-05).
> 2. **The CI runs:** ✅ `ci:local` 30 of 30 (after its fixes); ✅ the app leg on the release build, 117 of 117 specs, 121 features; ✅ the Linux leg, run **locally** in Docker (`ci:linux`), every gate green. ✗ **The hosted Linux and Windows runs could not run:** GitHub refused them (2026-12-06 03:29 UTC), the account's free Actions minutes for private repositories being used up for the period. Nothing was changed in billing (his $0 rule). His condition named the hosted runs: they wait for the next period's minutes, unless he counts the local Linux leg instead.
> 3. ✅ **The address scrub, done** (his yes of 2026-12-05 ~07:45; *"at the end of this session"*, his choice): `scrub.py prepare` (461 commits and 51 refs rewritten, every commit's files identical; 654 author/committer hits, 1 message, 10 tag authors before, none after; the bundle `freally-sourcerer-before-address-scrub-2026-12-05.bundle` verified), `push` (GitHub matches the scrubbed copy; its 2 workflows paused and switched back on), `local` (the 461 shared commits identical to GitHub's; 34 branches and 17 tags moved; no address in any local branch or tag, file contents included; the working tree unchanged); no other copy on the PC (the Desktop, the pages folder, the temp folders, WSL's Ubuntu); `disk_scan.py`: 1,221 files, none with an address; `docs/bug-fixes.md` gathered again under the new ids (`06b29a7`). Every commit id changed: the old ones map to the new in `_rewrite-backups\2026-12-05\address-scrub\freally-sourcerer.commit-map.txt`. ⚠ **Not in this rewrite, waiting for his word:** the old intro's files and a real producer's name in about ten commits (`docs/legal-review.md` › *Found wrong*); a second rewrite takes them (`SCRUB_PATHS_OUT`, `SCRUB_MESSAGES`).
> 4. **The pre-public checks:** run before the scrub (2026-12-06 ~01:00): no secret, key file, pack or roster name, no flagged register row; it found three things, all fixed (`fb6aada`: the site's *source code is private*, the packages' *proprietary* licence, the old store plan unmarked). ⚠ **Its run over the rewritten history was stopped by Claude Code for critically low memory** (another session's build) and, by Claude Code's instruction, not started again unasked: run `public_audit.py` once more before he makes it public.
> Then he makes it public himself.

**Stays private until the owner does these steps himself, with this session, every CI run fully green first** (his words, 2026-12-05: *"do not make sourcerer or file manager public, i want to re-run their ci runners or whatever their handoff says to do first with theirs being fully green and i know that file manager's is not yet and i will do their last steps before being fully public in my next session with them"*). In order:

1. **First: the freally-bugs pin.** On 2026-12-05 the public freally-bugs history was rewritten (the address scrub below), so its tags have new commit ids. `apps/freally-ui/src-tauri/Cargo.lock` pins `report-v1` at the old commit `09cab68`, which no branch or tag holds any more: a fresh checkout (GitHub's runners) can't find it. Replace `09cab68012b17e209c77c54afe7a30ba07abe04a` with `ccf6c505fd45d4cd0a9981d0a8cf79a7ad86cff1` (the same files), run `cargo fetch --locked`, and commit with a `Bug-fix:` line. Capture (`d651075`) and Teleprompt (`cdbe978`) did exactly this.
2. **The CI runs, fully green** (his condition): `ci:local`, the hosted Linux and Windows runs, and the app leg on the release build, each reported gate by gate.
3. **His personal addresses out of the history, on GitHub and on this PC** (his decision of 2026-12-05 ~07:45, his yes given; only freallyproducts@gmail.com stays). The tools are in `Havoc Software\_rewrite-backups\2026-12-05\address-scrub\tools\` (`scrub.py prepare|push|local`, used that day on the eight public repos), the rules beside them (`mailmap.txt`, `messages.txt`: never committed, they hold the addresses).
   - `prepare`: a fresh bare copy from GitHub, a verified bundle first, then git-filter-repo with the mailmap and message rules. The checks: no address left in any branch's or tag's author, committer, tagger, messages or file contents, and every commit's files unchanged.
   - `push`: force-with-lease, with the workflows that run on push paused around it.
   - `local` (his word, 2026-12-05: *"ensure that what i have locally on my machine too … matches what's going to be on github so i don't commit anything locally to github that would put anything back"*): every local branch and tag rewritten the same way, so commits shared with GitHub come out identical (checked). The old local state is bundled first, the working tree is untouched, and the local backup refs (`refs/original-*`) stay as proof. Then every other copy of this repository on the PC (other clones, worktrees, WSL copies) gets the same.
   - `disk_scan.py <folder>`: every file on disk, untracked and ignored docs included, must show 0 addresses (a doc committed later with `git add -f` would put one back).
   - Then `docs/bug-fixes.md` gathered again (`fixes/harvest.py`) and pushed.
   - Sourcerer's commit `4d2bb6e` has his personal Gmail in its message: the message rule replaces it.
4. **The pre-public checks again** over the rewritten history (`public_audit.py <clone>`); then he makes it public himself in that session.
   - **Credit what's under `.claude/`** (found 2026-12-05 in Freally OS, the same file here): `.claude/CLAUDE.md` is the `CLAUDE.md` of *andrej-karpathy-skills* by forrestchang, byte for byte, under **MIT** (its README and `.claude-plugin/plugin.json` say so; it has no `LICENSE` file): it stays, credited in `THIRD-PARTY-NOTICES.md` with the MIT text, as Freally OS's does (`bfcd71b`). Every skill under `.claude/skills/` (`dark-luxury-design`, `frontend-design`) gets the same check: its source and licence found and credited, or the owner asked.

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-05, overnight (from the Havoc Software session)

Read `Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-05, overnight* first. **Held private for the owner's review** (`freally-private-docs\Havoc Software\audits\file-manager-and-sourcerer-before-public-2026-12-05.md`). This app's part:

- **Done:** TASK-LEGAL1 (`docs/legal-review.md` + gate); AAC out and banned; `freally-report` from the public Freally Bugs; **Settings ▸ Accessibility** (`659335d`); fixed: the first-run wizard lost the chosen folder while the indexer started (`62c1343`, found by the app leg), a Windows path in a bug report kept the account name on Linux (`3ed8c8f`), AGPL on cargo-deny's allow list (`8fd9454`), the cursor kit behind (`a1c64cd`), kit.css drifted from Wavelyne's (`c1190cc`).
- **Since (03:00-03:40):** an elevated scan found nothing under a folder spelled another way (`df51e42`), calamine 0.39 and wasmtime 48.0.11 (`000e692`), two leg specs brought up to date (`3de8220`). Local `ci:local` 30/30; **app leg 116/116** on a fresh release build; hosted Ubuntu green.
- **Open:** `build_12_cli_parity` still fails on GitHub's Windows runner only ("Indexed (0 files)" after its 30 s wait; it took 31.5 s). Elevated, the indexer's MFT path enumerates the whole volume before a small folder's files appear; on a runner's large C: that may just outlast 30 s. Reproduce in an elevated shell (the owner's), then decide: walk a subfolder rather than journal-scan the volume, or give the test longer.

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-01 (from the Havoc Software session)

Read **`Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-01*** first: the fleet-wide part (the intros, free forever, what was published and pushed). This app's part:

- **The intro:** the icon alone, silent, at the size the scene drew it. It holds for 0.9 s today; make it hold for **the old intro's length (8,127 ms)**, then fade, then open the app (the owner: *"stay there … as long as the intro was before … and then go to the app"*). The hold is a per-app value in Freally Bugs' intro-kit, never edited here.
  - The music and the Blender re-render come later, with him: from this project's own sounds only.
  - The old design is in git history (the fleet handoff, § 1).
- **Free forever on this app's pages:** its own pages still say *free today* / *future versions may be sold* (20 lines over 18 languages). Change them to free forever, with the licence facts kept true, then rebuild (site kit `c614a57bcfa3` is already synced and published).

---

# HANDOFF — Freally Sourcerer

⛔ **Private** (gitignored, `/HANDOFF.md`; Open decision 1). Never copied into `docs/`, which is published.

Written 2026-11-23 at about 23:45 by the session that closed Builds 4 to 12 and began Build 13 (the owner away, his word: *"keep working until all tasks are done"*). Read with `product-roadmap.md` (the Status line, the Done blocks, Build 13) and `Live-To-Do-List.md` (§ 1 is the owner's). The earlier states are in the roadmap's Done blocks for Builds 6 to 12.

## ⛔ READ THIS FIRST — what the owner may have missed on the night of 2026-11-23

He went to bed while Builds 11 to 13 were being done and asked (*"put anything in the handoff that is vital that might be left because i haven't been paying attention too well tonight"*). **The next session goes through this list with him before anything else.**

**1. Decisions only he can make** (each is also in Live-To-Do § 1):
- **Build 13 is blocked on him.** What may Sourcerer do on his local network: who may connect (the same subnet only, or any typed address), found by discovery or only by a typed address, HTTPS with a token copied to the other machine, whether Tools › *Connect to FTP Server…* keeps the "FTP" words, how often network folders are rescanned. Nothing of the server, connecting, or network folders is built until he answers; Build 13 is not tagged until then.
- ***Run in background*** (Options › UI, shown ticked, his saved settings have it on, and it has never done anything: closing the window quits): (a) make it real, on by default, so closing leaves Sourcerer in the tray; (b) real, off by default; (c) take the setting out.
- **Approve the item lists chosen under his go-ahead:** Builds 9, 10, 11, 12 (and the draft for 13), and Build 8's storage design. Any he dislikes can be undone; see 2 for what each changed.
- Whether the site's clips may show his user folder (`C:\Users\miken\Desktop\…` in every clip with a Path column).
- An off-PC copy of `..\freally-updater-key-BACKUP\`; GitHub's release secret before `v1.0.0`.

**2. What now behaves differently** (he may notice these; each was chosen under his go-ahead and can be reversed):
- **A tray icon now appears by default** (Build 11): *Show tray / menu-bar icon* was always ticked but did nothing; now it shows the icon. A double click brings the window forward; its menu has Show, New Search Window, Options…, Exit. Closing the window still quits.
- **Opening a file from Sourcerer now records it** (Build 11, `run_history.json` in the app's data folder) for View › Sort by › Run Count and Date Run. Never in Privacy Mode or with Options › History › Run History off; Clear Now forgets it.
- **The global hotkey now also restores a minimized window** (Build 11: the tray and the hotkey share `splash::bring_forward`).
- **`|` now means OR** in a search (Build 12, record 103), as the documentation always said; before, `a | b` looked for names holding a literal `|`. Glued (`a|b`) it is still one word.
- **`freally bookmark save` and `delete` now end with an error** (Build 12, record 102) saying bookmarks are saved and deleted in the app; before they printed a note and ended as if they had worked. `freally bookmark list` and `freally search --bookmark <name>` are new.
- **`freally tui`** is new: search in a terminal; Enter prints the chosen path.
- **Two menu items are gone** (Build 13): File › *Export Index Bundle…* (it only opened Options) and Edit › Advanced › *Copy as Freally Bundle reference* (it copied a link nothing opens). They return if he wants bundles built (open decision 29).
- **Options › Indexes › Catalogues** is new (Build 13): rename a drive's catalogue; forget one that is not plugged in (asks first; the files on the drive are never touched).

**3. Bugs found tonight, and what was done:**
- Record 101: **twelve settings in Options › UI, and the whole Context Menu panel, are saved and do nothing.** Only the three tray settings were made real; the rest are listed as "known unwired" (the app leg prints them every run) and are due at the RC mark at the latest.
- Record 102: `freally bookmark` was a stub the docs called working: made honest (above).
- Record 103: `|` was not OR: fixed (above). Found by the new test that the command line and the app return the same rows.
- **A security fix** (Build 12 review): a file's name could carry terminal control codes, and `freally tui` would have drawn them raw (retitling or redrawing the terminal); they are drawn as `?` now.
- The tray's first draft showed the window past the intro (the intro's own test caught it); fixed. The tray on Linux would have crashed the app on a desktop without the AppIndicator library; it is looked for first now.
- **The timed gate** (`magic_moment_realistic_query_under_budget`, 4,000 µs) went red four times on 2026-11-23, each time at the end of a busy `ci:local`, and passed every time it was re-run alone. If it keeps happening, the owner may want its budget or its run order looked at; the code has not been found at fault.

**4. Not yet proven** (honest list):
- **Build 13's committed work has not been through `ci:local`, `ci:linux` or the app leg** (his rule: runs at a build's end). Its own tests pass (the index, the registry, over the wire, the panel's unit test), but **`catalogues.spec.ts` has never run on the real app**, and `copy.spec.ts` was edited. `main` is three commits past `v0.32.0` (`867ddf1`, `25957b0`, `b596c2e`): building from `main` is not `v0.32.0`.
- `freally tui` in a real terminal (Live-To-Do § 3); the tray icon as Windows shows it (§ 1, by eye).
- Everything macOS (the tray in the menu bar included) and the Linux tray: unproven until those systems run it.
- `v0.32.0` is built in `target\release-app\0.32.0\` but **not installed**: `npm run app:install` (one UAC click).

**5. Known gaps written down, not built:** Restore Defaults is lit on panels with nothing to restore (About, Catalogues); a setting changed in one window reaches the others only when they reopen; catalogue merge and export/import; Run Count and Date Run as columns; the rest in Build 13's proposed list below.

## Where it stands

- **Tagged and pushed** (the repository private): `v0.24.0` (Build 4), `v0.26.0` (Builds 5, 5.9 and 6), `v0.27.0` (Build 7), `v0.28.0` (Build 8), `v0.29.0` (Build 9), `v0.30.0` (Build 10), `v0.31.0` (Build 11), `v0.32.0` (Build 12), **`v0.33.0` (Build 13, LAN, catalogues and index tools, `078e8a6`)**. Every closeout step run; the Done blocks say how. ⚠ The address scrub rewrites every commit id (the maps are kept in `Havoc Software\_rewrite-backups\2026-12-05\address-scrub\freally-sourcerer.commit-map.txt`): the ids in this file and the roadmap are the ones from before it.
- **The release build** in `target\release-app\`: `0.33.0\` only (0.32.0's deleted 2026-12-06: it bundled the old intro's beat) (2026-12-06 03:18, signed for the updater with the key from `..\freally-updater-key-BACKUP\`); `install-release.ps1 -WhatIf` passed on 0.33.0. The rest of `target\` was pruned at his word (build intermediates only), and again right after the release build under his rule of 2026-12-06 (⛔ *the target clean right after every release build*: `target-prune.py plan` then `prune`, both build folders, only the release files kept, for the CDP app leg and his Live-To-Do; every other test on GitHub's free runners once public).
- **The site is published** (2026-12-06, pages `6ef5517`): `v0.33.0` done, `v1.0.0` the goal, no downloads.
- **Status 94/114.** `main` matches origin.

## What Build 11 built and found

- **The run history** (`src-tauri/src/run_history.rs`): a result opened from the app (Open, Open With) is a run, kept **by the app** beside its settings (`run_history.json`), never by the indexer: on Windows the installed indexer serves every user of the machine. The indexer is asked Options › History's settings at each run, so Privacy Mode or Run History off records nothing, in every window at once. View › Sort by › Run Count and Date Run are back; Clear Now forgets every run.
- **The tray icon** (`src-tauri/src/tray.rs`): Options › UI's three tray settings, which nothing read, made real; the menu's words come from the page (`tray.svelte.ts`), so the icon waits for the first window. ⛔ Any door that brings the window forward goes through `splash::bring_forward` (the intro's own test caught the tray's first draft showing the window directly). ⛔ On Linux the AppIndicator library is looked for first (`libloading`): the icon's own loader panics without it.
- **Record 101:** twelve of Options › UI's settings and the Context Menu panel are saved and read by nothing; the settings sweep passed them because it reads back what was *saved*. The three tray ones are real now; the rest are named in `coverage.json`'s known unwired (the leg prints them every run). *Run in background* waits on the owner (§ 1); the others are for the RC mark's wiring check at the latest.
- **The showcase films the shipped build**, which has no test doors: ⛔ never open a file on camera there (it would start the program on the owner's screen). The results clip ends on Sort by › Run Count, ticked; nothing is opened in it. The tray icon is outside the page the camera films.
- **The timed gate** went red a third time as the last gate of a loaded `ci:local` (4,279 µs of 4,000) and green alone; re-run it by itself before suspecting the code.

## What Build 12 built and found

- **`freally tui`** (`crates/freally-cli/src/tui.rs`): a search line and live results by lens, the keyboard alone; **Enter prints the chosen path and ends**, Escape prints nothing; drawn on standard error so standard output carries the path alone; `crossterm` alone and `unicode-width`. Its model and drawing are plain data, tested without a terminal; the live loop needs one (Live-To-Do § 3). ⛔ Anything drawn from a file's name goes through `fit()`, which draws control characters as `?` (the review found names could send the terminal its own codes).
- **Record 102:** `freally bookmark` was a stub the documentation called working. `list` and `search --bookmark` read the app's `bookmarks.json`; `save` and `delete` are the app's (the running app holds its bookmarks and writes them back).
- **The parity test** (`tests/smoke/build_12_cli_parity.rs`, run from `crates/freally-cli/tests/`): the app's `query.run` at its defaults against `freally search --json`. **Record 103**, its first run: `|` was read as a word, not OR (the docs' own example found nothing); a bar on its own is OR now.
- ⛔ **A new crate must be credited:** `cargo run -p xtask -- third-party-notices` after adding a dependency, or the notices gate goes red.

## What Build 13 built and found

- **The server** (`crates/freally-http`, the indexer's `lan.rs`): rustls on ring (`tls_provider()`), a self-signed certificate (`rcgen`), `httparse`, a bearer token (24 random bytes, only its SHA-256 kept, compared in constant time), private addresses only, 10 wrong tokens a minute from one address → 429, 16 connections, timeouts. It answers only index-reading lenses (never a file's contents, audio or properties) and nothing in Privacy Mode. The installed indexer gets a firewall rule for private networks with its install. ⚠ The installed indexer runs as SYSTEM: a share it indexes must be readable by SYSTEM.
- **The client** (`src-tauri/src/remote.rs`): trust on first use, then pinned; every window is told when the PC searched changes (`remote-changed`); 22 file commands refuse a remote row (`local_files_only`).
- **Network folders** (`network_paths.rs`, `schedule.rs`): UNC, mapped drives (`GetDriveTypeW`), mounts on Linux and macOS; never watched, rescanned on their schedule; one scan of a folder at a time (`ScanClaim`); a network path never reads the MFT.
- **Legal:** the hover preview held still until 2027-09-29 (Apple US 8,117,548), AAC left out, the Large Preview, the name kept; every decision recorded in `docs/legal/decisions-2026-12-05.md` (theirs first, then ours), paid routes in `docs/legal/paid-options.md`, held items FUT-013 and FUT-014, THE LEGAL CHECK BEFORE DOWNLOADS (TASK-083A, FUT-015).
- Proposed follow-ups (not built): catalogue merge and export/import; a watch mode for the command line; running a program on each result; bookmarks saved from the command line once they live with the indexer; starting at sign-in; a folder's *Search in Sourcerer* entry in Explorer, Finder and the Linux file managers.

## Open for the owner (Live-To-Do § 1)

- **The installer's UAC click** (`npm run app:install`, `0.33.0`), with the upgrade over the 0.23.2 install.
- **The history rewrite for the old intro's files and the producer's name** (`docs/legal-review.md` › *Found wrong*): each commit listed to him first.
- **Making the repository public**, himself, after the steps above.
- **Approve Build 12's, Build 11's, Build 10's and Build 9's item lists, and Build 8's storage design** (chosen under his go-ahead).
- **`freally tui` in a real terminal**, if he likes (§ 3); **the tray icon by eye**; the hover preview held still, by eye.
- **Whether the site's clips may show his user folder** (the leg's fixtures live under his Desktop folder, shown with a Path column since Build 5.9).
- A copy of `..\freally-updater-key-BACKUP\` off this PC.
- The three Similarity settings nothing reads.
- **GitHub's hosted minutes** ran out for the period (nothing to do; macOS waits for them).

## How the machine is shared

- Several Claude sessions share this PC (Wavelyne, File Manager, MIDI Master, Freally OS and others). ⛔ **One heavy build at a time** (the owner, 2026-12-05 ~23:00): queue by message, say when yours starts and ends. Announce every heavy run with its peak RAM; never under 4 GB free (a CI run starts at once when a slot is free and over 12 GB is free, and the peers are told); one Docker run at a time (capped at 7.25 GB, the WSL cache dropped under 9 GB free); the screen (the CDP leg, clips) one session at a time, and only while the owner is away or says so. Wavelyne's long on-screen probes hold the screen for hours: ask, and build ahead off screen so the screen window is short (on 2026-11-23 it held probe 7 for this session's leg and clip, 15 minutes).
- ⛔ **CI on GitHub's free public runners first, once public** (the owner, 2026-12-06): a public repository runs CI on GitHub's standard runners (Windows, macOS, Linux, every push), the local runners only when GitHub's are down or a gate cannot run there; Sourcerer is private, so it runs locally until the day it goes public. **The 200 GB rule** applies to projects of 500,000+ lines: Sourcerer (~126,000) may build with **at least 100 GB** free, after messaging every open session, and only while no other session's heavy build is on that drive.
- ⛔ **Docker Desktop is started only when no other session is on the screen**: its window can come to the front.
- Heavy runs on the efficiency cores, below normal (8 to 16 jobs when the machine is quiet, 2 beside another build or an on-screen probe); the timed gate on the performance cores (`SOURCERER_CLOCK_AFFINITY=FFFF`). The app leg's release apps can be built ahead, off screen (`--built` then skips the builds); the build that stops itself at 5 GB free is the safe way beside a peer. ci:linux can run beside the app leg (the leg takes little memory).
- Every CI run reported gate by gate, naming the next gate and its time on the last comparable run (a global rule since 2026-11-22; `ci-gates.mjs watch` prints the `NEXT` line; for an app leg run with `--built` its NEXT names the skipped builds, so say the real next). A watch expires after 30 minutes: re-arm it.
- After a Docker run, WSL's VM keeps what it grew into; with no container running and no peer mid-run, `docker desktop stop` and `wsl --shutdown` give it back.
- `publish.py` takes no arguments but `--dry`: anything else (even `--help`) publishes for real. After the dry run, `git -C ~/.freally-bugs/pages status --short` names whose files would change.
- The site's source is `docs/src/*.html`; `docs/*.html` are built by `npm run site:build` (an edit there is overwritten). The changelog's blocks are translated by their text's hash (`docs/i18n/changelog/<lang>.json`, in `en.json`'s key order); `npm run site:build` names any block a language lacks, but not a key whose English changed: rewrite those in every language too. Each language names menus as its `freally.ftl` does.
- `--grep` for a showcase tour matches the whole title path: `--grep "results: the result menu, duplicates and a column"`; two tours in one run with `|`. A tour writes its clip to `target\showcase\videos\`; copy it into `docs/demos/` by hand. A tour that rests on a result opens its hover preview over the menu bar: move to the title bar after each pick.
- The app leg's projects after the window's run only when it passes: a red window spec shows as "N did not run".
- Scripted edits: Python or sed through a Bash heredoc lose doubled backslashes here, and Python's `read_text`/`write_text` turn LF files into CRLF on Windows: write the script with the Write tool, use `read_bytes`/`write_bytes`, and run it by path. In PowerShell, `[IO.File]` resolves relative paths from the process's folder, not `Set-Location`'s: give it absolute paths.
