# Legal decisions of 2026-12-05: the record

Freally Sourcerer's record of every decision a patent, a copyright or a trademark touched on
2026-12-05: the whole-codebase check (TASK-073B, `4ccb854`) and what followed it in Build 13's
closeout. It is kept for good, committed and pushed, and never rewritten. A later decision is added
as a new file, and a correction is written below the record it corrects.

The owner's rule (2026-12-05 night, relayed by Freally File Manager's session, his words):
*"ensure that the last new fix patent item is in my documents as task as the recorded decision and
why we are holding it in case i ever get a subpoena or something"*; *"i need recorded reasons for my
workarounds, what my code will do, does do and how it is different and not the same as any
copyright, trademark, or patent … along with the original patent/copyright/trademarked
"name/code/company/dates starting and ending for the claim" and my workaround after it on a separate
paragraph/line telling my current app name, brand name, etc. the same and what i used, the code
behind it"*; *"after my decisions have been made"*.

Every record below has the same shape: **Theirs** (the other party's right, as its own record shows
it on the day it was read), then **Ours** on lines of its own (what Freally Sourcerer does, the code
behind it, how it differs), then **The workarounds** offered, **The decision** in the owner's words,
and, where something is held, **Held**, with the roadmap task that carries it.

The patents' dates and status come from each patent's own page on Google Patents, read 2026-12-05.
A search can only say nothing more was found, never that nothing exists. This is not legal advice:
Claude, which wrote this record, is not a lawyer, and says only what it read.

The register, with every cleared technique: [`legal-review.md`](../legal-review.md).

---

## 1. The hover preview: a patent of Apple's

### Theirs

- **Type:** United States patent, **US 8,117,548 B1**, *Image preview*.
- **Owner:** Apple Inc. (original and current assignee).
- **Dates:** priority and filing 2005-05-03; granted and published 2012-02-14; **adjusted expiration
  2027-09-29** (with its term adjustment).
- **Status on 2026-12-05:** active.
- **Its family:** the continuations US 8,990,737 (expired 2026-09-14), US 9,678,926 (expired
  2026-01-31) and US 9,934,201 (lapsed for a fee, 2025-05-03) have expired. Older art: Microsoft's
  US 7,159,188 expired 2024-11-03; HP's US 6,160,554 expired 2018-03-19.
- **The claims that came near:** every independent claim (1, 5, 6, 11, 18, 22). Each needs a preview
  opened by **rolling the pointer over** an item, with no other application opened, **and** either a
  preview window **sized by the data** shown or **more of the content shown the longer the pointer
  stays**.

### Ours

- **App and brand:** Freally Sourcerer, a Freally product.
- **What it did before:** resting the pointer on a result for a moment (a quarter of a second to a
  second and a half, the person's choice) opened a square preview beside the row. A GIF played in it,
  and a sound or a video played from the start with its sound, with nothing pressed.
- **What it does now, and will do until 2027-09-29:** the same square opens on the same rest, always
  640 px, whatever the file. It shows text, a picture **held still** (an animated picture's first
  frame), and for a sound or a video its waveform and length with a **Play** button. Nothing moves or
  plays until the person presses Play, and then it plays from the start with its sound.
- **What it uses:** the app's own Svelte 5 components; the still frame drawn on a canvas; the
  webview's own media element for Play. No outside library added.
- **The code:** `apps/freally-ui/src/components/preview/HoverPeek.svelte` (the still frame, test id
  `peek-still`), `apps/freally-ui/src/components/preview/PeekPlayer.svelte` (the Play button,
  `peek-play`); tests `apps/freally-ui/tests/unit/hover_still.test.ts`, `hover_peek.test.ts` and the
  app leg's `apps/freally-ui/e2e/app/hover-preview.spec.ts`; commit `4ccb854` (2026-12-05).
- **How it differs:** the square is one size, never sized by the data (the claims' first alternative
  is absent), and nothing more is shown the longer the pointer rests (the second alternative is
  absent). What Play shows comes from a click, not from the pointer resting. The other two previews
  (the preview pane, and the Large Preview on Space) open by a selection or a key, never a rollover.

### The workarounds offered

1. **Recommended, free:** the square held still until 2027-09-29, a sound or video waiting for Play
   (above). Changes: no animation and no sound on hover for under two years.
2. Free: open the square only by a click or a key, never by resting. Changes: the hover preview
   stops being a hover preview.
3. Free: take the hover preview out until 2027-09-29. Changes: a feature gone.
4. Paid, for later if money allows: a licence from Apple. Changes nothing in the app; Apple offers
   no public licence, so it would be negotiated, at a cost unknown.

### The decision

The owner, 2026-12-05: *"Still on hover until 2027 (Recommended)"*.

### Held

The moving hover preview (a GIF playing, a sound or video playing on the rest alone) is **held until
2027-09-29**: the roadmap's **FUT-013** carries it, and it comes back only after that date, and only
if a fresh search then finds no other live patent reading on it.

---

## 2. AAC audio: the patents of the AAC pool

### Theirs

- **Type:** United States and foreign patents essential to MPEG-2 and MPEG-4 AAC (Advanced Audio
  Coding), licensed as a pool through **Via Licensing Alliance** (Via LA), its AAC programme.
- **Owners:** the pool's licensors (Philips among them, per Via LA); each patent's owner is listed by
  the pool, not read one by one here.
- **Dates:** the format dates from 1997; its first patents have expired, and later ones may still run
  (each patent's end not read here: estimated, some into the 2030s).
- **Status on 2026-12-05:** Via LA's AAC FAQ says an end-user decoder product needs an AAC patent
  licence, at a fee per unit.
- **What comes near:** decoding AAC audio at all, which is what the claims of the pool's patents
  cover.

### Ours

- **App and brand:** Freally Sourcerer, a Freally product.
- **What it does:** its audio lens measures a sound file's loudness (EBU R128 / ITU-R BS.1770), true
  peak and silence, so a search can ask for them. It decodes WAV, AIFF, MP3 (its patents expired in
  2017), FLAC, Ogg Vorbis and ALAC (released by Apple under Apache-2.0). It **decodes no AAC**: a
  `.m4a` or `.aac` file is found by its name, size, dates and tags, but not measured.
- **What it uses:** the Symphonia decoders (MPL-2.0), without their AAC codec; `ebur128` (MIT).
- **The code:** `crates/freally-audio/Cargo.toml` (no AAC feature, and why), `deny.toml` (the
  `symphonia-codec-aac` crate banned, so it cannot come back by accident), the test
  `no_aac_decoder_is_built_in` in `crates/freally-audio/src/analyze.rs`; commit `5c028fc`
  (2026-12-05).
- **How it differs:** it does not decode AAC, so nothing the pool's claims cover runs in it.

### The workarounds offered

1. **Taken, free:** leave AAC out, as Freally MIDI Master and Freally File Manager did. Changes: AAC
   files are not measured.
2. Free, not yet put to the owner: decode AAC through the operating system's own decoder (Windows'
   Media Foundation, macOS's AudioToolbox), which comes licensed with the system. Changes: works only
   where the system has one (Linux usually does not), and needs its own check first.
3. Paid, for later if money allows: the Via LA pool's licence, a fee per copy. ⛔ Against the
   owner's rule *Nothing to pay for* while Sourcerer is free.

### The decision

The owner's rule, 2026-12-05 (global `CLAUDE.md` › *Nothing of anyone else's*): *"Anything needing a
paid or negotiated licence stays out (H.264, HEVC, AAC …)"*. The clean alternative was taken under it
the same day.

### Held

Measuring AAC files is **held**: the roadmap's **FUT-014** carries it, to be taken up only once every
AAC patent has expired (each read and recorded then), or by workaround 2 once the owner chooses it.

---

## 3. *Quick Look*: Apple's name for its own preview

### Theirs

- **Type:** the name of a feature of Apple Inc.'s macOS (since 2007), its file preview on the Space
  key.
- **Owner:** Apple Inc.
- **Registration:** not on Apple's own trademark list as read on 2026-12-05 (its *QuickTime* is); no
  registration was searched at the USPTO. Treated as Apple's name either way.
- **What came near:** Sourcerer's own Space-key preview was titled *Quick Look* in English, and in 16
  other languages with the words macOS uses for its own (French *Coup d'œil*, Spanish *Vista rápida*,
  Korean *훑어보기*, Chinese *快速查看* and others).

### Ours

- **App and brand:** Freally Sourcerer, a Freally product.
- **What it does:** Space opens a large preview of the selected result over the window; the arrow
  keys move through the results while it is open.
- **Its name now:** the **Large Preview**, in each of the 18 languages in its own words. On macOS it
  still offers *Open in macOS Quick Look*: a factual mention of the feature it opens.
- **The code:** `quicklook-title` in `locales/*/freally.ftl`;
  `apps/freally-ui/src/components/preview/QuickLook.svelte` (the file keeps its old name inside the
  code, which no user sees); the site's *Previews* section in `docs/i18n/*.json`; commits `4ccb854`
  (English, Japanese) and `a1e1018` (the other 16, 2026-12-05).
- **How it differs:** a plain description, never Apple's name for its own feature.

### The workarounds offered

1. **Taken, free:** a descriptive name, *Large Preview*. 2. Free: any other plain name.

### The decision

The owner's rule, 2026-12-05 (*Nothing of anyone else's* › *Trademarks*, his choice *"Factual
mentions only"*): an app may say plainly what it works with, never use another's name as part of its
own.

### Held

Nothing.

---

## 4. The name *Sourcerer*: two marks of others

### Theirs

- **(a) Type:** United States trademark registration **Reg. 6,958,105** (Serial 90,023,142),
  **SOURCERER**, class 9: software for EEG analysis and source localization.
  **Owner:** Brain Electrophysiology Laboratory Company, LLC (Eugene, Oregon).
  **Dates:** registered 2023-01-17. **Status on 2026-12-05:** live.
- **(b) Type:** United States trademark application **Serial 99,080,573**, **SOURCERER**, classes 9
  and 35: an event-discovery app. **Applicant:** an individual in San Francisco (named in the USPTO's
  record; not repeated here). **Dates:** filed 2025-03-12. **Status on 2026-12-05:** pending.
- **What came near:** the same word, for software (class 9).

### Ours

- **App and brand:** **Freally Sourcerer**, always with the house mark *Freally*: a desktop app that
  finds files on the person's own computer by name, contents, sound and likeness.
- **Where the name appears:** the title bar, the site (`freallyproducts.com/freally-sourcerer/`), the
  repository, the app's identity (`apps/freally-ui/src-tauri/tauri.conf.json`).
- **How it differs:** unrelated goods (a file search, never EEG analysis or event discovery), and
  never the bare word: always *Freally Sourcerer*.

### The workarounds offered

1. **Recommended, free:** keep *Freally Sourcerer*, always with the house mark; watch the pending
   application. 2. Free: a new name (the brand's work redone). 3. Paid, for later if money allows:
   file his own application for *FREALLY SOURCERER* (a USPTO fee per class).

### The decision

The owner, 2026-12-05: *"Keep "Freally Sourcerer" (Recommended)"*. The official USPTO search is his
to run.

### Held

Nothing held. The pending application is watched at every legal review (the roadmap's TASK-083).

---

## 5. The owner's guided pass (TASK-084B, not yet built): two patents of WalkMe's

### Theirs

- **(a) Type:** United States patent **US 12,136,422 B2**, *Automatically executing operations
  sequences with clickable elements*. **Owner:** WalkMe Ltd. **Dates:** priority 2015-09-22; filed
  2022-10-09; granted 2024-11-05; **anticipated expiration 2035-09-22**. **Status on 2026-12-05:**
  active. **The claim that came near:** replaying a sequence of operations **recorded while a user
  performed it**.
- **(b) Type:** United States patent **US 12,405,809 B2**, *GUI element acquisition using a plurality
  of alternative representations of the GUI element*. **Owner:** WalkMe Ltd. **Dates:** priority
  2019-04-30; filed 2021-10-28; granted 2025-09-02; **adjusted expiration 2040-04-20**. **Status on
  2026-12-05:** active. **The claim that came near:** finding an element of an interface by several
  alternative representations that must **all identify the same single element**.

### Ours

- **App and brand:** Freally Sourcerer, a Freally product; the pass is a mode of the release app,
  opened only by a launch flag, for the owner's own testing.
- **What it will do:** walk each open row of `Live-To-Do-List.md`, perform its step on the real
  window while he watches, and wait for his OK.
- **How it will be built:** every step **written by hand** in a steps file (`apps/freally-ui/e2e/guided/steps.json`, to be written), never recorded
  from a person's actions; each control found by its **`data-testid` alone**, with no check that
  several representations agree (the app leg's `.or()` locators take whichever matches first).
- **The code:** none yet; the plan is TASK-084B in `product-roadmap.md`.
- **How it differs:** nothing is recorded from a user, so (a) does not read; one identifier, never
  several required to agree, so (b) does not read.

### The workarounds offered

1. **Recommended, free:** written steps and a test id alone (above). 2. Free: a pass with no
   automation, a checklist he works by hand. 3. Paid, for later if money allows: a licence from
   WalkMe, negotiated.

### The decision

Written into the plan by the whole-codebase check on 2026-12-05 (TASK-073B) and recorded with his
choices that night. To be put to him again, with these records, before TASK-084B's first code.

### Held

Nothing held; the constraint stays on TASK-084B.

---

## Under the rules added later the same night

The owner's rules of 2026-12-05 night, after these records were written (`product-roadmap.md` › THE LEGAL REVIEW, 10 and 11): a workaround is offered only when it is **free** for him and every user, **proven** (already used openly by others for the same job, named here) and **tested end to end** in the app; a paid route is not a workaround and moves to [`paid-options.md`](paid-options.md); nothing is signed with a platform. Each record above, read again under them:

1. **The hover preview held still.** Free. Proven: a preview that shows a picture still and a sound or video with a player the person starts is how Windows' File Explorer's preview pane has long shown them, and how Sourcerer's own preview pane already did. Workaround 2, opening only by a selection or a key, is how that pane and macOS's Finder (Quick Look on Space) open. Tested: `hover_still.test.ts`, `hover_peek.test.ts`, and the app leg's `hover-preview.spec.ts` on the release build at this closeout. The licence from Apple (workaround 4) moves to `paid-options.md`.
2. **AAC left out.** Free. Proven: Freally MIDI Master and Freally File Manager left it out the same way, as Linux distributions long shipped without patented codecs by default. Tested: `no_aac_decoder_is_built_in`, and `deny.toml`'s ban in `ci:local`'s cargo-deny gate. The operating system's own decoder (workaround 2) is free and used openly (Firefox decodes AAC through Windows' Media Foundation), but it is untested here, so it is not offered until it is built and tested end to end. The pool's licence (workaround 3) moves to `paid-options.md`.
3. **The Large Preview.** Free; proven (a plain descriptive name, as Windows' *Preview pane*); tested by the app leg's preview specs, which find it by its test id.
4. **Keeping *Freally Sourcerer*.** Free; nothing to test. Filing his own trademark application (workaround 3) moves to `paid-options.md`.
5. **The guided pass's written steps and test ids.** Free. Proven: finding a control by its test id is one of Playwright's own documented locators (`getByTestId`), used openly in test suites, and every Freally app leg already does it. Tested when TASK-084B is built. A licence from WalkMe (workaround 3) moves to `paid-options.md`.

**How close each comes** (the owner's direction of the same night: a workaround weighed against what it replaces, on the job's own measures, the gap given in numbers):

1. **The hover preview held still:** the same square opens after the same wait, from the same decode, so its speed is unchanged (the app leg's `hover-preview.spec.ts` times the opening against the wait). The gap is one click: a moving picture or a sound plays after a press of Play instead of on its own.
2. **AAC left out:** every other format is measured exactly as before; for `.m4a` and `.aac` the gap is the whole of the audio lens (no loudness, peak or silence; found by name, size, dates and tags only). The operating system's own decoder would close it; it is benchmarked against the left-out decoder before it is ever offered.
3. **The Large Preview** and 4. **the name:** a name only; nothing measurable changes.
5. **The guided pass:** not built; its benchmark comes with TASK-084B.

## Corrections

- **2026-12-05, the same night:** `legal-review.md` first gave the WalkMe patents' ends as 2042 and
  2041. Their own pages say US 12,136,422 is anticipated to expire 2035-09-22 and US 12,405,809
  2040-04-20 (above); the register was corrected to match.
- **2026-12-05, the same night:** `legal-review.md` first said the 16 other languages already called
  the Large Preview by plain words. They used macOS's words for its own (record 3); it was fixed in
  all of them, and the register corrected.
