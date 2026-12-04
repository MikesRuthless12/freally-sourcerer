# Legal review — Freally Sourcerer

Kept under the owner's rule *Always legal, always disclosed* (2026-11-30). Claude is not a lawyer: this records
what was checked, against which licence or rule, and what was done. The full register (every feature's verdict
and the whole history) is TASK-LEGAL1, still to write; this file starts with the licence.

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
