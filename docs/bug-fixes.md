# Bug fixes: Freally Sourcerer

Every bug fixed in Freally Sourcerer, newest first: what broke, why, and how it was fixed, in the
words of the commit that fixed it, with its hash and date. Part of the changelog.

Gathered from the history by Freally Bugs' `fixes/harvest.py` (the owner, 2026-12-03:
*"i need all my repos/apps bug fixes to be somewhere and how i fixed them, like the
cause and everything as a part of my changelogs"*). It is run again after each fix;
a fix's commit says what broke, why, and how it was fixed.

116 fixes, the newest on 2026-12-06.

## 2026-12

### App leg: Make a new token driven on the release app, and the old token refused (the command inventory's one red)

`537acab6`, 2026-12-06

Build 13's closeout app leg (2026-12-06 02:31, cold release build) passed
116 of 117 specs; the one red was the inventory, @commands: the bridge
command network_new_token was registered and no spec drove it.
network.spec.ts now presses Options › Search From Another PC › Make a new
token: a fresh 48-digit token is shown, the old one is refused when
connecting ("The token was refused."), and the new one connects. Then the
specs whole again on the same build (03:02): 117 of 117, 121 features in
7 min 20 s, every one a passed test.

The showcase's preview tour is titled "the Large Preview" (internal; the
clip, a still photo, is unchanged by the held-still hover).

### fix: what the pre-public audit found: the site said the source is private, the Linux packages said proprietary, the old store plan read as current

`d6504b06`, 2026-12-06

The pre-public audit (public_audit.py, read-only, 2026-12-06 ~01:00, before
the address scrub) found three things still saying what is no longer so:

- The site's Getting started: "There are no downloads before version
  1.0.0, and the source code is private." The licence is AGPL-3.0-only and
  the repository is about to go public: the clause is gone in all 18
  languages, and site.test.mjs now refuses "source code is private" beside
  "proprietary" and "free today" (the old en.json matched it; 45/45 green).
- The packaging manifests: Flatpak's AppStream and Snap said
  LicenseRef-proprietary, Chocolatey's and winget's copyright "All rights
  reserved", and gen-packaging.mjs would write them again. All AGPL-3.0-only
  now. packaging/README.md says the manifests stay unused (no installer is
  posted anywhere) and that Apple's paid notarization gives way to the free
  ad-hoc signing.
- product-roadmap.md's 2026-10-09 selling plan (Polar, a trial, licence
  keys) was still headed "above everything below": marked superseded by the
  owner's Free, always (2026-11-30), kept as the record; and its "free
  today, not promised forever" line struck through.

### fix: build_13_no_listen on Linux: a socket's port is read from /proc in decimal, as netstat and lsof give it

`f1e12e6c`, 2026-12-05

Build 13's closeout ci:linux (2026-12-05 21:49, 26 of 27) went red at
rust: nextest: off_nothing_listens_and_on_only_the_server_does panicked at
"the server and nothing else" on Linux only. The server had listened, and
nothing else had: the one line found was 127.0.0.1's socket. But the Linux
helper passed /proc/net/tcp's line through raw, whose local port is hex
(0100007F:9BD3, port 39891), and the test looks for ":39891". The helper now
puts the port, decoded, at the front of the line, as netstat (Windows) and
lsof (macOS) already show it. A test fix; the server is unchanged. The run
had stopped 402 of 1,324 tests at the failure; ci:linux --only="rust:
nextest" ran them all: 1 of 1 green.

### fix: clippy on Windows: the network folders' Linux and macOS mount helpers built only where they are used

`09a5953b`, 2026-12-05

ci:local's re-run (21:34, 29 of 30) stopped at rust: clippy: network_fs()
and mount_type_of() in freally-indexd's network_paths.rs serve only the
Linux and macOS branches of is_network_path(), so a Windows library build
never called them and -D dead-code refused it (the first run had stopped
earlier, at freally-http's unused import, so it never got this far). Both
now carry #[cfg(any(target_os = "linux", target_os = "macos", test))], as
their neighbours linux_mounts() and mac_mounts() already did; their tests
still run everywhere. ci:local --only="rust: clippy": 1 of 1 green.

### fix: Build 13's closeout ci:local reds: Settings' Cancel no longer throws before the server's state is known; rustfmt and clippy over Build 13's code

`5ca18faf`, 2026-12-05

Build 13's closeout ci:local (2026-12-05 21:05, 26 of 30 green) found four
reds, all in Build 13's own code:

- ui: vitest unit. Options' Cancel calls the network store's rollback(),
  which reads the server's address and port from its last status.
  hydrate() kept whatever ipc.status() answered before reading it, so an
  answer that was not a status (as a test's bridge gives every store it
  does not mock) left the store holding null, and Cancel threw
  "Cannot read properties of null (reading 'bind')". The six tests of
  settings_apply_cancel.test.ts went red (watched failing in that run).
  Fix: hydrate() reads the answer before keeping it, so the last status
  (off, at first) stays and Cancel always has an address and port to go
  back to. All 91 unit test files green.
- rust: clippy. freally-http's server.rs still imported tracing's warn
  after the review (156b4fc) took its last use out.
- rust: fmt, rust: fmt (src-tauri). cargo fmt over the files Build 13
  touched (dto.rs, network_paths.rs, schedule.rs, service.rs, remote.rs,
  tray.rs, commands/network.rs); layout only.

### fix: Build 13's review, in slices: every window follows the PC searched, one scan of a folder at a time, the kinds and statistics while connected

`156b4fca`, 2026-12-05

The closeout's reviews (simplify, code review, security review), done by this
session slice by slice: freally-http, the indexer's server and network
folders, the app's client and guard, the page. Every fix with its test,
watched failing first.

(the rest: `git show 156b4fca`)

### TASK-071, 072, 073A: search another PC's Sourcerer, network folders rescanned, Run in background real

`1228e7d3`, 2026-12-05

Build 13, as the owner approved it on 2026-12-05.

TASK-071, Tools › Connect to Another Sourcerer… (the "FTP" words gone): an
address typed by hand and the token the other PC showed. The first time, the
certificate that answers is shown to compare with the one on that PC before
anything is sent; accepted, it is remembered (remotes.json beside
settings.json, token and all, never handed back to the page); a remembered PC
whose certificate changed is refused until it is forgotten in Options › Other
PCs. Connected, the window searches that PC: each row badged "on <PC>", the
status bar says which. ⛔ A row from another PC is that PC's file, and the same
path here is another file: the page never opens, previews or changes it (a copy-
only result menu, a word instead of opening), and the app refuses every command
that opens, reads or changes a result's file while connected
(remote::local_files_only, held by no_file_command_forgets_it, watched failing
on a missing guard first). Disconnect searches this PC again.

(the rest: `git show 1228e7d3`)

### fix: a small folder is walked, never left waiting on the whole volume's MFT

`a9266297`, 2026-12-05

What broke: `build_12_cli_parity` failed on GitHub's Windows runner only
("the scan never landed" after its 30 s; it took 31.5 s). The runner is
elevated, so the indexer scanned the test's folder of a few files through the
MFT, and that path enumerates the WHOLE volume (FSCTL_ENUM_USN_DATA) before any
of the folder's files land. On a large C: that outlasts a small walk by far,
and the same held for anyone running the elevated service (every install) who
added a small folder: nothing showed until the volume was read.

The fix: before the MFT path, the folder's entries are counted, stopping at
50,000 (`fewer_entries_than`, reading at most that many). A smaller folder is
walked, as on every other system; a folder that large still gets the MFT's
speed. Test first: `a_small_folder_is_walked_and_a_large_one_journal_scanned`
(watched failing on a stub), with the 8.3/slash spelling test beside it.

Also mended, found on the way: two comments whose escapes an earlier scripted
edit had turned into control bytes (scanner.rs "under `root`", a CR;
manifest.rs's `"PK\x03\x04"`, the bytes 0x03 0x04).

### fix: freally-report pinned at report-v1's new commit (ccf6c50), so a fresh checkout builds again

`d50f78ca`, 2026-12-05

What broke: on 2026-12-05 the public freally-bugs history was rewritten (the
address scrub), so its tags have new commit ids. The app's Cargo.lock still
pinned report-v1 at 09cab68, which no branch or tag holds any more: a fresh
checkout (GitHub's runners, anyone building from source) could not fetch it.

The fix: the lock points at ccf6c505fd45d4cd0a9981d0a8cf79a7ad86cff1, the tag's
commit now. `cargo fetch --locked` passes, and the two checkouts' files are
identical (`diff -r` over 09cab68 and ccf6c50: no difference), so nothing the
app builds changes. Capture (d651075) and Teleprompt (cdbe978) did the same.

### fix: security updates: calamine 0.39 (crafted spreadsheets), wasmtime 48.0.11; the notices regenerated

`2dcdbf91`, 2026-12-05

What broke: ci:local (2026-12-05): "rust: cargo-deny" and "rust: cargo-deny
(src-tauri)" red on RustSec advisories; "notices: every dependency credited"
red (THIRD-PARTY-NOTICES.md no longer matched what ships).

Cause and fix:
- calamine 0.38.0: crafted .xls/.xlsb/.ods files panic or allocate without
  bound (the content lens reads the person's spreadsheets) -> 0.39 in
  freally-extractors (its API unchanged for our use; 133 tests green);
- wasmtime 48.0.9 (the extractor sandbox): RUSTSEC-2026-0633, -0634, -0635
  and the rest of 48.0.10/11's fixes -> 48.0.11, a compatible update;
- the notices: regenerated by `cargo run -p xtask -- third-party-notices`
  (876 crates, 14 packages), after tonight's AAC removal and these updates.

Test: `cargo deny check`: advisories, bans, licenses, sources ok, for the
workspace and for apps/freally-ui/src-tauri; `third-party-notices --check` OK.

### fix: an elevated scan finds a folder however its path is spelled

`29110fc5`, 2026-12-05

What broke: build_12_cli_parity on GitHub's Windows runner (runs 47493782735,
47495681494): "the scan never landed: Indexed (0 files)"; it passed here.

Cause: an elevated indexer scans through the volume's MFT (FSCTL_ENUM_USN_DATA)
and keeps the files whose path starts with the folder's, as the folder was
given. The journal names files by their long, backslashed path, so any other
spelling of the same folder (the runner's 8.3 temp folder, RUNNER~1; forward
slashes; a `..`; the wizard's "or paste a path" takes any) matched nothing,
and the scan reported success with 0 files instead of falling back to the
folder walk. Not seen here, where the indexer is not elevated and walks.

Fix: the prefix is the folder's canonical long form (`std::fs::canonicalize`,
the verbatim `\?\` taken off), and a journal scan that names nothing under a
folder holding something falls back to the walk.

Test: scanner::mft::tests::every_spelling_of_a_folder_is_one_prefix (watched
failing first on the `..` spelling); the hosted Windows run proves the rest.

### fix: the kit's controls follow Wavelyne's again: the rendered lamp, the tab's unsaved mark, an open fold lit

`888de4a1`, 2026-12-05

What broke: ci:local's "ui: vitest unit" (2026-12-05): "kit.css is Wavelyne's,
rule for rule, in its order", 81 rules against Wavelyne's 84.

Cause: Wavelyne's kit.css moved on (TASK-677/678: an open fold's cap is lit
like a pressed toggle; its tabs' unsaved mark; TASK-679K: the LED is the
fleet's rendered lamp, lamp_off/on/warn/stop, glowing in the dark theme only),
and the port to this copy never followed. Not a Wavelyne mid-edit: its file
is committed and unchanged (last at 3a54f84b).

Fix: kit.css is Wavelyne's again with its class prefix mapped
(wavelyne-kit- to freally-kit-); the lamp's glow token, --kit-lamp-glow, in
both themes (none in the light, where the lens is the light). The four lamp
images were already in this app's tokens (art:fader).

Test: hardware-parity.test.ts passes; the unit suite is 547 of 547.

### fix: the cursor kit synced to ae6e8fc4d6f8 (Gemini's kit findings), so check-cursor-kit passes

`393ef137`, 2026-12-05

What broke: the local CI gate `check-cursor-kit` (2026-12-05): "src/cursor-kit is
035d0c667378, the kit's source is ae6e8fc4d6f8".

Cause: Freally Bugs 006ea31 fixed Gemini's findings in the cursor kit (held
for the Freally OS soak), and the fleet sync that follows a kit change never
reached this app.

Fix: `node "Freally Bugs/cursor-kit/sync-kit.mjs"`, the kit and its checker,
byte for byte; never edited here.

Test: check-cursor-kit passes; the app's cursor unit tests pass on the new kit.

### fix: an AGPL dependency can no longer pass cargo-deny with the project's own licence

`11be31e8`, 2026-12-05

What broke: hosted run 47493782735 (49e5204), ci (windows-latest), cargo
nextest: phase_00_scaffold::deny_toml_bans_agpl, "AGPL must not appear in
deny.toml allow-list".

Cause: the licence switch (400aa7f, 2026-12-04) made the project AGPL-3.0-only
and put that licence on cargo-deny's allow list so its own crates would pass;
but the allow list applies to every crate, so any third-party AGPL crate would
have passed with them, which the Phase 0 rule exists to stop.

Fix: AGPL is off the allow list again, and `[licenses] private = { ignore =
true }` keeps the project's own crates (every one `publish = false`, the shared
freally-report too) out of the licence check. freally-report's old "all rights
reserved" exception, stale since it became AGPL in Freally Bugs tonight, goes.

Test: deny_toml_bans_agpl (watched failing on the hosted run) passes;
`cargo deny check licenses` ok for the workspace, and licenses and bans ok for
apps/freally-ui/src-tauri.

### fix: on Linux, a Windows path in a bug report no longer keeps the account name

`08cbed1b`, 2026-12-05

What broke: hosted run 47493782735 (49e5204), ci (ubuntu-22.04), cargo test
(src-tauri): `without_homes(r"in D:\Users\mike and \nas\mike", [C:\Users\mike])`
kept "mike" on Linux. Earlier Linux runs had ended at the disk limit before
the tests, so it had not been seen.

Cause: the account name was taken with `Path::new(home).file_name()`, which
splits on the running OS's separators only. On Linux `C:\Users\mike` has no
`/` and was one name, so the name was never found in the text.

Fix: the name is the last part after either separator (`rsplit(['\', '/'])`),
on every OS, as the scrubber already looks for both separators in the text.

Test: the existing test (watched failing on the hosted Linux run); report
tests 20/20 on Windows.

### fix: the first-run wizard's folder is no longer lost while the indexer starts

`61926065`, 2026-12-05

What broke: the app leg's first-run test (2026-12-05) finished the wizard
13 s after the agreement, on a machine busy with three release builds. The
indexer starts only once the agreement is accepted and was not up yet, so
`folders_add` failed with the shell's "daemon not initialized". The wizard
showed a toast and the folder was gone: nothing indexed, nothing found.

Cause: the shell answers every command with `daemon::NOT_READY` until the
background boot finishes and says the page retries; the folder add never did.

Fix: `untilIndexerStarts` (src/lib/ipc/starting.ts) asks again every 250 ms
while the answer is "daemon not initialized", up to 60 s, and passes any
other error straight through; the folder add goes through it.

Test: tests/unit/indexer_starting.test.ts (watched failing first): two
not-ready answers then success adds the folder; another error fails at once;
a never-ready indexer is given up on.

### CI: room to link on Linux (free the runner's unused toolchains; line tables only in test builds)

`d6e244aa`, 2026-12-05

### Format: rustfmt over the no-AAC test

`757bfde4`, 2026-12-05

### Lint: splash.rs no longer imports SettingsStore (unused since the Skip setting went)

`13283a23`, 2026-12-05

### freally-report from the public Freally Bugs (report-v1), so Sourcerer no longer builds from a private repository

`c5238479`, 2026-12-05

The report crate (and its window picture) came from MIDI Master's private repository at
shared-v35, which a public Sourcerer can't build from and which is retiring. Freally Bugs now holds
a byte-for-byte copy (report-v1, 09cab68); the pin, the lock and deny.toml's allowed git source
point there. The report tests are 26 green; cargo deny's sources check passes. CI: macOS only once
the repository is public; while private, Linux and Windows (the owner, 2026-12-05).

### Licence: AGPL-3.0-only from 2026-12-04, with a closed-source commercial licence on request; the site's "free today / may be sold" lines say free, forever (the owner, 2026-12-04)

`400aa7fa`, 2026-12-04

The owner chose AGPL-3.0-only with dual licensing for every repository,
public and private ("i want all my repos, public and private to adopt
this dual-licensing"), and nothing of his to say All Rights Reserved or
proprietary ("i am going to make mine free!!"). Sourcerer stays free for
everyone; its repository stays private until its turn to go public.
Nothing was ever released under the old licence.

(the rest: `git show 400aa7fa`)

### macOS watcher: the run loop is retained while Drop may stop it, no panic unwinds into FSEvents, and links are not followed (Gemini's review, S-4, S-22)

`0fa1dfd6`, 2026-12-04

What broke:
- S-4: the subscribe thread stored its run loop as a bare pointer, and
  Drop called CFRunLoopStop on it. If the thread had exited meanwhile,
  its run loop was freed: a use after free.
- S-22: the FSEvents callback is extern "C" and nothing caught a panic
  in it (undefined behaviour unwinding into C); CFArrayGetCount's signed
  CFIndex was cast to usize; and event paths were read with metadata(),
  which follows links, so a link in the watched folder to any file on
  the disk was indexed as that file (the folder walk already skipped
  links).

The fix: the thread CFRetains its run loop before storing it, and both
Drop and the thread's exits take it with swap(0): whichever gets it
stops it (Drop) and releases the retain, exactly once. The callback runs
its batch inside catch_unwind and logs a panic instead of unwinding. The
count goes through usize::try_from (a negative count is none). Event
paths are read with symlink_metadata, so a link is not a file.

(the rest: `git show 0fa1dfd6`)

### macOS Copy: the paths go to osascript as arguments, never into the script's source (Gemini's review, S-15)

`14a4b74c`, 2026-12-04

What broke: copy_files wrote each path into the AppleScript source as a
string literal, escaping only \ and ". A file name holding a line break
ended the literal, and the rest of the name ran as AppleScript (do shell
script …) when the file was copied in Sourcerer.

The fix: copy_files_osascript_args gives osascript a fixed script with
an `on run argv` handler and the paths after `--`, as arguments; nothing
from a path is ever script. applescript_escape and its test are gone with
the interpolation.

Test, watched failing first (it did not build without the builder), run
on Windows since the builder is plain Rust:
copied_paths_are_osascript_arguments_never_script (a name with quotes
and line breaks stays an argument; the script holds no path). 145 tests
pass, clippy clean. The macOS call site could not be compiled here (a
dependency's C build needs a macOS compiler) and was not run on a Mac.

### Linux watcher: with fanotify, only what happens under the watched folder is indexed (Gemini's review, S-5)

`78321bd5`, 2026-12-04

What broke: the fanotify subscriber marks the whole filesystem the
watched folder is on (FAN_MARK_FILESYSTEM) and passed on every event it
saw, so a watched folder indexed files anywhere on that filesystem:
/etc, /root and other people's homes.

The fix: every resolved path must be under the root. A rename is decided
on both halves: in to in, a rename; out to in, a create; in to out, a
delete of the old path; out to out, nothing. A lone half outside the
root is dropped.

Test, watched failing first: stays_inside_root.rs writes files beside
the watched folder on the same filesystem, moves one in and one out, and
expects nothing from outside, a create for the file moved in and a delete
for the one moved out. Run as root in WSL (the fanotify path): it failed
with the files beside the root indexed, and passes now; it passes on the
inotify path too (CAP_SYS_ADMIN dropped). The crate's 32 unit tests and
both integration tests pass; clippy clean for Linux. Its first run also
found that the fanotify path resolved nothing at all (e6148fe).

### Linux fanotify watcher: the mount fd is a real descriptor, so its events resolve to paths at all

`e6148feb`, 2026-12-04

What broke: with CAP_SYS_ADMIN (an indexer started with root's rights)
the Linux subscriber uses fanotify, and it passed on no event at all.
Every file handle failed to resolve with EBADF, so every create, change,
rename and delete was dropped and the index went stale.

Why: the root was opened with O_PATH as the mount_fd for
open_by_handle_at, and the kernel takes that descriptor with fdget,
which refuses O_PATH descriptors.

The fix: open it O_RDONLY | O_DIRECTORY | O_CLOEXEC.

Test, watched failing first: integration_journal's
realtime_create_modify_rename_delete_round_trip, run as root in WSL
(kernel 6.18), timed out with nothing seen on the fanotify path and
passes now; it always passed on the inotify path (CAP_SYS_ADMIN dropped
with setpriv), which is why it went unseen. Found while writing the test
for Gemini's S-5.

### Indexer pipes: the SYSTEM service serves only the account that installed it and reads no file for a caller; a client checks who serves a pipe; a portable socket never falls back (Gemini's review, S-1, S-12)

`c9afc9e0`, 2026-12-04

What broke:
- S-1: the installed Windows service runs as SYSTEM and its pipe admitted
  every signed-in account (AU). Any account on the machine could drive
  it (add a folder, trust an extractor, stop it), and preview.text_head
  read any local file it was named and sent back its first megabyte.
- S-12: pipe names are machine-wide. Another account could add instances
  of its own to the service's pipe (FILE_CREATE_PIPE_INSTANCE is part of
  FRFW), or take a per-user daemon's name before it started, and answer
  the app with forged query:batch hits: each one a path the app then lets
  the person open, delete or rename. A client checked nothing. On Unix,
  a portable install's runtime directory under a shared /tmp was taken
  through a link (set_permissions and metadata follow it), and when it
  was refused every caller fell back to the installed daemon's socket.

(the rest: `git show c9afc9e0`)

### Files: only a search hit or a backend-dialog pick is opened or previewed; the webview can no longer name a path "chosen" (Gemini's review, S-13)

`a29f63ad`, 2026-12-04

What broke: files_whitelist_user_chosen took any string from the webview
and granted it the read level, which was enough for files_open (the OS
opener: it runs executables and scripts, local or UNC) and files_preview
(it reads the file). A compromised frontend dependency could name any
path and run or read it, past the KnownPaths boundary.

Why: the preview pane and Go To needed a way to grant a path; the grant
was the webview's to make.

The fix: verify_readable requires a daemon-attested search hit (or a
path picked in a dialog the backend opened). Every read caller acts on a
result row (open, reveal, preview, Quick Look, the hover peek, the media
player), registered as a hit when the daemon returned it (daemon.rs), so
the previews no longer whitelist first. Edit > Go To is files_go_to: the
backend opens the folder dialog and grants the folder it read itself.
files_whitelist_user_chosen, the FrontendAsserted level and its helpers
are gone; the e2e mock bridge answers files_go_to.

(the rest: `git show a29f63ad`)

### Privacy Mode: one switch for the history and the app, loaded before the first search (Gemini's review, S-26)

`00ea069f`, 2026-12-04

What broke: Privacy Mode lived in two places. Options > History set the
indexer's history config only, so the app's own privacy_mode, the one
that turns the property lens and the SQLite row peek off, stayed off
with Privacy Mode on. And the history config was loaded only when
Options opened, so every search typed after launch was recorded in the
sidebar's Recent searches with Privacy Mode on.

Why: two stores, each with a privacy_mode, and nothing tying them; the
history store had no place in bootstrap.

The fix: the History panel's switch also patches the app setting, so OK
and Apply keep both and Cancel undoes both. At start, before any search,
loadHistoryAndPrivacy loads the history config and brings the app's
Privacy Mode into line with it, saving it and telling the indexer.

Tests, watched failing first: privacy_mode.test.ts (the panel's switch
is the app's Privacy Mode too; at start the app follows the history
config, settings_set and settings_apply_to_daemon sent). All 538 UI unit
tests pass; svelte-check has no errors. Not yet seen in the running app
(the app leg).

### Bug reports: every path keeps only its file name (Gemini's review, S-38; the owner, 2026-12-04)

`4f7ab11c`, 2026-12-04

What broke: a report's message had the home folder written ~ and the
account name replaced, but every other path stayed whole:
D:\Clients\Acme Corp\contract.docx went out with its drive, its share,
its client's name. Since 2026-12-03 a report goes out as a public GitHub
issue.

The fix (the owner, asked this morning: "File names only"):
file_names_only runs first in without_home, on every message, panic and
kept crash. A path starting at a drive (X:\), a share (\host), the home
(~\) or a / after a space, a quote or a bracket keeps only its last part:
<path>\contract.docx, <path>/a.txt. Folders run to each separator (a
folder's name may hold spaces, but never ends in one before its
separator); the file name runs to a space, a quote, a bracket or the end.
Web addresses and fractions are left alone. The home-folder and
account-name scrub still runs after it. The Privacy settings say so in
all 18 languages (settings-privacy-reports).

Tests, watched failing first: a_report_keeps_file_names_only (drive,
share, Unix, home, a URL, fractions); a_fault_carries_its_words_with_no_
home_folder now expects <path>\taxes.pdf. xtask i18n-lint OK.

### Supply chain: sevenz-rust2 past RUSTSEC-2026-0624, cargo-deny refuses yanked and wildcard crates, and the vendor pipe fails cleanly (Gemini's review, S-45)

`edaad92d`, 2026-12-02

- deny.toml warned on yanked and wildcard crates; both are refused now,
  with allow-wildcard-paths for the workspace's own path dependencies,
  which are never published.
- Turning that on, and running cargo-deny, surfaced RUSTSEC-2026-0624
  in sevenz-rust2 0.21.0: its built-in extraction could write outside
  the destination. Sourcerer only lists 7z archives and never extracts
  them, so its path does not run here; sevenz-rust2 goes to 0.21.6 (with
  lzma-rust2 0.19) in both lockfiles anyway, and the yanked
  pin-project-lite 0.2.17 to 0.2.19. Both cargo-deny gates (the
  workspace and src-tauri) now pass: advisories, bans, licenses,
  sources.
- ci-linux.mjs piped tar into docker with no 'error' handler, so a
  program that could not start (docker not running) threw instead of
  failing the step with its message, and a docker that ended early
  could throw EPIPE. The new exitOf (scripts/lib/common.mjs) answers
  -1 for a program that could not start, and the pipe's EPIPE is left
  to the exit code.

(the rest: `git show edaad92d`)

### Custom commands: placeholders expanded in one pass, never inside a value (Gemini's review, S-44)

`c0dd1faf`, 2026-12-02

expand_placeholders replaced {path}, {dir}, {name}, {stem} and {ext}
one after another over the growing result, so a file named
`report_{dir}.txt` had `{dir}` expanded inside its own path, and the
custom command got the wrong argument. It now reads the template once,
left to right: each placeholder is replaced, and what a value holds is
never read again; an unknown `{...}` and a lone `{` stay as they are.

Test (watched failing first: `/vault/report_/vault.txt`): a name
holding `{dir}` comes through whole in {path} and {name}, and an
unknown placeholder and a doubled brace stay. App library passes;
clippy -D warnings clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### No file paths in the console, and the FTP dialog forgets its password on OK (Gemini's review, S-43)

`36dd16a0`, 2026-12-02

- Every result row clicked, and every preview asked for and shown,
  wrote the file's full path to the webview's console. The three logs
  are gone; the app's console now carries only its warnings and errors.
- Connect to FTP server cleared its fields when closed but not after
  OK, and it stays mounted, so the password typed was kept. OK clears
  them too.

Tests (tests/unit/quiet_and_forgetful.test.ts, both watched failing
first): no source outside the kits calls console.log, .debug or .info;
the dialog's password field is empty after OK. Unit suite 86 files /
536 tests pass; svelte-check 0 errors. Reviewed by Claude (simplify,
code review, security review) before this push.

### CI image: one exact pnpm (Gemini's review, S-42, in part)

`5b823f9e`, 2026-12-02

The Linux CI image installed `pnpm@10`, whatever 10.x was newest on the
day of a build. It installs 10.34.9, the version this machine runs
(npm has it). Rust, its toolchain and cargo-nextest were pinned already.

Open, for the next ci:linux: checking downloads against pinned SHA-256s
(rustup-init, the cargo-nextest archive) and replacing NodeSource's
setup script. Each needs the image rebuilt to prove it still builds,
and Docker Desktop is not running tonight; a Dockerfile change no build
has checked would only fail at the next run. All three come over HTTPS
from their projects' own sites.

Test (scripts/docker-pins.test.mjs, watched failing first): the image's
PNPM_VERSION is an exact version. Noted: no ci:local gate runs the
scripts/*.test.mjs files (only site:test runs site.test.mjs).

### App leg: Playwright run with no shell, paths matched exactly, and the cores helper's temp folder cleaned (Gemini's review, S-41)

`db5a0b30`, 2026-12-02

- The leg ran Playwright as one cmd.exe line (shell: true, each extra
  argument in JSON quotes), so an argument holding `"` or `%VAR%` broke
  out of its quoting. It now runs Playwright's own CLI under this node
  with the arguments as an array, and no shell (scripts/lib/playwright.mjs
  finds the CLI). Not `pnpm` with shell: false, as suggested: pnpm is a
  .cmd file, which Node starts only through a shell.
- The indexer checks matched this copy's path with PowerShell's -like,
  where `[` and `]` are wildcards; both now use
  StartsWith(..., OrdinalIgnoreCase). Checked against a live process:
  its own folder matches whatever the case, another does not.
- onCores left its on-cores-* folder in the temp directory every run; it
  is removed when the process that made it exits.

(the rest: `git show db5a0b30`)

### No fs plugin in the page, and Open log folder opens only the app's own log folder (Gemini's review, S-40)

`716b7341`, 2026-12-02

- The page kept the fs plugin's fs:allow-read-file and fs:allow-read-dir
  though nothing reads files through it any more (the shell reads them,
  text_files.rs): a wider read surface for nothing. Both permissions,
  the plugin's registration and its crate are gone.
- Options › Logs & Debug › Open log folder handed whatever the "Log file
  location" field held, a string anyone could type, to the opener
  plugin, which the page's opener:default does not even allow to open
  paths, so the button did nothing or failed. It now calls the new
  logs_open_folder command, which opens the app's own log folder
  (portable::log_dir) and nothing else; an install that is not portable
  writes no log file (its log goes to the console) and says so.

Noted, not changed: the "Log file location" setting is read by nothing
in Rust (unwired), and @tauri-apps/plugin-fs is still in package.json
though nothing imports it (left until a lockfile update).

(the rest: `git show 716b7341`)

### EULA: the indexer starts only once the agreement is accepted (Gemini's review, S-39, in part)

`fae65c5a`, 2026-12-02

The indexer booted on its own thread beside the EULA form, so it read
and indexed the person's files before they had agreed. Its boot now
waits on a gate in eula.rs: at once when the current version is
already on record, else until eula_accept has saved the acceptance.
Decline quits, so it never starts; a new EULA version holds it until
that version is accepted. The window's stores already poll an indexer
that is not up yet, as they do through a slow boot, so the UI needs
nothing new.

Not changed: gating every IPC command on acceptance. Before acceptance
the window shows only the form, so only a compromised page could call
a command then, and such a page could as well after acceptance; the
commands' own checks are what stands against it.

Test (watched failing first: there was no gate): the gate holds a
waiting thread until opened, then lets it through, and stays open. App
library 144 pass; clippy -D warnings clean. The app leg's first-run
project accepts the EULA before every other project runs; it is to be
run at the next closeout to see the gated start end to end. Reviewed
by Claude (simplify, code review, security review) before this push.

### Bug reports: the account name scrubbed where it ends a path too (Gemini's review, S-38, in part)

`780b184b`, 2026-12-02

without_home wrote the account name `<user>` only between two
separators, so it stayed where it ended a path: another drive's
`D:\Users\mike`, a share's `\nas\mike`, `/home/mike.` at the end of
a sentence, a quoted `"D:\Users\mike"`. It now goes wherever it is a
whole path component: after a separator, with nothing glued on after
it. A longer name that only begins with it (`mikey`, `mike_2`) is left
alone. replace_bounded_ignoring_case carries the boundary rule both
uses share; replace_ignoring_case, left unused by this, is gone with its
own three asserts.

Not changed, for the owner: redacting every other local path in full
(`D:\Clients\Acme\payroll.xlsx`, `\corp-nas\hr\...`). Reports keep
paths on purpose, with home and account name taken out, so a report
says what failed, and the person reads every report before pressing
Send. Whether reports should carry no path at all is a product
decision.

Test (watched failing first): the name is written `<user>` at the end
of a drive path, a share, a sentence and a quoted debug path, and
`mikey` / `mike_2` stay. App library 143 pass; clippy -D warnings
clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### Settings import: commands shown whole before they come in, and a failed save undone (Gemini's review, S-37)

`e40836e6`, 2026-12-02

- Importing a settings file with custom commands asked first, but named
  only the programs: `powershell` hid `-EncodedCommand ...`. The
  question now shows each command whole (its name, program and
  arguments).
- settingsStore.flush caught a failed save, said so in a toast, and
  returned nothing, so the import went on to say "Imported settings"
  and the imported values stayed in the app, unsaved, until it closed.
  flush now says whether it saved; an import that was not saved is
  undone in the app, and no success is shown.

Unchanged, and already in place: a custom command's first run with
given arguments asks in a native dialog showing the full command
(command_approvals), so an imported command never runs unasked.

Tests (tests/unit/backup_confirm.test.ts, both watched failing first):
the question carries "powershell -EncodedCommand AAAA"; a save that
fails leaves the theme as it was and shows no "Imported settings".
Unit suite 84 files / 532 tests pass; svelte-check 0 errors (its one
warning is in ColumnHeaderRow.svelte, untouched). Reviewed by Claude
(simplify, code review, security review) before this push.

### Settings: a ceiling on their size (Gemini's review, S-36)

`4c6b58e8`, 2026-12-02

settings_set checked a patch's top-level keys against the allowlist,
but every key under `extras` takes any JSON, and nothing bounded its
size: a patch could store, and send to every window, megabytes.
validate_and_clamp, which every patch's result passes through, now
refuses settings heavier than MAX_SETTINGS_BYTES (4 MiB of JSON). The
real worst case (64 custom commands of 32 arguments, 256 macros) is
about 1.3 MiB. Nesting needed nothing new: serde_json already refuses
past 128 levels.

Test (watched failing first: the 4 MiB string was accepted): settings
past the ceiling are refused, and the defaults pass. App library 142
pass; clippy -D warnings clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### CSV exports: a cell that reads as a formula is made text, and .efu stays raw (Gemini's review, S-35)

`fe7fa10d`, 2026-12-02

A file named like `=HYPERLINK(...)` ran as a formula when a list
exported as CSV (from the app's Export or `freally search --csv`) was
opened in a spreadsheet. The new filelist::write_spreadsheet_field
gives such a field (`=`, `+`, `-`, `@`, a tab or a CR first, and not a
plain number) a leading `'`, which makes it text; both CSV writers use
it. The .efu list keeps write_csv_field's raw fields: Everything reads
them back as names, and Sourcerer imports .efu, never .csv.

Tests (both watched failing first): the CSV export makes `=HYPERLINK(1)`
text and leaves `-5` a number, while the .efu export keeps the name as
it is; `freally search --csv` makes `@SUM(A1).txt` text. freally-rpc
and freally-cli pass every test target (the CLI on Linux, WSL, too);
clippy -D warnings clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Extractors: a blob read to a ceiling without a memory map, and an archive's own name cleaned (Gemini's review, S-34, in part)

`c9e39129`, 2026-12-02

- BlobStore::get mapped the file into memory (unsafe; a file changed
  under the map tears the read) and decompressed it whole, however far
  it expanded: a small tampered blob could fill memory. It now reads
  through zstd's decoder no further than MAX_BLOB_BYTES (256 MiB,
  sixteen times the default text cap) and refuses a blob that goes
  past. memmap2, now unused by this crate, is dropped from it.
- The archive peek cleaned every entry's name of newlines, CR and NUL,
  but wrote the archive's own file name into each line as it was: on
  Unix a name holding a newline wrote rows of its own into the search
  text. It goes through the same sanitize_inline.

Open, recorded for the owner: sevenz_rust2's Archive::read decompresses
an encoded 7z header with no limit, and takes none. The extraction
sandbox's memory watch flags such a blow-up but cannot stop a thread
inside the library. Closing it needs either a bounded parse of the
encoded header's unpack sizes before the read, or a limit in the
library, and test archives this machine cannot make today.

(the rest: `git show c9e39129`)

### HTTPS token fingerprint: say there is no token yet, and what it must be once built (Gemini's review, S-32)

`56270ee2`, 2026-12-02

random_token_fingerprint hashes the clock, not a token: Gemini asked
for the token's BLAKE3 hash instead. There is no token to hash. The
HTTPS server is unbuilt and only records its switch (Live-To-Do row 49,
the roadmap's open decision 28, which waits on the owner), and nothing
mints or writes the network.token the doc comment named.

So this changes no behaviour. The doc comment now says there is no
token yet, and decision 28 in product-roadmap.md now carries what the
server must do when built: mint the token from the OS's randomness,
keep it owner-only, and derive the fingerprint from it with BLAKE3.

### Unix socket: the connected peer checked, not only the path (Gemini's review, S-31)

`ca6956f0`, 2026-12-02

connect() checked the socket path's owner and mode, then connected to
whatever the path named by then: a socket swapped in between was
trusted. The connected stream's peer uid is now checked too
(check_peer, through peer_cred), and a peer that is not this user is
refused.

Not changed: listen()'s bind-then-chmod. A connection made in that
window is refused anyway: accept_authenticated drops every peer whose
uid is not ours, on every accept.

Test (watched failing first: there was no peer check): on a real
listener and connection, our own uid passes and any other is refused.
freally-rpc passes every test target on Linux (WSL); clippy -D
warnings clean on Linux and Windows. Reviewed by Claude (simplify,
code review, security review) before this push.

### Linux journal: the file handle built aligned, and folder watches never through a symlink (Gemini's review, S-29, S-30)

`0d7bca85`, 2026-12-02

- S-29: resolve_dfid_name built the `struct file_handle` in a Vec<u8>,
  which carries no alignment promise, and handed it to
  open_by_handle_at as a struct that needs 4. Rust never dereferenced
  it and the kernel copies it byte-wise, so this was a hazard rather
  than undefined behaviour in Rust, but the pointer was wrong all the
  same. file_handle_buffer now builds it from u32 words (no unsafe), so
  it is aligned for the struct.
- S-30: a folder under the root swapped for a symlink between its type
  check and its inotify watch was watched through the link, outside the
  root. Watches on folders found under the root (the initial walk, and
  folders created later) use the new FREALLY_INOTIFY_SUBDIR_MASK, which
  adds IN_DONT_FOLLOW | IN_ONLYDIR. The root keeps the old mask: a
  root that is a symlink is the user's own choice.

Tests (run on Linux, WSL): the buffer is aligned and laid out as the
kernel reads it (failed first: there was no builder); a subfolder watch
on a symlink to an outside folder is refused while the folder itself is
watched (failed first: the old mask followed the link). The crate's 32
unit tests pass; clippy -D warnings clean.

(the rest: `git show 0d7bca85`)

### Settings › About: the open-source notices are shown in the app, as Help › About shows them (Gemini's review, B-41, part)

`682d74c7`, 2026-12-02

Settings › About opened "THIRD-PARTY-NOTICES.md" with the opener, by a
relative path. That names no file in an installed or a portable copy, so
the notices the licences ask to be shown could not be read from there.
The panel now shows them in place, from the copy built into the app
(xtask third-party-notices writes it), as Help › About already does.

Open from B-41, for the release candidate's wiring check, where every
control is traced to what it drives: Tools › Custom Extractor Manager
opens a dialog never mounted; Edit › Copy/Move to Folder only copies a
summary; the Connect Endpoint dialog connects nothing; Logs & Debug calls
an unregistered export_diagnostics_bundle; File Lists keeps its lists in
the panel's own state only.

Test (watched failing first: the click showed nothing in the app):
Settings › About's notices button shows the notices, their heading
included. UI suite 84 files; svelte-check 0 errors. Reviewed by Claude
(simplify, code review, security review) before this push.

### Watcher: a stop commits what was still queued, a refused batch is counted, and a failing commit backs off (Gemini's review, B-20, part)

`dce08a52`, 2026-12-02

The journal consumer:

- On a stop it committed what it had already applied and dropped what was
  still in its queue: up to the queue's whole capacity of changes lost at
  every shutdown (the app's exit, a watcher restarted for a changed folder
  list). It now drains the queue, applies it, then commits.
- A batch the index would not apply was logged and lost but never counted,
  so index.health's events_dropped said nothing. It is counted now.
- A commit that kept failing was tried again at every poll for as long as
  it failed. It now waits 1 s, doubling to 30 s, and starts over after a
  success.

Open, not done here: renames across a watched root's edge on Windows (a
move out is a delete, a move in needs its metadata), and watcher restarts
racing on the cursor's temp file.

Test (watched failing first: 0 of 50 queued changes indexed): a consumer
started already stopped, with 50 changes queued, indexes all 50.
freally-indexd all passing; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this
push.

### Icons: the shell is asked with COM on the thread, and a bitmap's size is bounded and checked (Gemini's review, B-47)

`4cb1bcee`, 2026-12-02

- icon_for_ext calls SHGetFileInfoW on a tokio blocking worker, which has
  no COM. SHGetFileInfo's documentation requires COM to be initialised
  first, and shell icon handlers can fail or misbehave without it. A guard
  now initialises it (apartment-threaded) for the call, and uninitialises
  only what it initialised: a thread that already has COM another way
  keeps it.
- bitmap_rgba, shared by the row icons and the tiles' thumbnails, trusted
  a bitmap's own size, multiplied it unchecked, and used GetDC's handle
  unchecked. Bitmaps past 2048 on a side are now refused (the shell's
  pictures are an icon or a tile's thumbnail, a few hundred pixels at
  most), the byte count is checked, and an invalid screen context returns
  nothing.
- fonts.rs's family list checks its GetDC handle the same way.

Test (watched failing first: a 4096 x 4096 bitmap was read): such a bitmap
is refused, and a 48 x 48 one is read at its size. The COM requirement is
the API's documented contract; no test observes it. App library tests all
pass; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Index: a rescan forgets under its root whatever the root's case, and asks the disk outside the store's lock (Gemini's review, B-21)

`c3063607`, 2026-12-02

forget_unseen_under, the reconcile after a rescan:

- It called symlink_metadata for every candidate row inside the store's
  iteration callback, which holds the store's lock, stalling every query
  and watcher commit for the length of the walk. The candidates are now
  collected under the lock and the disk is asked after it.
- It matched rows under the root with Path::starts_with, which compares
  exactly. On Windows a root given in other letters (`c:\users\...` for
  stored `C:\Users\...`) matched no row, so a rescan forgot no deleted
  file. On Windows the prefix is now compared without regard to case,
  for the root and the spared paths alike; elsewhere it is unchanged.

Test (watched failing first: 0 forgotten; Windows only): a file indexed
under `...\Files` and gone from the disk is forgotten by a rescan whose
root is the same folder in capitals. The existing reconcile tests pass.
freally-index all passing; clippy -D warnings clean; rustfmt clean. The
lock part has no test that could observe it. Reviewed by Claude
(simplify, code review, security review) before this push.

### Linux journal: FAN_ONDIR is the kernel's bit, and fanotify is asked for folder events (Gemini's review, B-17, part)

`20113f7a`, 2026-12-02

On the elevated (fanotify) Linux path:

- FAN_ONDIR was 0x4000_0000_0000_0000, a bit the kernel never sets.
  linux/fanotify.h defines it as 0x40000000. is_dir_fanotify could never
  recognise a folder's event.
- The mark mask (FREALLY_FANOTIFY_MASK) did not include FAN_ONDIR, so the
  kernel reported nothing that happened to a folder: folders made,
  removed or moved were missed on that path.

Both are fixed.

Open, not done here, needing a Linux test rig: subscribing to FAN_RENAME
on kernels 5.17 and later, and on the inotify path re-rooting the watches
below a renamed folder and scanning folders created or moved in.

Test (watched failing first: the old value): FAN_ONDIR is 0x4000_0000
(and, on Linux, libc's FAN_ONDIR), and the mask asks for folders.
freally-journal-lin's unit tests pass on Windows (22) and on Linux in WSL
(30); clippy -D warnings clean on Linux. Its integration test
realtime_create_modify_rename_delete_round_trip times out in WSL with and
without this change (checked against the previous flags.rs): a failure
that was already there, in this environment.

### Sandbox: the memory ceiling is what an extraction adds, not the whole indexer (Gemini's review, B-23)

`773e059f`, 2026-12-02

The extractor sandbox compared the process's whole resident memory with
the memory ceiling (256 MiB by default). The indexer's own name index,
Tantivy and SQLite cache share that process, so on any machine where they
pass the ceiling, every extraction that ran past one tick (20 ms) was
cancelled as MemoryCeiling.

The sandbox now samples the process's memory when the extraction begins,
and the ceiling bounds the growth from there. Other work running at the
same time still counts, so it is a bound on the process's growth during
the extraction, not an exact share.

Test (watched failing first against the old sandbox: MemoryCeiling with a
5 MB process under a 1 MB ceiling): a slow extraction that allocates
nothing succeeds under a ceiling far below the process's own size. It
lives in its own test file, so it runs in a process of its own. Inside the
crate's shared test process, other tests allocating at the same time
counted too, and it was flaky there. freally-extractors all passing;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify,
code review, security review) before this push.

### Scanner: a scanned file keeps its Windows attributes, so `attrib:` finds it and a cloud-only file is never read (Gemini's review, B-11)

`791d1c6b`, 2026-12-02

The folder scan (walkdir) recorded attrs as the folder bit or nothing,
throwing away every other Windows attribute: hidden, system, reparse
point, offline, recall-on-open, recall-on-data-access. Two things followed:

- `attrib:` queries missed every file the scan had indexed.
- content_hash::readable_here, which keeps hashing away from cloud-only
  files, saw no OneDrive placeholder attributes. A `dupe:content` or
  checksum search therefore opened cloud-only files and downloaded them.

On Windows the scan now records the file's own attributes
(MetadataExt::file_attributes), as the MFT scan and the journal already
do; a folder's include the directory bit. Elsewhere it is unchanged.

Test (watched failing first: the hidden file was recorded as not hidden;
Windows only): a file marked hidden with `attrib +h` is recorded hidden
after a scan, and a folder still has the directory bit. freally-indexd all
passing; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Indexer: `daemon.shutdown` stops the daemon, committing what is pending (Gemini's review, B-10)

`b1b65bd3`, 2026-12-02

The `daemon.shutdown` RPC set an AtomicBool that nothing read, then
answered Ok. The daemon ran on. The app relies on that answer twice:

- On exit it asks its own indexer to stop, then has to kill it after
  two seconds, abandoning what the watchers had applied but not
  committed.
- The updater asks the indexer to stop and, when answered, skips its
  last-resort kill. So the installer launched while freally-indexd.exe
  still held its own executable open.

DaemonState now carries a stop signal (a Notify, which keeps a request
made before anything waits). The handler raises it, and both run loops,
the foreground daemon (main.rs) and the installed one (installed.rs, which
the Windows service runs too), select on it beside the OS's stop signal.
Then they do what they already did on a stop: shut the watchers down,
persist, and flush the property cache. The unread flag and its unused
handle are gone.

Note: the installed service's pipe is reachable by unelevated users on
purpose, so any local user could stop the machine-wide indexer this way.
The updater's design already accepts that, and asks the user first in a
native dialog.

(the rest: `git show b1b65bd3`)

### install-release: an older copy's folder ends with a backslash again, so a sibling app is never closed (Gemini's review, B-48)

`78d30c8d`, 2026-12-02

The installer closes an older copy's freally-ui only where it runs from
that copy's own install folder, matched as a path prefix. The line that
ends each folder with one backslash had lost its backslashes on
2026-11-18: `TrimEnd('') + ''`, a no-op, which is what a shell heredoc
does to backslashes. An older copy at C:\Program Files\Freally therefore
matched C:\Program Files\Freally File Manager\freally-ui.exe, and an
install of Sourcerer force-closed File Manager. The line is
`TrimEnd('\') + '\'` again.

No other PowerShell script in the fleet has the same broken pattern.

Test (watched failing first; a first draft matched the S-27 line further
down, which was already right, and was rewritten to check this line
itself): the older copies' folders line ends each folder with one
backslash. node --test scripts/install-release.test.mjs 4 of 4; the script
parses (PowerShell's own parser, no errors). Reviewed by Claude (simplify,
code review, security review) before this push.

### Thumbnails: tiles near the screen hold their pictures, and an answer redraws only its own tile (Gemini's review, B-38)

`d05578d1`, 2026-12-02

The thumbnail store kept 400 answers and bumped one shared `tick` on each.
Every tile re-read on every answer, and each read moved its entry to
newest. With more than 400 tiles near the screen (Medium thumbnails on a
large display), each answer evicted a picture a tile was still showing.
That tile asked for it again, its answer evicted another, and so on
without end: a busy CPU and IPC traffic while the window sat idle.

- A tile near the screen holds its picture (ThumbnailCell's effect), and
  eviction never takes a held one.
- The answers live in a SvelteMap, reactive per key: an answer redraws the
  tile that asked, not every tile.
- Recency is a plain Map beside it, so reading reorders it without
  redrawing anything. Eviction goes least recently read first, as
  tiles.test.ts pins.

Test (watched failing first: 800 requests for 500 tiles in three rounds,
100 more each round): 500 held tiles, read three more times, are each
asked for once and all kept. tiles.test.ts (read pictures are kept, the
unread go first) passes. UI suite 84 files, 529 tests; svelte-check 0
errors. Reviewed by Claude (simplify, code review, security review) before
this push.

### Results: every search waits for the event listeners before it runs (Gemini's review, B-43)

`c318273e`, 2026-12-02

ensureListeners claimed a pending flag so two overlapping searches would
not both register. But the second caller, seeing the flag, returned at
once, while the first was still registering. Its query then ran before
anything listened for query:batch and query:done. A fast index answered
in that window, its results were lost, and the results stayed loading (at
start-up, the boot search overlapping a deep link or the first
keystroke).

The registration is now one shared promise. Every caller awaits it, it is
still registered only once, and it is cleared when it settles, so a failed
registration is tried again by the next search.

Test (watched failing first: the second caller went on with 0 listeners
registered): two overlapping callers both go on only once both listeners
are in place, and each is registered once. UI suite 83 files; svelte-check
0 errors. Reviewed by Claude (simplify, code review, security review)
before this push.

### Keyboard settings: a filtered command list edits and removes the row shown (Gemini's review, B-44)

`c6cb9007`, 2026-12-02

The Keyboard panel's per-command shortcut list can be filtered. Each row
passed its place in the filtered list to setChord and removeChord, which
index the whole list. So with a filter on, Remove deleted a different
shortcut, and typing into a row changed another. Rows now carry their
place in the whole list, and are keyed by it.

Open, not done here: Gemini also found that the per-command chords and the
three window hotkeys (new, show, toggle) are saved but read by nothing
(neither shortcuts.ts nor hotkey.rs). That is unwired functionality, left
for the release candidate's wiring check, where every control is traced to
what it drives.

Test (watched failing first: removing the shown view.details deleted
edit.copy): filtered to "view", removing its one row leaves edit.copy. UI
suite 82 files; svelte-check 0 errors. Reviewed by Claude (simplify, code
review, security review) before this push.

### Volumes: the auto-include switches save as a top-level volumes_config, and no longer break every Apply after (Gemini's review, B-37)

`0905b123`, 2026-12-02

The Volumes panel's auto-include switches (fixed and removable drives)
patched `{ extras: { volumes_config } }` into the settings. SettingsState
flattens `extras` into the top level, so `extras` is no key of its own, and
settings_set refused the patch: "unknown key `extras`". The page kept
`extras` in its copy of the settings and flushes the whole copy, so every
Apply after a single flip of either switch was refused too, for the rest of
the session.

- The backend accepts `volumes_config` as an optional top-level key, as it
  does `window_size`. daemon_payload already reads it from the flattened
  extras and tells the indexer.
- The panel reads and writes a top-level `volumes_config`.

Tests (both watched failing first): a patch may set volumes_config, extras
is still refused, and the indexer's payload carries both auto-include
choices (Rust); flipping the fixed-drives switch leaves a top-level
volumes_config and no extras key (UI). App library tests all pass; clippy
-D warnings clean; rustfmt clean; UI suite 81 files; svelte-check 0
errors. Reviewed by Claude (simplify, code review, security review) before
this push.

### Quick Look: Space, Escape and the arrows work with focus inside the panel (Gemini's review, B-40)

`f20430fd`, 2026-12-02

The Quick Look panel stopped every keydown from bubbling. Its keys are
handled on the window (handleQuickLookKey: Space toggles, Escape closes,
the arrows step). So once a control inside the panel had focus (after any
click on it), none of them did anything, and the panel could not be closed
or stepped from the keyboard.

Quick Look's own keys (Space, Escape and the four arrows) now go on to the
window's handler; every other key is still stopped at the panel, so the
app's other shortcuts stay out of it.

Test (watched failing first: no key reached the window): with Quick Look
open, Escape, Space and ArrowDown pressed inside the panel reach the
window, and a letter does not. UI suite 80 files, 525 tests; svelte-check 0
errors. Reviewed by Claude (simplify, code review, security review) before
this push.

### Keys: a text field keeps its own undo, cut, copy, paste and select all; Ctrl+Shift+digit works (Gemini's review, B-39)

`fcb68682`, 2026-12-02

The window-wide key handler ran the app's binding for any matching key,
wherever the focus was:

- Ctrl+Z typed in the search box or a dialog's field ran edit.undo, which
  undoes the last delete or rename on disk, instead of undoing the typing.
  Ctrl+X, C, V and A likewise went to the results instead of the field. In
  a text field (input, textarea, select, contenteditable), those six
  editing commands (undo, redo, cut, copy, paste, select all) now belong
  to the field. Every other shortcut still works from a field.
- Digit bindings compared ev.key with "1", but with Shift the key is "!"
  (and "@", "#", "^"), and ev.code is "Digit1". So Ctrl+Shift+1/2/3/6 (the
  thumbnail sizes and Details view) never fired. A digit binding now also
  matches by its key's place (ev.code).

The decision is one function, claimsKey, which the handler calls.

(the rest: `git show fcb68682`)

### Options: Restore Defaults resets only what its panel shows, and Apply waits for the indexer's own settings (Gemini's review, B-45)

`eb360503`, 2026-12-02

Three faults in the Options dialog's store, the fleet's reference for
Restore Defaults / OK / Apply / Cancel. Each changed what the indexer
holds:

- Restore Defaults on Indexes (index_core) ran volumesStore.reset(), which
  writes to the indexer at once, with no Apply: every volume was set to
  not indexed. It now restores the index core's settings, as
  settingsStore already maps it.
- Restore Defaults on File Lists ran foldersStore.reset(), which removes
  every watched folder from the indexer at once. File Lists' choices are
  the panel's own, saved as it acts; its Restore Defaults no longer
  touches any shared store.
- openDialog snapshotted the daemon-backed stores before their unawaited
  hydrate() calls had loaded anything. Cancel then put back what was
  there before loading, and an Apply right after opening flushed those
  lists over the indexer's own, writing the built-in exclude rules over
  the user's. Each store now snapshots once it has loaded, and Apply
  waits for the loading to finish.

(the rest: `git show eb360503`)

### Properties: a dangling link keeps `broken-link`, and only a password failure makes a 7z encrypted (Gemini's review, B-30, B-31)

`cbf8d143`, 2026-12-02

B-30. The symlink pass records BrokenLink and LinkTarget before the file's
own format reader runs. A dangling link named like a known format
(`photo.jpg -> gone`) was then handed to the JPEG reader, whose NotFound
discarded the whole map, so `broken-link:yes` missed every dangling link
with a known extension. A broken link now stops there: it has nothing else
to read.

B-31. sevenz() marked any 7z it could not read as EncryptedArchive, so
`encrypted-archive:yes` found every broken, truncated or misnamed `.7z`.
Only PasswordRequired and MaybeBadPassword say encrypted now; any other
read error is Malformed, which keeps the file's other properties and
records no encryption. With AES built in (the crate's default), an archive
whose header is encrypted still answers PasswordRequired to the empty
password, and so is still found.

(the rest: `git show cbf8d143`)

### Email: each MIME part starts with no encoding, so a plain part after a base64 attachment is read (Gemini's review, B-26)

`28e26bf4`, 2026-12-02

The .eml extractor recognised part headers without tracking the boundary
string, so nothing marked where a part ended. A part's
Content-Transfer-Encoding carried into the next one: a text/plain part
that declares none (7bit, the default) after a base64 attachment was read
as base64, failed to decode line by line, and its whole body was dropped
from the index.

The extractor now collects every boundary= parameter (top-level or part
headers, folded continuation lines included). At each `--boundary` line,
and at the closing `--boundary--`, it starts the next part with no
encoding and no skipping. Boundary lines are no longer indexed as body
text. Left as it was: a message whose top level is a single attachment
(Content-Disposition at the top); its non-text Content-Type already skips
its bytes.

Test (watched failing first: the body missing): a multipart message with a
base64 PDF attachment and then a text/plain part without an encoding
header indexes the text and not the attachment's bytes. freally-extractors
all passing; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Extractors: JSON and YAML reach the structured extractor, and files matched by their first bytes are read (Gemini's review, B-24, B-25)

`df7753d3`, 2026-12-02

B-24. default_pipeline registered the code extractor ahead of the
structured one, and the first match wins. The code extractor claims .json
and .yaml, so the structured extractor's JSON/YAML flattening never ran in
the app. It is now registered first. Its parser cannot read JSON with
comments (.jsonc), JSON5, NDJSON or a broken file, which the code
extractor had indexed as text, and failed them as Malformed. A parse
failure now keeps the file's text instead, so nothing indexed before is
lost. The test `rejects_invalid_json` pinned that Malformed error, which
production never reached (the code extractor took the file first). It
becomes `invalid_json_keeps_its_text`.

B-25. The structured and archive extractors' `matches` accept an
extensionless file by its first bytes, but their `extract` looked for its
kind again with no bytes (`detect(path, &[])`), so such a file was always
refused as Unsupported. Both now detect from the file's first bytes: the
structured extractor from the buffer it reads anyway, the archive
extractor by reading MAGIC_HEAD_BYTES.

(the rest: `git show df7753d3`)

### TUI: the terminal is given back on a setup failure, a panic, and SIGTERM (Gemini's review, B-16)

`38471d38`, 2026-12-02

`freally tui` could leave the user's shell in raw mode with the alternate
screen up:

- Screen::enter turned raw mode on and then entered the alternate screen;
  if that failed, no Screen existed to drop, and raw mode stayed on. The
  Screen now exists from the moment raw mode is on, so its Drop gives the
  terminal back whatever fails after.
- Release builds set panic = "abort", which runs no Drop. A panic hook,
  installed once and chained to the existing one, gives the terminal back
  first while a screen holds it. Hooks run before the abort.
- SIGTERM ended the process without running Drop. On Unix it now ends the
  loop as Escape does, which drops the screen.

Giving back happens once (an atomic flag shared by Drop and the hook).

No automated test drives a real terminal, so none was watched failing.
Checked: freally-cli builds and its tests pass on Windows; clippy -D
warnings is clean on Windows and on Linux (WSL), the Unix SIGTERM path
included; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### RPC: a notification stream ends with the connection and never on a lag (Gemini's review, B-14, B-15)

`ce79e87c`, 2026-12-02

NotificationStream::next, which the app's event forwarder, `freally
search` and `freally tui` all read:

- B-15. Its broadcast channel lives as long as the ClientHandle, so it
  never closed when the indexer went. A search waiting for its next batch
  waited for good, and the TUI's "the indexer closed the connection"
  branch was unreachable. The stream now also watches the connection's end
  (the same signal as ClientHandle::closed) and returns None once it ends,
  after delivering what had already arrived (biased select).
- B-14. After one Lagged it retried once, and a second Lagged in a row
  (a burst of query batches) returned None, ending the app's event
  delivery for the rest of the session. It now loops over any number of
  lags, logging what was dropped, and ends only on Closed or the
  connection's end.

`freally search` reports an indexer gone mid-query as an error instead of
printing a short result as complete. The app's forwarder ends with its
connection; each new connection already starts a new one (its comment is
corrected).

(the rest: `git show ce79e87c`)

### Search: `similar:` refuses a checksum, counts its total, and reads phonetic names (Gemini's review, B-36)

`50cc5b2a`, 2026-12-02

The similarity route (execute_similar) branches off before the rest of
execute:

- It ran before checksum terms are collected and has no whole-set pass of
  its own, so `similar:foo sha256:...` handed the checksum node to the
  per-row matcher: a debug assertion, and in a release build a silent
  miss. A checksum beside `similar:` is now refused with a typed error
  (ChecksumWithSimilar), as the dupe family already is (DupeWithSimilar).
- It never set stats.total_matches, so the UI showed 0 matches. It is now
  the count before the limit.
- Its text terms skipped the phonetic reading the main route's eval_full
  matches, so `similar:文件 wenjian` found nothing. They read it now.

Note: tests/smoke/build_07_similar.rs, the similar smoke suite, is included
by no crate (no #[path] re-export), so it does not run. These tests live in
freally-query/tests/wiring.rs, which does.

(the rest: `git show 50cc5b2a`)

### Plan cache: a query two threads planned at once is listed once (Gemini's review, B-34)

`ce9e32e4`, 2026-12-02

PlanCache::get_or_plan lets go of its lock while it parses and plans a
miss. Two threads missing on the same query both stored it: the map kept
one entry, but the recency list got the key twice. When the older copy
rotated to the front, eviction removed the live plan along with it,
leaving a dangling slot in the list and evicting a hot query early.

The store step (now `remember`) touches a key that is already there
instead of listing it again. (`plan` ignores its options, so keying the
cache by the query text alone stays sound.)

Test (watched failing first: the key listed twice): a query stored a
second time is listed once, and the live plan survives the next query's
eviction pass. freally-query all passing; clippy -D warnings clean; rustfmt
clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Search: wildcards take any letter, fold accents as names do, and follow Match Case (Gemini's review, B-33, B-35)

`e7c9c0d0`, 2026-12-02

B-33. wildcard_to_regex put a backslash before every character that was not
an ASCII letter or digit. The regex engine refuses `\é` and `\日`, so a
wildcard with any non-ASCII letter (`*café*`, `日本語*.txt`) was a parse
error. Literal characters are now escaped with regex::escape. That alone
was not enough: with Match Diacritics off (the default) the name is matched
with its accents folded (`cafe menu.pdf`) while the wildcard still said
`é`, so `*café*` still found nothing. normalize_node now builds the
wildcard again from what was typed, folded the same way the name is.

B-35. The wildcard was always compiled with `(?i)`, so Match Case did
nothing for it: `Report*.txt` found `report2.txt` with Match Case on. The
parser now compiles it as written, and normalize_node builds it ignoring
case only with Match Case off, as it already did for regexes. Under Match
Case the lowercased name pre-filter is already skipped and the real name
is matched after hydration, so case-sensitive wildcards are safe on every
path.

(the rest: `git show e7c9c0d0`)

### Properties: no NaN or infinity reaches the cache, and a cache file it cannot read starts empty (Gemini's review, B-29)

`be76c677`, 2026-12-02

A huge EXIF ApertureValue made 2^(Av/2) infinite, and Matroska floats can
be NaN or infinite. JSON has no such numbers: serde_json wrote them as
`null`, and PropertyCache::open then failed on every later start, because
the cache could not read the file it had written itself.

- PropertyMap::insert does not record a float that is not finite. That one
  guard covers EXIF, video, and every later extractor.
- PropertyCache::open treats a file it cannot parse (cut short, or holding
  that `null`) as an empty cache and says so in the log. It already
  discards a file from an older schema the same way. The file is rewritten
  on the next save; it is the cache's own.

Tests (both watched failing first): infinite and NaN floats are not
recorded and a finite one is; a cut-short cache file opens empty.
freally-properties 188 of 188; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this
push.

### Audio analysis: the time budget is a deadline per packet, no thread per file, and the caller's cancel flag stays theirs (Gemini's review, B-28)

`c715b926`, 2026-12-02

Every analysis with a time budget (the cache's default is 5 s) spawned a
detached supervisor thread that slept in 50 ms ticks:

- The spawn ended in .expect(), so a bulk analysis under a thread limit
  could take the daemon down.
- Each file's thread lived up to 50 ms after a quick decode.
- On timing out it flipped the caller's own cancel flag, so one slow file
  cancelled every other analysis sharing that flag.

The decode now checks the deadline once per packet, beside the cancel
flag, and gives up as Cancelled, as before. There is no thread, and the
caller's flag is left alone.

Test (watched failing first: the shared flag was set): a spent budget
returns Cancelled and leaves the caller's flag false. The existing budget
tests (a long decode aborts, a quick one completes, the waveform keeps its
budget) still pass. freally-audio 61 of 61; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### Audio preview: a WAV header that cannot hold the rate is refused, and the WAV never lies about its length (Gemini's review, B-27)

`6aa25e1b`, 2026-12-02

decode_to_wav, which turns an AIFF into the WAV the preview plays:

- The byte rate (rate x channels x 2) was computed unchecked. A header
  with a sample rate near u32::MAX overflowed it: a panic in a debug
  build, a wrong header in a release one. A rate of 0 or one past a WAV's
  range is now refused.
- A WAV states its lengths in u32. A max_bytes above that would truncate
  them. The limit is now held under u32::MAX.
- A run of damaged packets was skipped without end. A thousand in a row
  now gives up with the decode error.
- A decoder asking to be reset (ResetRequired) failed the conversion. It
  is now reset and the conversion goes on.

Test (watched failing first: "attempt to multiply with overflow"): an
AIFF with a sample rate of u32::MAX is refused. freally-audio all passing;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Search: a whole-word match with an empty needle never splits a character (Gemini's review, B-32)

`192693e6`, 2026-12-02

whole_word_contains stepped past each rejected match by the needle's first
character, or one byte when the needle was empty. An empty quoted literal
(`""`) with whole word on matched at 0 in a name starting with a multi-byte
letter (`日本語.txt`), and the next search began one byte into that letter:
a panic in the query engine.

The step is now the length of the character at the match: the needle's
first, or for an empty needle the name's own there; at the end of the name
the search stops.

Test (watched failing first: "start byte index 1 is not a char boundary;
it is inside 日"): an empty needle over a CJK name is no match and no
panic; between two non-word characters it is a match; multi-byte needles
still match whole words only. freally-query all passing; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Rename: a case-insensitive replace no longer panics on, or skips, names with shifting case folds (Gemini's review, B-13)

`4ef9b6b5`, 2026-12-02

replace_literal with ignore_case matched on a lowercased copy of the name
and sliced the original at the copy's offsets. Unicode case folding can
change byte lengths: `İ` grows by a byte and the Kelvin sign `K` shrinks
by two. When the changes cancelled out (`İİaK`), the length guard let it
through, the offsets landed inside a character, and slicing panicked,
taking down the batch rename. When they did not cancel, the guard fell
back to an exact-case replace, so a case-insensitive rename silently found
nothing in any name with an `İ`.

It now matches the escaped literal with a case-insensitive regex on the
name itself and inserts the replacement literally (NoExpand, so `$` stays
`$`). The untouched parts keep their casing.

Test (watched failing first: the panic "end byte index 6 is not a char
boundary; it is inside K", and the skipped replace): the Kelvin-sign name,
an `İ` name, and a replacement holding `$1`. freally-rpc all passing; clippy
-D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Index: a rescan adds no duplicate documents (Gemini's review, B-2, partly)

`50881ee1`, 2026-12-02

The daemon's folder rescans and rebuilds feed the bootstrap path, which only adds
search documents (no delete first: right for a first scan onto an empty index) and
then replays them into the database. On an index that already held the files, each
rescan added every document again, multiplying search hits and growing the index.
bootstrap_apply now deletes each document's old copy first when the index is not
empty; a first scan keeps the add-only fast path.

Left in the handoff: the name index's growth on rebuilds (it is upserted, and whether
upsert leaves tombstones needs its own look).

Test: one file bootstrapped twice leaves one document (watched failing first: 2);
freally-index 75 of 75; freally-indexd green; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Index: a rename over an indexed file replaces it (Gemini's review, B-1)

`88d90a15`, 2026-12-02

An atomic save (write a temporary file, rename it over the original) reached the
index as a rename onto a path it already held. The rename's UPDATE hit the
UNIQUE(file_id) constraint, and the error aborted the whole batch: every other event
in it was lost and the search index drifted from the database. The replaced file's
row, search document and name-index entry now go first, as a delete would take them.

Test: the atomic-save rename lands and leaves one row with the new size (watched
failing first: "UNIQUE constraint failed: files.file_id"); freally-index 74 of 74;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Linux and macOS journals send Windows attribute bits, as the index reads them (Gemini's review, B-3)

`abe5fbba`, 2026-12-02

The index reads a file's `attrs` as FILE_ATTRIBUTE_* bits (directory 0x10, reparse
0x400, read-only 0x1, hidden 0x2, system 0x4, …), and its own comment says every
subscriber projects onto them. The Linux and macOS subscribers sent the raw Unix mode
instead, so a plain rw-r--r-- file read as System (the other-read bit is 0x4), a
directory never read as one (folder sizes and counts), and the attribute filters were
wrong. windows_attrs projects a mode and a name: directory 0x10, link 0x400, no owner
write 0x1, a leading dot 0x2. Each crate has its own copy, as each has its own events.

Tests: the projection test watched failing first, and runs on every OS; both crates
compile and pass clippy -D warnings for their own OS here (x86_64 Linux, x86_64 macOS);
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before this
push.

### Audio analysis: the sample buffer grows with the stream (Gemini's review, B-5)

`3ec592b5`, 2026-12-02

The analyzer sized its SampleBuffer once, from the first decoded packet, and copied
every later packet into it; a stream whose blocks vary in size (FLAC may) panicked
in the copy as soon as a packet outgrew the first. The buffer is now made afresh
whenever a packet needs more samples than it holds or arrives with another signal
spec.

No red test: it needs a variable-block-size file, which nothing on this PC can encode;
freally-audio's 59 tests green (same results on fixed-block files); clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### Sourcerer: five of Gemini's critical bugs, panics and an OOM in file readers (2026-12-02)

`863bd5e6`, 2026-12-02

- B-6: an 8-byte EBML number (Matroska/WebM) shifted 0xFF by 8: a panic in a debug
  build, and in release the marker bit stayed in the value. The mask is now 0 there.
- B-7: a SQLite row peek was cut at a byte count, which panics inside a multi-byte
  character; it is cut on a character boundary.
- B-8: a .lnk whose link-info offset points past the end underflowed
  `b.len() - (info + offset)` and panicked; such an offset is now ignored.
- B-9: an MP4 box claiming a 64-bit size overflowed `at + size` (and the walk's
  `at + 8`), and an extended-size box smaller than its own 16-byte header passed the
  check meant for 8. Both are refused now.
- B-4: the preview's text fallback read the whole file into memory to look at its
  first 4 KiB; it reads 4 KiB. (No red test: the result is the same, only the memory
  differs.)

Tests: B-6, B-8 and B-9 watched failing first (each a panic at the line named); B-7's
red was its missing helper; freally-properties 186 of 186; the UI crate's preview tests
green; clippy -D warnings clean in both workspaces; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### install-release.ps1: no uninstaller runs elevated unless it is what it says (Gemini's review, S-27)

`3353494f`, 2026-12-02

The elevated half removes older copies through their uninstall keys, HKCU's included,
which any process of the user can write: it ran that key's QuietUninstallString as
Administrator, and put the key's name straight into `msiexec /x`. Now an MSI product
code must be a GUID, and an NSIS uninstaller must lie inside the copy's own install
folder under Program Files; anything else stops with the script's usual "remove it
from Settings, Apps" instruction.

Tests: scripts/install-release.test.mjs 3 of 3 (the new pin watched failing first);
the script parses; the two checks exercised on a real Program Files path and a fake
product code. Reviewed by Claude (simplify, code review, security review) before this
push; the review caught $home, PowerShell's read-only automatic variable, before it
shipped.

### A custom command's approval covers its arguments (Gemini's review, S-14)

`89ca4a90`, 2026-12-02

The native "Run this program?" approval was remembered per program, so once the user
approved powershell.exe (or python.exe) for one command, the webview could rewrite
that command's arguments through settings_set and run anything with no new prompt.
An approval is now the program and its arguments, exactly as the prompt showed them.
Approvals saved before this read as none (a new field), so each command asks once
more: fails closed.

Test: new arguments ask again (watched failing first); the approval tests 8 of 8;
clippy -D warnings clean for the Tauri crate; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### A trusted extractor runs only as the user trusted it (Gemini's review, S-6)

`b8de48f6`, 2026-12-02

Trusting a WASM extractor flipped a flag and nothing more, so a sidecar changed on disk
afterwards still ran as trusted; the hash the UI shows (last_blake3_hash) is refreshed
from disk, so it could not serve; and Module::from_file reopened the file after any
check. Trusting now records the sidecar's hash (trusted_blake3_hash, cleared when
untrusted), and run_for_entry reads the sidecar once (at most 64 MiB), checks those
bytes against it, and compiles exactly those bytes. A changed sidecar is refused as
Modified until the user trusts it again; an extractor trusted before this change asks
to be trusted once more.

Test: a trusted sidecar passes the check, and the same module with a section appended
is refused, even after refresh_hashes (watched failing first); freally-extractor-host
all green; freally-indexd builds; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### More security fixes from Gemini's review, each checked in the code first (2026-12-01 night)

`6e3f08d0`, 2026-12-01

- S-7: XLSX cells are streamed (calamine's cell reader) instead of loaded as a range:
  one cell at A1 and one at XFD1048576 asked for 549 GB and aborted the indexer (the new
  test watched that abort first). Output unchanged: same lines, same row-major order.
- S-9: an untrusted SQLite file is opened with trusted_schema = OFF and a 1 MB value
  limit, besides read-only (rusqlite's "limits" feature).
- S-8: disagreed after testing: serde_norway already refuses a "billion laughs" alias
  bomb, in milliseconds. The test stays, so that cannot regress.

Tests: the two changed crates' tests green (extractors 126 + 17 + 16, properties 180);
clippy -D warnings clean; cargo fmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Security fixes from Gemini's review, each checked in the code first (2026-12-01 night)

`5e0f1dcb`, 2026-12-01

Critical:
- S-1 (mitigated): the SYSTEM service's text preview opens only a local-drive path (a
  \host\share path made SYSTEM authenticate to another machine) and reads no further
  than its cap (a multi-GB file was read whole into the service's memory first). The
  cross-account read itself, an Authenticated-Users pipe with no impersonation, stays
  TASK-102 in the roadmap, as its own comment says.
- S-2: elevating the Linux indexer to root takes an administrator's password from the
  active local session only (it took any user's own password, from SSH too, for a root
  fanotify watcher that sees every account's files).
- S-3: the USN record walk ends on a record too short for its version and refuses a V2
  record shorter than the V2 header (a panic and an out-of-bounds read).
- S-10: a WOFF's tables inflate within one 64 MiB budget for the whole font; a claimed
  4 GiB table was allocated up front and aborted the indexer.
- S-11: an xz control member inflates through a writer that stops at the cap, as gzip
  and zstd already did, instead of inflating whole and truncating after. The rpm header
  maths cannot overflow on the 64-bit targets the app ships for: no change, reason in
 …

(the rest: `git show 5e0f1dcb`)

### Oscillate is now Freally Wavelyne: every mention renamed, the shared kits re-synced from Freally Bugs, the docs site rebuilt with its translations re-keyed (owner, 2026-12-01)

`5456eddd`, 2026-12-01

## 2026-11

### Build 8 closeout · the changelog's Fixed: exports and imports in Options

`76ede4f1`, 2026-11-22

0.28.0's changelog says what record 93's fix (3dc1319) gives a person:
Export and Import settings, Export and Import bookmarks bundle, and the
File List Editor... said they were not allowed and did nothing; each now
saves or opens the file picked. The block in the 17 other site
languages, with each language's own names for the buttons and panels
(from its freally.ftl). Site current, 45 of 45.

### The Build 8 closeout · steps 1-2: reviewed in slices, every finding fixed

`a6b75ea8`, 2026-11-22

/simplify, /code-review and /security-review by this session, slice by
slice, all three on a slice, its fixes, then the next (never agents):

- A, the store (freally-index): a file there but unreadable for a
  reason other than its content (held by another program at start, a
  permission), or unreadable and impossible to set aside, opened as an
  empty store, and the next edit wrote a fresh file over the person's.
  Such a store now refuses every edit, saying why
  (AnnotationError::Unavailable), and leaves the file alone. Test,
  watched failing: a_store_that_cannot_be_read_refuses_every_edit_and_
  is_left_alone.
- B, the query: no finding; the known limit stays recorded (a bare
  tag: on a very large index reads every row; a seed from the store's
  own paths is the follow-up).
- C, the indexer's and the shell's commands: no finding (personal data
  refused on a shared daemon; bounds at the store).
- D, the interface: one simplification (the store's hydrate and
  refresh share one load); no security finding (notes and tags drawn
  as text, a collection's name can never close its search).
- E, the tests and the spec: no finding.

### The Build 7 closeout · steps 1-2: reviewed in slices, every finding fixed

`9736c5b4`, 2026-11-22

/simplify, /code-review and /security-review by this session, slice by
slice, all three on a slice, its fixes, then the next (never agents):

(the rest: `git show 9736c5b4`)

### The one closeout · steps 1-2: Builds 5, 5.9 and 6 reviewed in slices, every finding fixed

`8a7f1f4b`, 2026-11-18

The owner, 2026-11-18: "do not do 2 closeouts, only need to do one they
are both the same for the most part". Builds 5, 5.9 and 6 (and Build
4's last steps) close in one closeout, tagged v0.26.0 only.

The reviews, by this session itself, all three (/simplify,
/code-review, /security-review) on a slice, its fixes, then the next:

(the rest: `git show 8a7f1f4b`)

### Build 4 · TASK-012 steps 1-2: the rest of Build 4 reviewed in slices, every finding fixed

`a6e95a79`, 2026-11-18

Steps 1 and 2 ran on 2026-11-17 over v0.23.2..4751918 (1134050,
4751918). Build 4's work after them (TASK-004's Linux fixes, TASK-031C's
app-leg work and its fixes, the restart test) was reviewed on 2026-11-18
by this session itself, in four slices: all three reviews (/simplify,
/code-review, /security-review) on a slice, its fixes, then the next.

(the rest: `git show a6e95a79`)

### Build 4 · TASK-031C: eleven more features on the app leg, and the bugs they found

`5ef03b4f`, 2026-11-17

The release app over CDP, a spec per feature (coverage list 36 → 47):
bookmarks, Add to Filters, History's Clear Now, bulk rename with Undo
and Redo, Options › Folders, the index tools, Index Health, Edit ›
Advanced's copies and the result menu's on the real clipboard (the
owner's text put back), the regex builder, and View hits in context.
21 more bridge commands driven; 34 left, each listed with why.

(the rest: `git show 5ef03b4f`)

### Build 4 · TASK-012 step 2: /code-review + /security-review, every finding fixed

`47519180`, 2026-11-17

Both reviews over v0.23.2..HEAD and the working tree. Every finding
fixed with a test watched failing first (Live-To-Do records 32-38).

Security (record 32; confirmed by a second, independent reader):
- A shortcut's target is checked only when Windows would read it as a
  local path. The guard refused `\\host` and `//host` alone; Windows
  reads any two leading separators as UNC, so `\/host\share\x` (in a
  `.lnk`, a `.desktop` or a symlink) got past it, and indexing it
  offered the user's NTLM credentials to that host with no click. Two
  separators in any mix are now refused everywhere (`link.rs`, tested
  against 127.0.0.1 so the test reaches no other machine).

(the rest: `git show 47519180`)

### Build 4 · TASK-005, TASK-010, TASK-011A: the app leg over CDP, green on the release app, and the bugs it found

`e30190d5`, 2026-11-17

TASK-005: `npm run test:e2e:app` (scripts/e2e-app.mjs), Freally MIDI Master's
way: the release app, built with the e2e doors and again without them (no
door ships), started portable on a scratch Data/ over WebView2's CDP,
driven by Playwright through every feature in e2e/app/coverage.json (36,
27 s), the guard on every test (console errors, exceptions, banners, failed
bridge calls, the app's own faults), every bridge command driven or listed
with why (59 listed, TASK-031C's), the owner's own folders checked untouched.
The door to the opener and the dialogs answers on the bridge's own wire
(ipc.localhost) and proves itself before any test runs: the in-page door
could not hold, Tauri's invoke is read-only, and Help opened the browser.

(the rest: `git show e30190d5`)

### Fixed: Help → About said "Version 0.19.84"

`67468fd9`, 2026-11-16

Found 2026-11-16, under the owner's word to fix whatever in the app does not
work: the About dialog wrote its version as a constant, four releases behind
what shipped (the app is 0.23.2). Settings → About already read the running
process, and its comment says the constant there had drifted; the dialog
kept its own.

The dialog now asks the running process (app_environment: the version the
installer and the updater have, from tauri.conf.json) and says nothing it
was not told: "Version …" while it asks, and if the asking fails.

Tests (about.test.ts, 3), all three watched failing on the old dialog: the
version reported is the one shown; nothing is said before the answer or
after a failure; the component writes no version of its own.

### The contact is freallyproducts@gmail.com: package authors, the licence, the bug-report mailer

`8069090c`, 2026-11-16

The owner's fleet instruction of 2026-10-06. Committed as found; the gate
that keeps it so is Build 4's TASK-003.

## 2026-08

### fix(properties): `broken-link:` declines a Windows target read from Unix

`092b863d`, 2026-08-23

`C:\Program Files\App\app.exe` is one opaque component to a Unix `Path`
— not absolute, not multi-part — so `mark_broken`'s `looks_like_a_path`
guard rejects it and the property is left unset. The test asserted the
Windows answer on every platform and failed the moment this crate first
reached a Linux runner.

Unset is the right answer, not a gap: a `.lnk` read off a mounted share
names a path on the machine it belongs to, and "I cannot resolve this
from here" is not "this link is broken". The test now says so per
platform, with the reasoning next to it.

## The blind spot, closed for Rust

The last commit fixed a non-Windows clippy failure by pushing and
watching. That is a slow way to find out, and it only found the first
error — CI cancels the run. Docker settles it locally instead:

    docker run --rm -v "$PWD:/w" -w /w rust:1.97-bookworm bash -c \
      'export PATH=/usr/local/cargo/bin:$PATH; export CARGO_TARGET_DIR=/tmp/t; \
       cargo clippy --workspace --all-targets --locked -- -D warnings && \
       cargo test --workspace'

(the rest: `git show 092b863d`)

### fix(properties): the two verdict words are dead code off Windows

`59f15b87`, 2026-08-23

`STATUS_VALID` and `STATUS_INVALID` are reachable only through
`WinVerifyTrust`, so on macOS and Linux the `lib` target has no user for
them and `-D warnings` fails the build. The tests assert all four
spellings on every platform, which is why `--all-targets` locally on
Windows says nothing.

Allowed rather than `#[cfg(windows)]`-gated: someone reading on macOS to
find out what `signature:` can return should see the whole vocabulary in
one place, including the two values their platform does not produce.

This is the platform blind spot 27724de recorded, hit a third time.
Local CI cannot see it — cross-compiling the workspace needs a C
toolchain for `libsqlite3-sys` and `zstd-sys` that this machine does not
have, so `cargo clippy --target aarch64-apple-darwin` fails in the build
scripts before it ever reaches our code. The check that would catch it
is a non-Windows runner, which is what CI is for.

### fix(updates): read `answered` on every platform, not just Windows

`5d94e3ec`, 2026-08-22

`shutdown_daemon` assigned `answered` unconditionally and read it only
inside the `#[cfg(windows)]` block that decides whether to fall back to
`taskkill`. On Windows that compiles clean; on macOS and Linux it is
`unused_variables` + `unused_assignments`, and `src-tauri` builds under
`-D warnings`, so both legs failed while local CI was green.

The value is now logged on every platform — which it should have been
anyway, since it is the line that explains a stuck update after the
fact — and the `Ok(_) => answered = true` match collapses to
`asked.is_ok()`.

Why local CI missed it: `apps/freally-ui/src-tauri` is excluded from the
workspace, so it is the one crate a Windows-only local run cannot check
for the other two platforms. `scripts/docker/bench-linux.Dockerfile` now
carries the Tauri Linux build deps so `cargo clippy` over that crate can
be run against ubuntu:22.04 before pushing. It also needs
`libdbus-1-dev`, which is absent from `ci.yml`'s apt list because the
GitHub runner image already provides it.

### fix(trash-undo): move display_name in with its only caller

`0d4d0e07`, 2026-08-21

`-D warnings` failed the macOS leg: `display_name` sat at module level but
`select_restorable` is its only caller, and that lives in the `#[cfg]` half
that does not exist on macOS. Windows and Linux compiled it fine, so the
local gate could not see it — this is the class of thing the two hand-written
cfg predicates in this file were already flagged as risking.

Moved into `mod supported` alongside its caller, with its two tests. The
macOS build now has exactly one item at module scope: the stub, which is
re-exported and used.

### Build 4 close-out: handoff §2 cleared, six roadmap tasks, four bugs

`66e51296`, 2026-08-21

Closes every item the 2026-08-19 handoff left open, plus the six
lowest-numbered unticked roadmap tasks. Four bugs surfaced while doing
it, three of them hidden behind a skipped test or a wrong note.

Bugs found and fixed

* The Index Health panel pegged the main thread. Its $effect called
  indexHealthStore.start(), which ran refresh() inline; refresh()
  derived `loading` from `health`, a *read* of reactive state, so the
  effect subscribed to the store it was starting. Every answer re-ran
  the effect, whose cleanup stops the poller and whose body restarts
  it, so the panel polled as fast as the RPC could answer instead of
  every 2s. Shipped since M13, invisible because 08-index-health was
  test.fixme. refresh() now reads no reactive state.

* `freally index pause` and `resume` were no-ops that printed success.
  Each sent one unrelated settings key — pause sent a field nothing
  read at all. Implemented against volumes.update/monitor_changes, the
  mechanism their own comment had described as unavailable.

(the rest: `git show 66e51296`)

### v0.23.1: Build 4 groundwork closed out, and the fixes it found (#29)

`b9866195`, 2026-08-19

Four faults that shipped silently in v0.23.0 — the Search menu match-mode flags, settings never persisting, Escape closing no dialog, and Match Case returning nothing — plus the per-OS clippy debt and the CI/local timed-budget divergence found while closing them.

Full detail in docs/CHANGELOG.md [0.23.1].

## 2026-07

### fix(test): stop the magic-moment budget measuring the CI runner (#24)

`a9b6174b`, 2026-07-10

magic_moment_realistic_query_under_budget failed on macOS at 4097 us against a
4000 us ceiling — a 2.4% overshoot — on #23, a pull request that changed one HTML
file and no Rust at all. It timed a single round and asserted on the mean.

A wall-clock budget measured once on a shared runner measures the runner, not the
parser: another job's compile steals a core mid-round and inflates the mean, and
the assertion had no headroom to absorb it.

Both magic-moment tests now take the fastest of five rounds. Interference can only
make a round slower, never faster, so the minimum is the closest thing to an
uncontended measurement available without dedicated hardware. A parser that
genuinely regressed past the ceiling blows every round, so the assertion still
bites — verified by lowering the ceiling to 100 us, which fails and names the real
figure (`took 697 us/iter (best of 5) — exceeds 100 us`).

(the rest: `git show a9b6174b`)

### fix(release): the updater served Windows an MSI it cannot install over (#22)

`374c41fe`, 2026-07-10

latest.json's `windows-x86_64` key is the one the updater reads, and it pointed at
Freally.Sourcerer_x64_en-US.msi. We bundle both `wix` and `nsis`, and
tauri-action's `updaterJsonPreferNsis` defaults to false — so WiX wins.

The site hands people x64-setup.exe, so a typical install is NSIS. An MSI run over
an NSIS install carries a different product code: it installs a second copy beside
the first rather than upgrading it, and the running executable is never replaced.
With installMode: passive that happens silently.

Caught while verifying the v0.20.1 draft — a release whose entire purpose is to fix
an updater that has never worked. Publishing it would have swapped one broken update
path for another.

Also: releaseBody was never set, so latest.json carried notes: "" and every user
would have seen a blank "an update is available" dialog. Notes are now extracted
from docs/CHANGELOG.md for the exact tag, and the build FAILS if that section does
not exist rather than shipping silence.

(the rest: `git show 374c41fe`)

### fix: point every link at the repo that exists, not `Freally` (#21)

`6e484ead`, 2026-07-10

The repository was renamed to `freally-sourcerer` and the old slug was left behind
in eighteen places. `MikesRuthless12/Freally` does not exist, so every one of them
is a 404.

Same mistake as the updater endpoint fixed in #18, and not confined to the website.
The app's entire Help menu is dead: search syntax, regex syntax, audio modifiers,
similarity, the CLI reference, the wiki, and "Check for updates" all point at
nothing. So does the About panel's vendor link.

- apps/freally-ui/src/lib/bootstrap.ts — 8 Help/About URLs
- apps/freally-ui/src/components/settings/panels/AboutPanel.svelte — vendor URL
- docs/documentation.html — GitHub, All releases, License
- Cargo.toml, apps/freally-ui/src-tauri/Cargo.toml — repository metadata
- README.md — the CI badge and its link
- crates/freally-indexd/polkit/…policy — <vendor_url>
- crates/freally-indexd/src/systemd.rs — the unit's Documentation=

Every rewritten URL was fetched before committing. All eleven distinct targets
return 200, including each wiki page — a pure slug rewrite with no missing
destinations, not a hopeful find-and-replace.

(the rest: `git show 6e484ead`)

### fix(updater): point the endpoint at this repo, not `Freally` (#18)

`9ba8b273`, 2026-07-10

The updater endpoint named a repository that does not exist, so auto-update has
never worked. Verified: the old URL returns HTTP 404, the corrected one returns
HTTP 200 against the published v0.20.0 latest.json.

    - https://github.com/MikesRuthless12/Freally/releases/latest/download/latest.json
    + https://github.com/MikesRuthless12/freally-sourcerer/releases/latest/download/latest.json

Rebased onto the RustSec advisory fix (#19), which is what unblocked CI here —
the failing `cargo-deny` step had also been skipping the pnpm, svelte-check,
vitest and tauri-build steps behind it, so this job had not merely been failing
at the end; most of it never ran.

Note this does not repair existing installs: the endpoint is compiled into the
shipped binary, so only builds cut from a release *after* this merge will find
updates. Anyone on v0.19.84 or v0.20.0 keeps polling the dead URL.

CI green on all three runners.

### fix(deps): clear the three RustSec advisories blocking CI (#19)

`1ce16124`, 2026-07-10

cargo-deny had failed on every run since these advisories were published on
2026-07-09; main last went green on 2026-07-02. It blocked #18 (a one-line
updater-endpoint fix) from merging. The failing step is named "Install
cargo-deny", which reads like a tooling problem — it is not. The step is
cargo-deny-action, and it was reporting three real vulnerabilities.

- RUSTSEC-2026-0194 — quick-xml: quadratic run time checking a start tag for
  duplicate attribute names. `office.rs` parses untrusted docx/pptx XML.
- RUSTSEC-2026-0195 — quick-xml: unbounded namespace-declaration allocation in
  `NsReader`, a memory-exhaustion DoS. Same untrusted input.
- RUSTSEC-2026-0204 — crossbeam-epoch: invalid pointer dereference in the
  `fmt::Pointer` impl for `Atomic`/`Shared`.

Fixed by upgrading, not by adding an ignore. deny.toml is untouched.

- quick-xml 0.39.4 → 0.41.0 (both advisories patched in >= 0.41.0)
- calamine 0.34.0 → 0.36.0, the first release that accepts quick-xml ^0.41
- crossbeam-epoch 0.9.18 → 0.9.20, transitive and semver-compatible

(the rest: `git show 1ce16124`)

### ci: fix cargo-deny — bump anyhow 1.0.103 + ignore ttf-parser advisory

`d607c0f0`, 2026-07-01

- RUSTSEC-2026-0190 (anyhow downcast_mut unsoundness): cargo update -p anyhow
  1.0.102 -> 1.0.103 (the advisory's recommended safe upgrade).
- RUSTSEC-2026-0192 (ttf-parser unmaintained, no safe upgrade): add to the
  deny.toml advisories ignore list with a re-audit note.

## 2026-05

### fix(modified-date): clamp negative mtime_ns + UI guards stop `NaN-NaN-NaN`

`e5ac37d0`, 2026-05-11

User-reported: the Modified column rendered `NaN-NaN-NaN NaN:NaN`
for every row in the result list. Two related root causes:

**Rust side — `crates/sourcerer-indexd/src/service.rs:345`.**
USN journal records for some MFT bootstrap entries (notably files in
`C:\Windows\WinSxS\…` where `std::fs::metadata` fell through to the
USN-timestamp fallback) carried a zero `timestamp_filetime`.
`filetime_to_unix_ns(0)` returns `-11_644_473_600_000_000_000` (a
large negative i128 representing 1601-01-01 in Unix-epoch ns space).
That clamped fine to i64, was stored in SQLite as a negative i64,
but at query-serialize time the line:

  modified_ms: (row.mtime_ns / 1_000_000) as u64

wrapped the negative i64 into a ~1.8e19 u64 via two's-complement
reinterpretation. JSON sent that huge number to the UI; JavaScript
`new Date(1.8e19)` is past Date's ±8.64e15 valid range and returns
`Invalid Date`, whose `getFullYear()` / `getMonth()` / etc. are all
NaN. Hence the literal `NaN-NaN-NaN NaN:NaN`.

Fix: `row.mtime_ns.max(0) as u64 / 1_000_000` — invalid (negative
or unset) mtimes serialise as `0` instead of overflowing.

(the rest: `git show e5ac37d0`)

### fix(index): search_name uses BooleanQuery::Should instead of QueryParser

`d02382d2`, 2026-05-11

The Phase-12 polish pass (4be7190) switched the `name_lower` Tantivy
field from `WithFreqsAndPositions` to `Basic` indexing to halve the
per-doc ingest cost. That broke `phase_04_index::*` smoke tests on
Linux + Windows: `QueryParser::parse_query("mid-stream")` synthesises
a phrase query (mid AND-then stream) because the default tokenizer
splits the hyphen, and phrase queries require a positions table that
`Basic` indexing doesn't write — Tantivy raises `The field
'name_lower' does not have positions indexed`.

`search_name` is membership-style (does the doc contain any of these
tokens?), so the right shape is a `BooleanQuery::Should` over
`TermQuery::new(_, IndexRecordOption::Basic)`, tokenised through the
same `tokenizer_for_field` the index uses for ingestion. No phrase
synthesis, no position lookups, keeps the perf optimisation.

Locally: `cargo test -p sourcerer-index --test phase_04_index` 11/11
pass; `cargo clippy --workspace --all-targets -- -D warnings` clean.

### fix(index): drop unused `TEXT` import from schema.rs

`ed451c0f`, 2026-05-11

Pre-existing clippy error on main (`-D warnings` + `unused_imports`).
PR #15 swept this on the i18n branch but the fix didn't follow over.
schema.rs builds the Tantivy schema with explicit `TextOptions` /
`TextFieldIndexing` calls — `TEXT` (the convenience constant) is
mentioned only in a doc comment and an unrelated SQL DDL string in
store.rs. The import is genuinely dead.

### fix(index): search_name uses BooleanQuery::Should instead of QueryParser

`ae94c1a1`, 2026-05-11

The Phase-12 polish pass (4be7190) switched the `name_lower` Tantivy
field from `WithFreqsAndPositions` to `Basic` indexing to halve the
per-doc ingest cost. That broke `phase_04_index::*` smoke tests on
Linux + Windows: `QueryParser::parse_query("mid-stream")` synthesises
a phrase query (mid AND-then stream) because the default tokenizer
splits the hyphen, and phrase queries require a positions table that
`Basic` indexing doesn't write — Tantivy raises `The field
'name_lower' does not have positions indexed`.

`search_name` is membership-style (does the doc contain any of these
tokens?), so the right shape is a `BooleanQuery::Should` over
`TermQuery::new(_, IndexRecordOption::Basic)`, tokenised through the
same `tokenizer_for_field` the index uses for ingestion. No phrase
synthesis, no position lookups, keeps the perf optimisation.

Locally: `cargo test -p sourcerer-index --test phase_04_index` 11/11
pass; `cargo clippy --workspace --all-targets -- -D warnings` clean.

### fix(ci): src-tauri spawns indexd as sidecar (drops wasmtime/tantivy/tree-sitter from compile)

`32ff8bd3`, 2026-05-09

Phase 12 PR Ubuntu CI hung at the `tauri build` step (50+ min vs the
phase-11 baseline of 7m 47s). Root cause: src-tauri pulled in
`sourcerer-indexd` as a Rust dep, which transitively pulled in
wasmtime 44 + cranelift, all 32 tree-sitter parsers, symphonia +
ebur128, pdf-extract, calamine, sevenz-rust2, etc. — collectively
several minutes of heavy Linux compile that was hanging the runner.

Solution (the architecture the Phase 12 prompt actually called for):
spawn `sourcerer-indexd` as a *sidecar process* instead of embedding
the lib. The Tauri shell now depends only on `sourcerer-rpc` (the
transport client) and `sourcerer-query` (in-process keystroke
parser). It locates the daemon binary via:

  1. `SOURCERER_INDEXD_BIN` env var (smoke / dev override)
  2. Sibling of the Tauri executable (production bundles)
  3. `target/{debug,release}/sourcerer-indexd[.exe]` walking up from
     `cargo manifest dir` (cargo run / `cargo tauri dev` workflow)
  4. `PATH` lookup (deployed-binary fallback)

…then spawns it with `run --socket <…> [--index-root <…>]` and
opens an RPC client at the same socket. `Daemon::Drop` kills the
spawned child so it doesn't outlive the Tauri app.

(the rest: `git show 32ff8bd3`)

### fix(ci): cargo-deny — upgrade wasmtime 26 → 44 (clears 11 RUSTSEC advisories)

`78926609`, 2026-05-09

The Phase 12 CI ran cargo-deny via EmbarkStudios/cargo-deny-action@v2
and surfaced 11 vulnerability errors against `wasmtime 26.0.1`:

* Unsound API access to a WebAssembly shared linear memory
* Guest-controlled resource exhaustion in WASI implementations
* Panic adding excessive fields to a `wasi:http/types.fields` instance
* Panic when lifting `flags` component value
* Host data leakage with 64-bit tables and Winch
* Wasmtime segfault or unused out-of-sandbox load with `f64x2.splat`
  on Cranelift x86-64
* Data leakage between pooling allocator instances
* Host panic when Winch compiler executes `table.fill`
* Out-of-bounds write or crash when transcoding component model strings
* Panic when transcoding misaligned component model UTF-16 strings
* Heap OOB read in component model UTF-16 to latin1+utf16 string
  transcoding

Sourcerer's custom-extractor host opts into `default-features = false`
+ `["cranelift", "runtime"]` so it doesn't actually invoke any of the
WASI / pooling-allocator / Winch / component-model / 64-bit-table
codepaths the advisories cover. But cargo-deny pins on the version
string, not the feature set, so the only honest fix is to upgrade.

(the rest: `git show 78926609`)

### fix(ci): three-OS clippy gate — Linux + macOS

`8ee61f36`, 2026-05-09

Phase 12 PR three-OS CI surfaced clippy errors with rust-1.94.0
(stricter than the local toolchain). All in pre-existing code, not
introduced by Phase 12, but blocking the Phase 12 PR.

* `crates/sourcerer-journal-lin/src/ffi.rs`:
  - Drop unused `CStr` import.
  - Drop unused `IntoRawFd` import.
  - `Some(libc::EAGAIN) | Some(libc::EWOULDBLOCK)` → just
    `Some(libc::EAGAIN)`. On Linux these are aliases of the same
    constant so the second pattern is unreachable. Behavior unchanged.
  - `buf.f_type as i64` → `buf.f_type` (already i64).

* `crates/sourcerer-indexd/src/volumes.rs::read_statvfs`:
  - `#[allow(clippy::unnecessary_cast)]` on the function. The
    `sb.f_frsize as u64` cast is a no-op on macOS (fires clippy's
    unnecessary_cast lint) but load-bearing on Linux where
    `f_frsize` is `c_ulong`. Cross-platform allow keeps the source
    compiling on both targets.

### fix(phase-12): smoke + validation — config JSON, EOF test, pipe cap, fmt+clippy

`d542a714`, 2026-05-09

Validation-gate fixes after the Phase 12 /review + /security-review:

* `state.rs` config persistence switched from TOML → JSON. The
  `toml = "0.8"` serializer rejects `Option::None` with "unsupported
  rust type"; VolumeOverride / ExcludeRules / NetworkState all carry
  sparse Option fields where None has meaning. JSON serializes them
  cleanly and matches the on-disk shape every other store in the
  project uses (audio cache, settings.json, bookmarks.json). Adds
  tmp-rename atomicity to the JSON write path.

* `frame.rs::clean_eof_returns_none` test now drops both halves of
  `a` instead of just the write half — tokio's DuplexStream signals
  EOF only when both halves of the other side are gone. Hung
  indefinitely otherwise.

* `transport/windows.rs::max_instances(255)` → `254`. Tokio's
  ServerOptions caps `max_instances` at 254; 255 is the
  PIPE_UNLIMITED_INSTANCES sentinel that tokio rejects with
  "cannot specify more than 254 instances".

* clippy fixes: `vec!` → array literal in
  `phase_12_preview_hosts.rs` (useless_use_of_vec); `len() > 0` →
  `!is_empty()` in `path.rs` (len_zero).

(the rest: `git show d542a714`)

### fix(phase-12): /review findings — wire daemon apply, real query exec, sandbox limits

`950c042b`, 2026-05-09

Addresses every HIGH and MEDIUM finding from the Phase 12 /review:

* `commands/settings.rs::settings_apply_to_daemon` is now a registered
  Tauri command that flattens index-affecting fields out of the Phase
  12 SettingsState (extractor mode / memory budget / time budget +
  volumes_config auto-include flags) and routes them through
  `daemon.call_void("settings.apply", ...)`. The dead
  `applyToDaemon` / `settings_apply_to_daemon_payload` paths in
  settings.svelte.ts are deleted; a single working path remains.

* `service.rs::run_query_streaming` now actually executes against the
  real `sourcerer-query::execute` over the daemon's `Index`. Filename
  lens emits real hits; content / audio / similarity emit empty
  batches (their executors light up in Phase 13). Honors the cancel
  atomic between lenses (emits `query:cancelled` notification) and
  reads `strict_everything` + `per_lens_limits` from the request
  params. Per-lens `Instant::elapsed` populates `LensTimings`;
  `total_ms` is wall-clock from start to query:done.

(the rest: `git show 950c042b`)

### fix(journal-win): USN rename pairing + POSIX-delete handling (#3)

`726104b1`, 2026-05-08

Phase-1 follow-up to the `#[ignore]` we landed in PR #2. Diagnostic
re-run on a real NTFS volume captured raw USN records during a workload
of `write(b)` + `rename(b, b2)` + `remove_file(c)`:

  usn N+12: 0x00001000 (RENAME_OLD_NAME, no CLOSE)   ← bravo old half
  usn N+13: 0x00002000 (RENAME_NEW_NAME, no CLOSE)
  usn N+14: 0x80002000 (RENAME_NEW_NAME | CLOSE)     ← bravo new half
  usn N+15: 0x80000200 (FILE_DELETE | CLOSE)         ← charlie

Two bugs surfaced and are fixed here:

(the rest: `git show 726104b1`)
