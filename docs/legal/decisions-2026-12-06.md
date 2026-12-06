# Legal decisions of 2026-12-06: the record

Freally Sourcerer's record of what was decided and done on 2026-12-06, the day it went public. Kept for good; a later
decision is a new file. The register: [`legal-review.md`](../legal-review.md); the decisions before it:
[`decisions-2026-12-05.md`](decisions-2026-12-05.md).

---

## 1. The old intro's sound: every copy deleted, on GitHub and on his PC

### Theirs

- **Type:** the licence terms of a sample-pack maker, whose packs the owner had bought (the maker is not named in any
  Freally repository, by his rule).
- **What the terms allow:** the sounds inside the buyer's own music. They do not allow the sounds, or audio made from
  them, inside software, a repository, an installer, or anything else shipped or published.
- **Status on 2026-12-06:** read by the owner on 2026-11-30, and in force.
- **What came near:** Sourcerer's old intro (2026-11-17 to 2026-11-30) played a beat made from those packs
  (`apps/freally-ui/src/intro-kit/scene-sourcerer/intro.wav`) and a melody from a bought loop (`music.json`), and its
  plan described the beat as in the style of a real producer.

### Ours

- **App and brand:** Freally Sourcerer, a Freally product.
- **What it does now:** the intro is the website's scanner over Sourcerer's own icon, silent, on the first start only
  (since 2026-12-04, `205c19f` before the rewrites). It plays no sound at all.
- **What it uses:** nothing from anyone else: no sample, loop, MIDI file or preset, bought or free. Every sound any
  Freally app makes is its own, synthesized in code, or made with AI at the owner's direction (the global rule *No
  purchased sample, ever*).
- **What was done, 2026-12-06** (his words: *"get rid of any old intro files/srub history of the old intro"*; *"i do
  not want a … .wav sample to be pushed, even though i created it, i cannot use intro.wav and push to github for my
  project, that is kind of in their terms, it is to be used for music only"*; *"i cannot have anything to do with …
  samples or samples that i did not create with my direction using ai or that violate terms of github or another
  company's in my repos...private or public..."*; and of the local copies, *"we can put that in the documents for why
  it was deleted and the real reason"*):
  - **GitHub:** the repository went public as a fresh one holding only the rewritten history, in which no commit
    reaches the old intro's audio, melody, scene or tools, and no commit names the producer. The old repository
    (renamed `freally-sourcerer-archive`, private) still held, on GitHub's side, the old commits a push cannot reach;
    it is deleted at his word (record 2).
  - **His PC:** every local copy that still held the old audio or the old history was deleted: the 0.32.0 release
    build (it bundled the old beat as `/assets/intro-CM16ru02.wav`; 0.33.0 bundles no audio at all), the old v0.23.2
    release drafts saved from GitHub, every rewrite backup and bundle of Sourcerer's old history, and the 212 backup
    and pull-request refs in this repository's own git data (then garbage-collected, so no object reaches the old
    audio). 1,597.6 MB in all; each path and size is listed in the owner's private records.
- **Why, plainly:** the maker's terms allow its sounds in music only, and Freally keeps nothing of anyone else's, in
  any repository, private or public, or on the owner's own machine where it could be committed again.
- **Kept:** what is on GitHub (the public repository), the release build of 0.33.0 (no audio in it) for his own
  testing, the commit maps of the two rewrites (commit-id pairs only, in his private records), and the test tones
  the app leg generates itself.

### The workarounds offered

1. **Taken, free:** the silent intro, and every copy of the old sound deleted. 2. Not offered: keeping the old sound
   anywhere; the terms do not allow it.

### The decision

The owner's, 2026-12-06, in the words above.

---

## 2. The old private repository: deleted rather than asking GitHub Support

- **What it held:** after the fresh public repository was made, `freally-sourcerer-archive` (private) held the same
  branches and tags as before the rewrites, two merged pull requests (#1, #2, 2026-08-22) whose refs pointed at commits
  with the owner's personal addresses, the old commits GitHub keeps until it collects them (among them the history
  with the old intro's audio), two Actions secrets (the updater's signing key, backed up on his PC), and a leftover
  `github-pages` environment. No issue, release, wiki, deploy key or webhook.
- **The choice:** a GitHub Support request to purge the pull-request refs and the old commits (free, but days, and
  Support may decline), or deleting the repository, since everything needed is in the public one.
- **The decision**, the owner's, 2026-12-06: *"if i can just delete the private repo, and nothing else needs to be
  done, then i only need the one that is public, why would i keep the old repo that is private unless i absolutely need
  it, and if i can do that and don't need to send a ticket to github, let's just do that"*.
- **Done:** deleted on 2026-12-06 ~12:10, once he had granted the permission (`gh auth refresh -s delete_repo`); GitHub answers that no such repository exists. With it went the two old pull requests, the old commits GitHub kept, and the two old secrets (the updater key, backed up on his PC). The public `freally-sourcerer` was not touched.
