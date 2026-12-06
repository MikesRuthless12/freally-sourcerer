## ⛔ Before any task list starts: the legal check (the owner, 2026-12-05 night)

Every prompt below starts here. Before the first task of any task list is worked on, the whole task list, `product-roadmap.md` and this guide (every item not yet done) are checked for patents, copyright and trademarks, the findings go to the owner with a recommendation, and nothing is built until he okays them and chooses. His words, the method and his choices so far are in `product-roadmap.md` › *THE LEGAL REVIEW*; every verdict is in `docs/legal-review.md`. ⚠ This guide is only partly recovered (2026-11-26): the roadmap's per-build phase prompts are the plan where it is missing.


**Added the same night (the owner's words, in `product-roadmap.md` › THE LEGAL REVIEW, 6 to 9):** the two checks (what is built and planned; the patents in force) run **at the same time**, and every patent question goes to him together; a **new project** gets this check before its repository exists; every finding comes with **several workarounds**, the recommended one first, each with what it changes and what it costs (free first; a paid one marked *for later, if money allows*); and once he has decided, every task a patent, copyright or trademark touches keeps a **record** in `docs/legal/` (theirs first: type, name, number, owner, dates, status, claim; then ours: app and brand, what the code does, what it uses, the files and commit, how it differs; his decision in his words), every held item a task in the roadmap (today FUT-013 and FUT-014).
---


⟦RECOVERY: 65536 bytes of this file could not be recovered here⟧
changing that is the owner's decision, made in Freally Bugs, not here.
Definition of done for this phase:
- The content lens is connected; the code and knowledge lenses are built as approved, with classic code only.
- The Features audit, the README's numbers, macOS, the updater chain and the legal review each have a dated result.
- The draft release is verified on clean machines; it is published only at the owner's word.
Gates: every gate in npm run ci:local and npm run ci:linux green; both Playwright legs pass; sabotage-prove any new gate before trusting it.
Closeout: run THE PHASE CLOSEOUT, all ten steps, exactly as written in the guide, with a real-app clip of each new feature; commit message `Build 14: Code and knowledge lenses · 1.0 [skip ci]`; then git tag v1.0.0, push the tag, publish the site. The release is TASK-084, at the owner's word only. Fill the Done block. Never claim a step you did not run.
Stop at the end of the phase and report: tasks done, tests added (and which you watched fail), anything unproven, anything that needs the owner.
```

---

## Future ladder prompt (after v1.0.0)

Each version in the roadmap's "AFTER v1.0.0 — THE FUTURE LADDER" is its own phase with Must-Have and Nice-To-Have lists (`FUT-nnn`):

```text
You are working on Freally Sourcerer version vX.Y.0 from product-roadmap.md, AFTER v1.0.0 — THE FUTURE LADDER. Read only that rung and the sections its items cite. Work every Must-Have item in order, then Nice-To-Have items as time allows; items you do not finish roll to the next rung, and say so. Each item obeys the charter: no AI, no telemetry, nothing new going online without the owner's yes and the site's sentence changed, and new dependencies MIT, Apache-2.0 or CC-BY-4.0 (anything else needs a written owner exception first; stop and ask). Mark an item [x] only when it meets 'What done means for a task'. Update docs/ladder.json and the docs site, translate the changelog into every site language, and film each new feature in the real app. Finish with THE PHASE CLOSEOUT, all ten steps, then tag vX.Y.0; the release is built only at the owner's word. Never claim a step you did not run.
```

---

## Prompt for the closeout

Use this alone when the tasks are finished but the phase is not yet closed:

```text
All tasks in Build N of product-roadmap.md are ticked. Run THE PHASE CLOSEOUT from build-prompts-guide.md: /simplify (fix everything); /code-review and /security-review together (fix all bugs, each with a test watched failing first); npm run ci:local; npm run ci:linux (never beside ci:local); npm run test:e2e and npm run test:e2e:app; update every document and all 18 locales, the docs site included (ladder.json, pages, the changelog in every site language, site:build/check/test/no-downloads, and the real-app clips from Build 5.9 on); commit `Build N: <title> [skip ci]` and push — the phase's only commit; tag, push the tag; publish the site with Freally Bugs' publish.py (--dry first) and confirm it live; no release. Report each step as run or not run. Never claim a step you did not run.
```

---

## Session hygiene

- **Context budgeting.** Read the phase's Reference sections only. `docs/CHANGELOG.md` is 178 KB and `docs/i18n/*.js` are generated: read the sections a task cites, never the whole file.
- **One commit per phase.** Work in order; commit only at the closeout. `git stash` and `git merge --squash` are the tools for in-phase branch work; a commit mid-phase is a mistake to report, not to hide.
- **Resuming mid-phase.** Find the first unchecked task, run `git status` and `npm run ci:local -- --no-build` to see where the tree stands, and read the last task's Notes and `Live-To-Do-List.md` before continuing. A half-done task is finished or reverted; a ticked task never lacks its test.
- **Waiting on the owner.** The first task of Builds 6 to 14 stops for approval. Ask once, with the proposed list and its sources; record the answer and its date in the roadmap in the owner's words.
- **Long runs.** `ci:linux`, the five-million-file bench and a first index of a large fixture are slow: start them and work on documents or translations meanwhile. Never run `ci:linux` beside `ci:local`.
- **Hardware and systems you do not have.** macOS, a second machine on the network, a clean install: the agent prepares the script and the owner runs it; the agent records the owner's dated result and never invents one.
- **Context reset.** The roadmap's ticks, its Done blocks and `Live-To-Do-List.md` are the memory; keep all three current after every task.

---

## Troubleshooting (each one happened in this repository)

1. **A setting or menu toggle moves its checkmark and changes nothing.** Tauri drops invoke arguments the command does not declare, silently. The Search menu's seven match flags all arrived as their defaults until `QuerySearchOpts` named them; `tests/unit/query_wire.test.ts` pins both sides. Check the command's parameter list first.
2. **Every settings save fails with a console warning.** `settings_set` rejects a patch on its first unknown top-level key, and the UI's `flush()` sends the whole state. The allow-list is derived from the schema (`allowed_patch_keys()`): a new setting goes into the schema, never into a hand list.
3. **A column or setting works against the mock and fails in the real app.** The IPC mock accepts anything; the Rust side does not (the `prop:<key>` `ColumnId` rejected the whole patch). Prove it on the app leg (`test:e2e:app`) and with a Rust round-trip test.
4. **A panel freezes the app.** A Svelte `$effect` that starts a poller which reads and writes state the effect subscribes to restarts itself on every answer (Index Health hammered the daemon this way). Start pollers outside the effect, or untrack the state.
5. **`Access is denied (os error 5)` in the Rust tests on Windows.** Windows Defender racing Tantivy's files. Keep the nextest group that caps the index-building packages at four processes; do not raise it.
6. **A timing test fails on a machine that is fine.** It measured the load. The wall-clock budget tests run alone at the end of `ci:local` (and must run the same way in `ci:linux` and in `ci.yml`'s filter).
7. **`cargo clippy --workspace` is clean but the app has lint errors.** `apps/freally-ui/src-tauri` is outside the workspace; it has its own step in `ci:local`.
8. **Component tests cannot render.** vitest 2 runs on Vite 5, and `svelte.config.js`'s `vitePreprocess` sent `<style>` through Vite 6's CSS preprocessing; the unit-test config leaves styles to the Svelte compiler.
9. **An update fails and nobody notices.** The updater fails closed and silent. `scripts/verify-updater-chain.mjs` compares the key id in every platform signature with the public key compiled into the binaries; run it against anything published. (0.20.0 shipped an endpoint that could never answer; 0.23.1's key was lost with a repository secret.)
10. **Indexing a folder makes a network connection.** Something resolved untrusted bytes: a UNC or URL shortcut target passed to `Path::exists`, or a certificate chain fetching an AIA URL. Guard before resolving; never probe.
11. **A query fails because of one strange file.** Property and audio readers must be total: a truncated or lying header means "no properties", never an error that aborts the query.
12. **macOS or Linux code breaks only on that system.** Per-OS modules (`shell_actions/macos.rs`, `shell_actions/linux.rs`) are not compiled on Windows. `ci:linux` catches Linux; macOS needs a Mac (roadmap Open decision 21). Mark such code unproven until it has run there.
13. **A count looks exact but is not.** Above the candidate ceiling (100 000) the count is a floor and must say so; statistics cap at 200 000 rows with a "this is a floor" note.
14. **The docs site's build fails after a changelog edit.** `npm run site:build` names every changelog block a language lacks: translate the new blocks into all 17 other languages in `docs/i18n/changelog/`, rebuild, then `site:check`.
