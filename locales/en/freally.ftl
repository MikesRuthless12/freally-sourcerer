# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = One search. Every source. Every OS.
window-title = Freally Sourcerer
search-placeholder = Search…
about-version = Version { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Ready
status-indexed = Indexed ({ $count } files)
status-indexing = Indexing… { $done }/{ $total }
status-paused = Paused
status-error = Error
status-result-count-one = { $count } result
status-result-count-many = { $count } results
status-selection = · { $count } selected
status-selection-size = Selected: { $size }
status-query-timing = Query: { $ms } ms
status-endpoint-local = Local DB
status-endpoint-remote = Searching { $name }

menu-file = File
menu-edit = Edit
menu-view = View
menu-search = Search
menu-bookmarks = Bookmarks
menu-tools = Tools
menu-help = Help

theme-system = System
theme-light = Light
theme-dark = Dark

lens-filename = Filename
lens-content = Content
lens-audio = Audio
lens-similarity = Similarity
lens-similarity-section = You might mean

parse-error-empty = Type a query to begin.
parse-error-unknown = Unrecognized syntax near here.

action-open = Open
action-reveal = Reveal in folder
action-copy-path = Copy path
action-copy-name = Copy name
action-delete = Delete

quick-filter-audio = Audio
quick-filter-video = Video
quick-filter-image = Image
quick-filter-document = Document
quick-filter-executable = Executable
quick-filter-archive = Archive

wizard-title = Welcome to Freally Sourcerer
wizard-step-roots = Choose what to index
wizard-step-hotkey = Pick a global hotkey
wizard-step-locale = Pick your language
wizard-step-theme = Pick a theme
wizard-finish = Finish

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Options
settings-search-placeholder = Search options…
settings-restore-defaults = Restore Defaults
settings-ok = OK
settings-cancel = Cancel
settings-apply = Apply

# Tree nav groups (PRD §8.1.1).
settings-group-general = General
settings-group-indexes = Indexes
settings-group-lenses = Lenses
settings-group-network = Network

# Tree nav leaves.
settings-node-ui = UI
settings-node-home = Home
settings-node-search = Search
settings-node-results = Results
settings-node-view = View
settings-node-context-menu = Context Menu
settings-node-fonts-colors = Fonts & Colors
settings-node-keyboard = Keyboard
settings-node-history = History
settings-node-indexes-top = (top-level)
settings-node-volumes = Volumes
settings-node-folders = Folders
settings-node-file-lists = File Lists
settings-node-exclude = Exclude
settings-node-https-server = Search From Another PC
settings-node-etp-api = Other PCs
settings-node-privacy = Privacy & Updates
settings-node-logs = Logs & Debug
settings-node-backup = Backup, Export, Reset
settings-node-locale = Locale
settings-node-about = About

# §8.2 General → UI.
settings-ui-theme = Theme
settings-ui-run-bg = Run in background
settings-ui-run-bg-hint = Closing the window keeps Sourcerer running in the tray (it needs the tray icon to come back by); File › Exit quits it.
settings-ui-show-tray = Show tray / menu-bar icon
settings-ui-single-click-tray = Single click tray / menu bar
settings-ui-new-window-from-tray = Open new window from tray icon
tray-show = Show Freally Sourcerer
settings-ui-new-window-on-launch = Open new window when launching Freally Sourcerer
settings-ui-search-as-you-type = Search as you type
settings-ui-select-on-mouse-click = Select search on mouse click
settings-ui-focus-on-activate = Focus search on activate
settings-ui-full-row-select = Full row select
settings-ui-single-click-open = Single click open
settings-ui-underline-titles = Underline icon titles
settings-ui-row-density = Result density
settings-ui-row-density-compact = Compact (32 px)
settings-ui-row-density-comfortable = Comfortable (44 px)
settings-ui-show-timing-badges = Show timing badges per lens
settings-ui-anim-crossfade = Animated theme cross-fade

# §8.3 General → Home.
settings-home-match-case = Match case
settings-home-match-whole-word = Match whole word
settings-home-match-path = Match path
settings-home-match-diacritics = Match diacritics
settings-home-match-regex = Match regex
settings-home-search = Search (custom default query)
settings-home-filter = Filter
settings-home-sort = Sort
settings-home-view = View
settings-home-index = Index
settings-home-default-lens-visibility = Default lens visibility
settings-home-default-lens-result-limits = Default lens result limits

# §8.4 General → Search.
settings-search-fast-ascii = Fast ASCII search
settings-search-mp-sep = Match path when a search term contains a path separator
settings-search-mw-fn = Match whole filename when using wildcards
settings-search-lit-ops = Allow literal operators
settings-search-paren = Allow round bracket grouping
settings-search-env = Expand environment variables
settings-search-fwd-slash = Replace forward slashes with backslashes
settings-search-precedence = Operator precedence
settings-search-strict-everything = Strict Everything syntax mode
settings-search-auto-regex = Auto-detect regex
settings-search-mod-comp = Modifier completions
settings-search-parse-tree = Show parse-tree on hover

# §8.5 General → Results.
settings-results-hide-empty = Hide results when the search is empty
settings-results-clear-on-search = Clear selection on search
settings-results-close-on-execute = Close window on execute
settings-results-dbl-path = Open path with double click in path column
settings-results-auto-scroll = Automatically scroll view
settings-results-dquote-copy = Double quote copy as path
settings-results-no-ext-rename = Do not select extension when renaming
settings-results-sort-date-desc = Sort date descending first
settings-results-sort-size-desc = Sort size descending first
settings-results-list-focus = Result list focus
settings-results-icon-prio = Load icon priority
settings-results-thumb-prio = Load thumbnail priority
settings-results-ext-prio = Load extended information priority
settings-results-group-by-lens = Group results by lens
settings-results-snippet-inline = Show snippet preview inline

# §8.6 General → View.
settings-view-double-buffer = Double buffer
settings-view-alt-rows = Alternate row color
settings-view-row-mouseover = Show row mouseover
settings-view-highlight-terms = Show highlighted search terms
settings-view-status-show-selected = Show selected item in status bar
settings-view-rc-with-sel = Show the result count with the selection count
settings-view-status-show-size = Show size in status bar
settings-view-tooltips = Show tooltips
settings-view-update-on-scroll = Update display immediately after scrolling
settings-view-size-format = Size format
settings-view-selection-rect = Selection rectangle
settings-view-audio-badges = Show LUFS / codec / length badges on audio rows
settings-view-similarity-score = Show the similarity score on similarity rows
settings-view-preview-pane = Preview pane
settings-view-hover-preview = Show a preview on hover
settings-view-hover-delay = Hover preview opens after
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = Hover preview plays sound

# §8.7 General → Context Menu.
settings-context-menu-visibility = Visibility
settings-context-menu-show = Show
settings-context-menu-shift = Show only when Shift held
settings-context-menu-hide = Hide
settings-context-menu-command = Command macro
settings-context-menu-open-folders = Open (Folders)
settings-context-menu-open-files = Open (Files)
settings-context-menu-open-path = Open Path
settings-context-menu-explore = Explore
settings-context-menu-explore-path = Explore Path
settings-context-menu-copy-name = Copy Name to Clipboard
settings-context-menu-copy-path = Copy Path to Clipboard
settings-context-menu-copy-full-name = Copy Full Name to Clipboard
settings-context-menu-reveal = Reveal in Freally Sourcerer
settings-context-menu-send-to = Send to Freally Sourcerer (path)

# §8.8 General → Fonts & Colors.
settings-fc-font = Font
settings-fc-size = Size
settings-fc-state-normal = Normal
settings-fc-state-highlighted = Highlighted
settings-fc-state-current-sort = Current Sort
settings-fc-state-current-sort-h = Current Sort (Highlighted)
settings-fc-state-selected = Selected
settings-fc-state-selected-h = Selected (Highlighted)
settings-fc-state-inactive-selected = Inactive Selected
settings-fc-state-inactive-selected-h = Inactive Selected (Highlighted)
settings-fc-foreground = Foreground
settings-fc-background = Background
settings-fc-bold = Bold
settings-fc-italic = Italic
settings-fc-default = Default
settings-fc-per-lens-accent = Per-Lens Accent
settings-fc-theme-inherit = Auto-flip custom colors on theme switch

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Global Hotkey
settings-keyboard-hotkey-unavailable = { $chord } can’t be used: another program or the system already has it.
settings-keyboard-new-window = New window Hotkey
settings-keyboard-show-window = Show window Hotkey
settings-keyboard-toggle-window = Toggle window Hotkey
settings-keyboard-show-commands = Show commands containing
settings-keyboard-add-chord = + Add chord
settings-keyboard-remove-chord = Remove

# §8.10 History.
settings-history-search-enable = Enable search history
settings-history-search-keep = Keep search history for { $days } days
settings-history-run-enable = Enable run history
settings-history-run-keep = Keep run history for { $days } days
settings-history-clear-now = Clear Now
settings-history-privacy-mode = Privacy mode
settings-history-per-lens = Per-lens history

# §8.11 Indexes (top-level).
settings-ix-database-location = Database location
settings-ix-multiuser = Multi-user database filename
settings-ix-compress = Compress database
settings-ix-recent-changes = Index recent changes
settings-ix-file-size = Index file size
settings-ix-fast-size-sort = Fast size sort
settings-ix-folder-size = Index folder size
settings-ix-fast-folder-size-sort = Fast folder size sort
settings-ix-date-created = Index date created
settings-ix-fast-date-created = Fast date created sort
settings-ix-date-modified = Index date modified
settings-ix-fast-date-modified = Fast date modified sort
settings-ix-date-accessed = Index date accessed
settings-ix-fast-date-accessed = Fast date accessed sort
settings-ix-attributes = Index attributes
settings-ix-fast-attributes = Fast attributes sort
settings-ix-fast-path-sort = Fast path sort
settings-ix-fast-extension-sort = Fast extension sort
settings-ix-force-rebuild = Force Rebuild
settings-ix-compact = Compact Index
settings-ix-verify = Verify Index
settings-ix-integrity-policy = Index integrity policy
settings-ix-memory-budget = Memory budget for indexer
settings-ix-throttle = Background indexing throttle

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Automatically include new fixed volumes
settings-vol-auto-removable = Automatically include new removable volumes
settings-vol-detected = Detected volumes
settings-vol-include = Include in index
settings-vol-include-only = Include only (glob/regex)
settings-vol-enable-usn = Enable USN Journal
settings-vol-enable-fsevents = Enable FSEvents stream
settings-vol-enable-inotify = Enable inotify (or fanotify if elevated)
settings-vol-buffer = Journal buffer size (KB)
settings-vol-allocation-delta = Allocation delta (KB)
settings-vol-load-recent = Load recent changes from journal on startup
settings-vol-monitor = Monitor changes
settings-vol-recreate-journal = Recreate journal
settings-vol-reset-stream = Reset FSEvents stream
settings-vol-upgrade-fanotify = Upgrade to fanotify (polkit)
settings-vol-remove = Remove

# §8.13 Indexes → Folders.
settings-folders-watched = Watched folders
settings-folders-add = Add…
settings-folders-rescan-now = Rescan Now
settings-folders-rescan-all = Rescan All Now
settings-folders-monitor = Attempt to monitor changes
settings-folders-buffer = Buffer size
settings-folders-rescan-on-full = Rescan on full buffer

# §8.14 Indexes → File Lists.
settings-flists-add = Add…
settings-flists-monitor = Monitor changes
settings-flists-editor = File List Editor…
settings-flists-format = File list format
settings-flists-format-text = Text (one path per line)
settings-flists-format-json = JSON (with metadata)
settings-flists-format-srcb = Freally Bundle (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Exclude hidden files and folders
settings-exclude-system = Exclude system files and folders
settings-exclude-list-en = Enable exclude list
settings-exclude-folders = Exclude folders
settings-exclude-include-only-files = Include only files (glob)
settings-exclude-files = Exclude files (glob)
settings-exclude-os-recommended = Apply OS-recommended excludes
settings-exclude-by-class = Exclude by extension class

# §8.16 Lenses → Filename.
settings-lf-trigram = Trigram pre-filter aggressiveness
settings-lf-suffix-mem = Suffix-array memory budget
settings-lf-wildcard-limit = Wildcard expansion limit
settings-lf-regex-timeout = Regex timeout

# §8.17 Lenses → Content.
settings-lc-enable = Enable content lens
settings-lc-time-budget = Time budget per document
settings-lc-mem-ceiling = Memory ceiling per document
settings-lc-snippet-len = Snippet length
settings-lc-stop-words = Stop-words language
settings-lc-re-extract = Re-extract on settings change
settings-lc-verify-blobs = Verify extracted-text blob checksums on read

# §8.18 Lenses → Audio.
settings-la-enable = Enable audio lens
settings-la-lufs-ref = LUFS reference standard
settings-la-peak-compute = Compute peak via
settings-la-silence-thresh = Silence threshold
settings-la-re-extract-modify = Re-extract on Modify event

# §8.19 Lenses → Similarity.
settings-ls-enable = Enable similarity lens
settings-ls-sig-size = MinHash signature size (k)
settings-ls-bands = LSH bands
settings-ls-recall = Recall threshold
settings-ls-result-cap = Result cap

# §8.20 Lenses → Custom.
settings-custom-registry = Registry
settings-custom-trust = Trust
settings-custom-refresh-hashes = Refresh hashes

# §8.21-§8.22 Network.
settings-net-bind = Listen on address
settings-net-port = Listen on port
settings-net-token-regen = Make a new token

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Auto-update
settings-privacy-prerelease = Pre-release channel
settings-privacy-network-policy = Network calls policy

# §8.24 Logs & Debug.
settings-logs-level = Log level
settings-logs-location = Log file location
settings-logs-retention = Log retention
settings-logs-debug-overlay = Show debug overlay
settings-logs-open-folder = Open log folder
settings-logs-export-bundle = Export diagnostics bundle

# §8.25 Backup, Export, Reset.
settings-backup-export = Export settings
settings-backup-import = Import settings
settings-backup-export-bookmarks = Export bookmarks bundle
settings-backup-import-bookmarks = Import bookmarks bundle
settings-backup-reset-all = Reset all settings to defaults

# §8.26 Locale.
settings-locale-current = Current locale
settings-locale-rtl-preview = RTL preview
settings-locale-date-format = Date format
settings-locale-number-format = Number format

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = License
settings-about-credits = Credits
settings-about-notices = Open-source notices

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = First-run wizard
wizard-step-of-total = Step { $step } of { $total }
wizard-roots-hint = Add the folders or volumes you want Freally Sourcerer to watch. You can change this later from Indexes settings.
wizard-browse = Browse…
wizard-roots-placeholder = …or paste a path
wizard-roots-add = Add
wizard-roots-remove = Remove
wizard-roots-empty = No roots configured yet.
wizard-locale-hint = Freally Sourcerer ships in 18 languages. You can switch later.
wizard-theme-hint = System follows your OS appearance setting.
wizard-back = Back
wizard-next = Next

# Status bar polish.
statusbar-hotkey-hint = Hotkey: { $hotkey }
statusbar-cycle-theme = Cycle theme
statusbar-indexed-suffix = indexed

# Results / lenses.
lens-expand = Expand lens
lens-collapse = Collapse lens
lens-no-matches = No matches in this lens.

# Preview pane.
preview-header = Preview
preview-loading = Loading…
preview-select-file = Select a file to preview.
preview-unavailable = No preview available

# Bookmarks.
bookmarks-label = ★ Bookmarks
bookmarks-empty-hint = No bookmarks yet. Press Ctrl+D to save the current query.
bookmarks-organize-title = Organize Bookmarks
bookmarks-organize-empty = No bookmarks yet.
bookmarks-rename = Rename
bookmarks-close = Close

# Settings tree extras.
settings-group-history = History
settings-group-privacy = Privacy & Updates
settings-group-logs = Logs & Debug
settings-group-backup = Backup, Export, Reset
settings-tree-custom-lens = Custom
settings-unsaved-changes = unsaved changes

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Close
about-notices = Third-party notices

# Connect endpoint dialog.

# UI panel.
ui-hint = Theme, tray / menu-bar integration, search-as-you-type, row density. Direct voidtools-Everything parity plus Freally Sourcerer additions marked with (+).
ui-section-theme = Theme
ui-theme-system-default = System (default)
ui-section-tray = Tray / Menu Bar
ui-section-search-behavior = Search Behavior
ui-section-result-rows = Result Rows
ui-single-click-system-default = System settings (default)
ui-single-click-always = Always single click
ui-single-click-always-double = Always double click
ui-underline-always = Always
ui-underline-on-hover = On hover
ui-underline-never = Never

# Home panel.
home-hint = Defaults loaded on app launch — every dropdown can stick to "Use last value" or pin a fixed value. Lens visibility / result limits are Freally Sourcerer additions (+).
home-section-match = Match Defaults
home-section-search-sort = Search & Sort Defaults
home-search-placeholder = Empty by default
home-section-index = Index Source
home-file-list-path = File list path
home-https-endpoint = HTTPS API endpoint URL
home-endpoint-token = Token (fingerprint shown)

# Backup panel.
backup-section-settings = Settings (+)
backup-section-bookmarks = Bookmarks + Custom Extractors (+)
backup-section-reset = Reset
backup-toast-exported = Exported settings to { $path }
backup-toast-export-failed = Export failed: { $error }
backup-toast-imported = Imported settings
backup-toast-import-failed = Import failed: { $error }
backup-toast-bookmarks-exported = Exported bookmarks
backup-toast-bookmarks-export-failed = Bookmark export failed: { $error }
backup-toast-bookmarks-imported = Imported bookmarks
backup-toast-bookmarks-import-failed = Bookmark import failed: { $error }
backup-confirm-reset = Reset all settings to defaults? This cannot be undone (the dialog stays open).
backup-confirm-import-commands = This settings file adds custom commands that can run programs on your computer: { $programs }. Import them?
backup-toast-reset = All settings reset

# Keyboard panel.
keyboard-section-global = Global Hotkeys
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Commands
keyboard-placeholder-command = command id (e.g. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Search History
history-section-run = Run History
history-section-privacy = Privacy (+)
history-record-filename = Record filename-lens history
history-record-content = Record content-lens history
history-record-audio = Record audio-lens history
history-record-similarity = Record similarity-lens history

# Locale panel.
locale-section-language = Language (+)
locale-section-time-date = Time / Date (+)
locale-date-os = OS default
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Custom
locale-date-custom-format = Custom format
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Numbers (+)
locale-number-os = OS default
locale-number-custom = Custom
locale-thousands-sep = Thousands separator
locale-decimal-sep = Decimal separator

# Folders panel.
folders-hint = Additional watched folders beyond the default volumes.
folders-list-title = Watched folders
folders-empty = No folders added yet.
folders-remove = Remove
folders-section-title-dynamic = Settings for { $path }
folders-section-schedule = Rescan schedule
folders-schedule-daily = Every day at HH:MM
folders-schedule-hours = Every N hours
folders-schedule-minutes = Every N minutes
folders-minutes = Minutes
folders-network-note = A folder on another machine: it has no change journal this PC can read, so it is rescanned on its schedule (every 30 minutes unless you change it), never watched.
folders-schedule-never = Never
folders-hour = Hour
folders-minute = Minute
folders-hours = Hours
folders-id-label = Folder ID (read-only)
folders-select-prompt = Select a folder to configure it.
folders-section-extras = Freally Sourcerer Extras (+)
folders-extras-note = Rescan on resume from sleep is enabled by default in this build; the toggle joins the folder-level controls in Phase 13's polish pass.

# Volumes panel.
volumes-hint = Cross-platform analogue of voidtools-Everything's NTFS / ReFS panels. Auto-detects NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Auto-include
volumes-list-title = Detected volumes
volumes-detecting = Detecting…
volumes-empty = No volumes detected.
volumes-select-prompt = Select a volume to configure it.

# About panel polish.
about-section-version = Version (+)
about-section-license = License (+)
about-license-text = Free software under the GNU AGPL, version 3. A commercial licence is available on request.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Credits (+)
about-credits-inspired = Inspired by Everything by voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Project repository

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Contains commands for working with Freally Sourcerer.
menu-file-new-window = New Search Window
menu-file-open-list = Open File List…
menu-file-close-list = Close File List
menu-file-close = Close
menu-file-export-results = Export Results…
menu-file-exit = Exit

# Edit menu.
menu-edit-hint = Contains commands for editing search results.
menu-edit-cut = Cut
menu-edit-copy = Copy
menu-edit-paste = Paste
menu-edit-copy-to-folder = Copy to Folder…
menu-edit-move-to-folder = Move to Folder…
menu-edit-select-all = Select All
menu-edit-invert-selection = Invert Selection
menu-edit-delete = Delete…
menu-edit-select-dupes = Select Duplicates
menu-edit-keep-oldest = Keep the Oldest
menu-edit-keep-newest = Keep the Newest
menu-edit-keep-shortest = Keep the Shortest Path
delete-confirm-bin-one = Move this file to the Recycle Bin?
delete-confirm-bin-many = Move these { $count } files to the Recycle Bin?
delete-confirm-trash-one = Move this file to the Trash?
delete-confirm-trash-many = Move these { $count } files to the Trash?
menu-edit-advanced = Advanced
menu-edit-copy-full-name = Copy Full Name
menu-edit-copy-path = Copy Path
menu-edit-copy-filename = Copy Filename
menu-edit-copy-as-json = Copy as JSON
menu-edit-copy-with-metadata = Copy with metadata

# View menu.
menu-view-hint = Contains commands for manipulating the view.
menu-view-filters = Filters
menu-view-preview = Preview
menu-view-status-bar = Status Bar
menu-view-thumbs-xl = Extra Large Thumbnails
menu-view-thumbs-l = Large Thumbnails
menu-view-thumbs-m = Medium Thumbnails
menu-view-details = Details
menu-view-window-size = Window Size
menu-view-window-size-hint = Contains commands for adjusting the size of the window.
menu-view-window-small = Small
menu-view-window-medium = Medium
menu-view-window-large = Large
menu-view-window-auto = Auto Fit
menu-view-zoom = Zoom
menu-view-zoom-hint = Contains commands for adjusting the font and icon size.
menu-view-zoom-in = Zoom In
menu-view-zoom-out = Zoom Out
menu-view-zoom-reset = Reset
menu-view-sort-by = Sort by
menu-view-sort-by-hint = Contains commands for sorting the result list.
menu-view-sort-name = Name
menu-view-sort-path = Path
menu-view-sort-size = Size
menu-view-sort-ext = Extension
menu-view-sort-type = Type
menu-view-sort-modified = Date Modified
menu-view-sort-attributes = Attributes
menu-view-sort-run-count = Run Count
menu-view-sort-run-date = Date Run
menu-view-sort-length = Length
menu-view-sort-similarity = Similarity Score
menu-view-sort-asc = Ascending
menu-view-sort-desc = Descending
menu-view-go-to = Go To
menu-view-refresh = Refresh
menu-view-theme = Theme
menu-view-theme-hint = Switch between system, light, or dark themes.
menu-view-lenses = Lenses
menu-view-lenses-hint = Toggle visibility of each lens in the result list.
menu-view-on-top = On Top
menu-view-on-top-hint = Contains commands for keeping this window on top of other windows.
menu-view-on-top-never = Never
menu-view-on-top-always = Always
menu-view-on-top-while-searching = While Searching

# Search menu.
menu-search-hint = Contains search toggles.
menu-search-match-case = Match Case
menu-search-match-whole-word = Match Whole Word
menu-search-match-path = Match Path
menu-search-match-diacritics = Match Diacritics
menu-search-enable-regex = Enable Regex
menu-search-advanced = Advanced Search…
menu-search-add-to-filters = Add to Filters…
menu-search-organize-filters = Organize Filters…
menu-search-filter-everything = Everything
menu-search-filter-archive = Compressed (Archive)
menu-search-filter-folder = Folder
menu-search-filter-custom = Custom Filter…

# Bookmarks menu.
menu-bookmarks-hint = Contains commands for working with bookmarks.
menu-bookmarks-add = Add to Bookmarks
menu-bookmarks-organize = Organize Bookmarks…

# Tools menu.
menu-tools-hint = Contains tools commands.
menu-tools-connect = Connect to Another Sourcerer…
menu-tools-disconnect = Disconnect from Another Sourcerer
menu-tools-file-list-editor = File List Editor…
menu-tools-index-maintenance = Index maintenance
menu-tools-index-maintenance-hint = Index maintenance tools.
menu-tools-verify-index = Verify Index…
menu-tools-compact-index = Compact Index…
menu-tools-rebuild-index = Force Rebuild Index…
menu-tools-custom-extractor = Custom Extractor Manager…
menu-tools-custom-extractor-hint = Manage Wasm-sandboxed custom extractors.
menu-tools-options = Options…

# Help menu.
menu-help-hint = Contains help commands.
menu-help-help = Freally Sourcerer Help
menu-help-search-syntax = Search Syntax
menu-help-regex-syntax = Regex Syntax
menu-help-audio-ref = Audio Modifier Reference
menu-help-similarity-ref = Similarity Modifier Reference
menu-help-cli-options = Command Line Options
menu-help-website = Freally Sourcerer Website
menu-help-check-updates = Check for Updates…
menu-help-sponsor = Sponsor / Donate
menu-help-about = About Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Name
column-path = Path
column-size = Size
column-modified = Modified
column-type = Type
column-ext = Ext
column-sort-by = Sort by { $name }
column-resize = Resize { $name } column

# Section subtitle bars used inside multiple settings panels.
section-behavior = Behavior
section-rendering = Rendering
section-status-bar = Status Bar
section-display-format = Display Format
section-loading-priority = Loading Priority
section-compatibility = Compatibility
section-storage = Storage
section-index-fields = Index Fields
section-maintenance = Maintenance
section-logging = Logging
section-tools = Tools
section-privacy = Privacy
section-auto-update = Auto-update (+)
section-bind = Server
section-lens = Lens
section-budgets = Budgets
section-other = Other
section-per-format-mode = Per-format Mode
section-loudness = Loudness
section-tuning = Tuning (+)
section-minhash-lsh = MinHash + LSH Parameters (+)
section-top-level = Top-level
section-file-globs = File globs
section-file-list-settings = Settings for selected file list
section-editor-format = Editor + Format (E + +)
section-api-server = PCs connected to
section-freally-extras = Freally Sourcerer Extras (+)
section-freally-additions = Freally Sourcerer Additions (+)
section-freally-extensions = Freally Sourcerer Extensions (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Use last value
opt-use-last-value-default = Use last value (default)
opt-low = Low
opt-normal-default = Normal (default)
opt-high = High
opt-disabled = Disabled
opt-off = Off
opt-on-battery = When on battery
opt-always = Always
opt-clamp-default = Clamp (default)
opt-wrap = Wrap
opt-none = None
opt-strict-refuse = Strict (refuse queries on corruption)
opt-lenient-warn = Lenient (warn but query)
opt-system-default = System default
opt-drag-select = Drag-select
opt-auto-binary = Auto (binary)
opt-auto-decimal = Auto (decimal)

# Unit suffixes shown next to number inputs.
unit-days = days
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Eager
opt-lazy-default = Lazy (default)
opt-on = On
opt-on-default = On (default)
opt-all = All
opt-weekly = Weekly
opt-monthly = Monthly
opt-name-asc = Name asc
opt-name-desc = Name desc
opt-size-asc = Size asc
opt-size-desc = Size desc
opt-modified-asc = Date modified asc
opt-modified-desc = Date modified desc
opt-compact = Compact
opt-comfortable = Comfortable
opt-details = Details
opt-thumbnails = Thumbnails
opt-local-db-default = Local database (default)
opt-file-list = File list
opt-https-endpoint = HTTPS API endpoint
opt-right-default = Right (default)
opt-bottom = Bottom
opt-or-and-default = OR > AND (default)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (default)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = True peak (4× oversampling, default)
opt-sample-peak = Sample peak
opt-auto-per-doc = Auto (per-doc)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (default)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
dupe-group-summary = { $count } copies · { $bytes }
dupe-group-same-contents = Same contents · { $size }
status-comparing-contents = Comparing contents: { $done } of { $total } files
status-file-list = File list: { $name }
status-file-list-truncated = Showing the first 5,000 entries
refine-label = Within results
refine-input-label = Narrow the current results
refine-placeholder = Type to narrow, Enter to add
refine-count = { $shown } of { $total }
refine-remove-chip = Remove refinement { $term }
refine-clear = Clear
refine-close = Close refinement bar
menu-search-within-results = Search Within Results
ctx-menu-label = Result actions
ctx-open = Open
ctx-reveal = Reveal in file manager
ctx-view-hits = View hits in context
ctx-open-with = Open with
ctx-open-with-none = No registered applications
ctx-loading = Loading…
ctx-copy-contents = Copy contents
ctx-copy-as-file = Copy as file
ctx-copy-path-list = Copy path list
ctx-quote-lines = One per line
ctx-quote-quoted = Quoted
ctx-quote-space = Space separated
ctx-quote-escaped = Shell escaped
ctx-terminal-here = Open terminal here
ctx-delete = Delete…
verb-failed = { $verb } failed: { $error }
hitviewer-title = Hits in { $name }
hitviewer-no-matches = No matches
hitviewer-match-position = Match { $current } of { $total }
hitviewer-prev = Previous
hitviewer-next = Next
hitviewer-loading = Extracting…
hitviewer-extractor = Extracted by { $id }
hitviewer-truncated = Document truncated for display
hitviewer-keys = F3 next · Shift+F3 previous · Esc close
close = Close
toast-dismiss = Dismiss
toast-file-list-opened = Opened { $name } — { $count } entries
toast-file-list-open-failed = Could not open the file list: { $error }
toast-export-done = Exported { $written } results as { $format }
toast-export-lossy = Exported { $written } of { $total } results as { $format }
toast-export-failed = Export failed: { $error }
toast-search-failed = Search failed: { $error }
toast-new-window-failed = Could not open a new search window: { $error }
toast-settings-save-failed = Could not save settings: { $error }
toast-settings-reset-failed = Could not restore defaults: { $error }
toast-index-root-failed = Could not add { $path } to the index: { $error }
report-button = Report
report-unavailable = The report page could not be opened.
report-crashed = Freally Sourcerer stopped unexpectedly last time.
report-dismiss = Dismiss
settings-privacy-reports = Bug reports are offered only when Freally Sourcerer fails or crashes. Report opens the report page on freallyproducts.com in your browser, showing exactly what the report carries: where in the app it failed, the app version and your OS, with every file path cut down to the file's name. Nothing is sent unless you send it from that page.
logs-crash-drills = Crash-report drills
logs-simulate-crash = Simulate a crash report
logs-force-crash = Force a test crash and exit
updates-check-now = Check for updates now
updates-checking = Checking…
updates-last-checked = Last checked
updates-never-checked = Never
updates-current = You’re running the latest release ({ $current }).
updates-available = Version { $version } is available. You’re running { $current }.
updates-confirm-title = Install update
updates-confirm-body = Freally Sourcerer { $version } is available.\n\nYou’re running { $current }. Do you want to close Freally Sourcerer and install the new version now?
updates-confirm-yes = Yes, install it
updates-confirm-no = Not now
updates-installing = Downloading and installing { $version }… Freally Sourcerer will close.
updates-failed = Update failed: { $error }
updates-notes-heading = What’s new
toast-copied-paths = Copied { $count } paths
toast-copied-contents = Copied the contents of { $name }
toast-copied-files = Copied { $count } files
settings-node-custom-commands = Custom Commands
settings-custom-commands-hint = Commands you add here appear on the result right-click menu. Use { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } and { "{" }ext{ "}" } in the arguments.
settings-custom-commands-empty = No custom commands yet.
settings-custom-commands-unnamed = Unnamed command
settings-custom-commands-name = Name
settings-custom-commands-program = Program
settings-custom-commands-args = Arguments
settings-custom-commands-extensions = Only for extensions
settings-custom-commands-add = Add command
did-you-mean-label = Did you mean
menu-search-match-phonetic = Match CJK Phonetics

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Index Health…
health-title = Index health
health-loading = Reading index health…
health-all-good = Every watched location is up to date.
health-no-watched-roots = No folders are being indexed yet.
health-col-volume = Location
health-col-status = Status
health-col-lag = Lag
health-col-last-event = Last change
health-col-applied = Applied
health-col-dropped = Dropped
health-col-queue = Queue
health-status-live = Live
health-status-scan-only = Scan only
health-lag-value = { $last } ms (peak { $max } ms)
health-no-events-yet = No changes yet
health-never = Never
health-ago = { $secs }s ago
health-legend = Lag is the time from a change on disk to it appearing in results. Applied counts indexed events, with merged events in parentheses.
health-extraction-untracked = Content-extraction backlog is not tracked yet.
health-extraction-backlog = Content-extraction backlog: { $count }
health-fix-rebuild = Rebuild index
health-advice-journal-stream-reset = The operating system discarded the change stream on { $root }. Changes made in the meantime are missing from the index — a rebuild restores them.
health-advice-events-dropped = { $count } changes on { $root } arrived faster than they could be indexed and were dropped. A rebuild restores them.
health-advice-not-monitoring = Changes on { $root } are not being tracked, so results update only when the folder is rescanned.
health-advice-high-lag = Changes on { $root } are taking up to { $count } ms to appear in results.
health-advice-queue-saturated = The change queue for { $root } is nearly full ({ $count } waiting); changes may start being dropped.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = offline — { $name }
results-similarity-score = similarity { $score }
results-offline-badge-title = The drive this file is on is not connected. The entry comes from Freally Sourcerer's catalog of that device.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Undo
menu-edit-redo = Redo
menu-edit-bulk-rename = Rename…
rename-title = Rename { $count } selected
rename-find = Find
rename-replace = Replace with
rename-use-regex = Regular expression
rename-ignore-case = Ignore case
rename-part = Apply to
rename-part-stem = Name without extension
rename-part-full = Whole file name
rename-case = Case
rename-case-none = Unchanged
rename-case-lower = lower case
rename-case-upper = UPPER CASE
rename-case-title = Title Case
rename-counter-start = Counter from
rename-hint = Use { "{" }n{ "}" } for a counter, { "{" }n:03{ "}" } to pad it. With regular expressions on, $1 inserts a capture group.
rename-col-before = Before
rename-col-after = After
rename-col-status = Status
rename-status-ok = Will rename
rename-status-unchanged = Unchanged
rename-status-invalid = Invalid name
rename-status-collision = Two files would share this name
rename-status-exists = A file already has this name
rename-invalid-empty = Name would be empty
rename-invalid-path-separator = Name cannot contain a folder separator
rename-invalid-dot-name = Name cannot be . or ..
rename-invalid-forbidden-character = Name contains a character files cannot have
rename-invalid-reserved-name = Name is reserved by the operating system
rename-invalid-bad-pattern = The search pattern is not valid
rename-summary = { $count } files will be renamed.
rename-blocked = Fix the highlighted rows before renaming. Nothing is changed until then.
rename-apply = Rename
rename-toast-done = Renamed { $count } files
rename-nothing-selected = Select some results first.
ops-toast-undone = Undone — { $count } files put back
ops-toast-redone = Redone — { $count } files renamed again
about-portable-on = Portable mode is on
about-portable-hint = Your index, settings and bookmarks stay in this folder. Nothing is written to this computer.
settings-results-natural-sort = Natural sort (file2 before file10)
menu-search-ignore-punctuation = Ignore Punctuation
menu-search-ignore-whitespace = Ignore Whitespace
regex-builder-title = Regular expression builder
regex-builder-placeholder = Type a pattern, e.g. ^report-\d+
regex-builder-match-count = { $matched } of { $total } shown names match
regex-builder-no-results = Run a search first — the builder tests your pattern against the names on screen.
regex-builder-cheatsheet = Cheat sheet
regex-builder-flavor-note = Rust syntax. No backreferences and no lookaround — the search engine does not support them.
regex-builder-use = Use this pattern
regex-cheat-any = Any single character
regex-cheat-classes = Digit, word character, whitespace
regex-cheat-set = One of a set, or none of a set
regex-cheat-repeat = None or more, one or more, optional
regex-cheat-count = Exactly, at least, or a range
regex-cheat-anchor = Start and end of the name
regex-cheat-alt = Either one or the other
regex-cheat-inline-flag = Ignore case from here on
regex-cheat-noncapturing = Group without capturing
regex-cheat-escape = Escape a special character
quicklook-title = Large Preview
quicklook-position = { $at } of { $total }
quicklook-hint = Arrow keys move through results · Space or Esc closes
quicklook-open-native = Open in macOS Quick Look
menu-view-sidebar = Sidebar
sidebar-title = Sidebar
sidebar-bookmarks = Bookmarks
sidebar-filters = Filters
sidebar-volumes = Volumes
sidebar-recent = Recent searches
sidebar-no-bookmarks = No bookmarks yet
sidebar-no-volumes = No volumes indexed
sidebar-no-recent = Nothing yet
sidebar-clear-recent = Clear
menu-tools-permission-health = Permission Health…
permissions-title = Permission health
permissions-all-clear = Everything you asked Freally Sourcerer to index was readable.
permissions-summary = { $denied } folders could not be read because access was denied, and { $other } failed for other reasons. Files inside them are not in the index and will not appear in results.
permissions-truncated = { $dropped } more were counted but not listed.
permissions-how-to-fix = How to fix this
permissions-by-volume = Where
permissions-group-counts = { $denied } denied · { $other } other
permissions-macos-granted = Freally Sourcerer already has Full Disk Access. The folders below are protected by something else — check their ownership and permissions.
permissions-macos-steps = macOS protects these folders until you grant Full Disk Access. Open Privacy & Security → Full Disk Access, switch Freally Sourcerer on, then quit and reopen Freally Sourcerer and rescan.
permissions-macos-open-settings = Open Full Disk Access settings
permissions-macos-undetermined = Freally Sourcerer could not tell whether Full Disk Access is already granted, so this may not be the problem.
permissions-linux-steps = These paths are not readable by your user. Check the folder's owner and mode, or mount the filesystem with permissions your account can traverse. Indexing system-wide paths may need the daemon to run with elevated privileges.
permissions-windows-steps = A Windows access rule denies your account. Open the folder's Properties → Security to see which rule applies, or run the index service as a user that can read it.
permissions-generic-steps = The operating system refused to read these paths. Check their permissions.
status-paths-skipped = { $count } folders skipped
media-open-externally = Open in the system player
media-play-pause = Play or pause
media-seek = Seek
media-loop = Loop
media-volume = Volume

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — the property lens.
#
# Property *names* are deliberately absent from this file: they are
# derived from the registry key (`aspect-ratio` renders as "Aspect
# ratio") in every locale. Seventy names across eighteen languages is a
# translation job rather than a code change, and a guessed translation
# of "chroma subsampling" would be worse than the English key. The
# chrome around them is localised normally, below.
lens-property = Properties
settings-lp-blurb = Reads container headers — image dimensions, EXIF, document authors, binary architecture — the first time a query asks about a file, then caches the answer until the file changes.
settings-lp-enable = Enable the property lens
settings-lp-budget = Per-file extraction budget
section-lp-groups = Property groups
section-lp-columns = Columns
settings-lp-auto-layouts = Switch columns automatically when a single type filter is picked
section-lp-sqlite = SQLite databases
settings-lp-sqlite-blurb = Table and column names are always indexed. Row contents are not, unless you turn this on — a database in a downloads folder is somebody's application data.
settings-lp-sqlite-rows = Index the first rows of text columns
column-add = Add column
column-remove = Remove the { $name } column
stats-title = Result statistics
stats-open-hint = Show statistics for these results
stats-loading = Summarising…
stats-failed = Could not summarise these results: { $error }
stats-truncated = Counted the first 200,000 matches; every number below is a floor.
stats-files = Files
stats-folders = Folders
stats-total-bytes = Total size
stats-dupe-groups = Duplicate groups
stats-dupe-freed = Freed by keeping one of each
stats-extremes = Extremes
stats-largest = Largest
stats-oldest = Oldest
stats-newest = Newest
stats-by-kind = By kind
stats-by-extension = By extension
yes = Yes
no = No

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Width
property-height = Height
property-dimensions = Dimensions
property-aspect-ratio = Aspect ratio
property-orientation = Orientation
property-megapixels = Megapixels
property-bit-depth = Bit depth
property-color-space = Color space
property-has-alpha = Has transparency
property-animated = Animated
property-frame-count = Frame count
property-progressive = Progressive
property-icc-profile = ICC profile
property-date-taken = Date taken
property-camera-make = Camera make
property-camera-model = Camera model
property-iso = ISO
property-aperture = Aperture
property-focal-length = Focal length
property-flash = Flash
property-has-gps = Has GPS
property-video-codec = Video codec
property-container = Container
property-duration = Duration
property-resolution = Resolution
property-framerate = Frame rate
property-video-bitrate = Video bitrate
property-audio-tracks = Audio tracks
property-subtitle-tracks = Subtitle tracks
property-author = Author
property-title = Title
property-subject = Subject
property-keywords = Keywords
property-page-count = Page count
property-word-count = Word count
property-created-with = Created with
property-binary-type = Binary type
property-product-name = Product name
property-company = Company
property-file-version = File version
property-product-version = Product version
property-signature = Signature
property-publisher = Publisher
property-package-name = Package name
property-package-version = Package version
property-package-arch = Package architecture
property-package-vendor = Package vendor
property-package-format = Package format
property-bundle-id = Bundle ID
property-link-target = Link target
property-link-args = Link arguments
property-link-type = Link type
property-broken-link = Broken link
property-entry-count = Entry count
property-compression-ratio = Compression ratio
property-encrypted-archive = Encrypted archive
property-multi-volume = Multi-volume
property-uncompressed-size = Uncompressed size
property-font-family = Font family
property-font-style = Font style
property-font-weight = Font weight
property-glyph-count = Glyph count
property-font-scripts = Scripts
property-font-embedding = Embedding
property-from = From
property-mail-to = To
property-mail-date = Date sent
property-attachment-count = Attachment count
property-message-count = Message count
property-table-count = Table count
property-table-names = Table names
property-column-names = Column names
property-row-count = Row count
property-artist = Artist
property-album-artist = Album artist
property-album = Album
property-genre = Genre
property-year = Year
property-track = Track
property-composer = Composer
property-loop = Loop
property-root-note = Root note
property-tempo = Tempo
property-beats = Beats

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = End User License Agreement
eula-version = Version { $version }
eula-intro = Please review the agreement below. You must accept it before using Freally Sourcerer.
eula-scroll-hint = Scroll to the end to enable "I Agree".
eula-thanks = Thanks for reading.
eula-agree = I Agree
eula-decline = Decline & Quit
eula-error = Could not record acceptance: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimize
titlebar-maximize = Maximize
titlebar-restore = Restore Down
titlebar-close = Close

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Preview of { $name }
peek-play = Play

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tags…
ctx-note = Note…
ctx-add-to-collection = Add to collection
ctx-new-collection = New collection…
ctx-remove-from-collection = Remove from collection
tags-title-one = Tags for { $name }
tags-title-many = Tags for { $count } files
tags-none = No tags yet.
tags-remove = Take { $tag } away
tags-keep = Keep { $tag }
tags-add-label = Add tags
tags-add-placeholder = work, urgent
tags-hint = Separate tags with commas. Tags are kept beside the index, never in the file.
note-title = Note for { $name }
note-label = Note
note-hint = An empty note takes the note away.
collection-new-title = New collection
collection-rename-title = Rename { $name }
collection-name-label = Name
collection-name-quote = A name cannot hold a double quote.
collection-delete-confirm = Delete the collection { $name }? Its files stay where they are.
sidebar-collections = Collections
sidebar-no-collections = None yet: right-click a result, then Add to collection.
sidebar-collection-rename = Rename { $name }
sidebar-collection-delete = Delete { $name }
annotation-failed = Not saved: { $error }
toast-tags-saved-one = Tags saved
toast-tags-saved-many = Tags saved on { $count } files
toast-note-saved = Note saved
toast-note-removed = Note taken away
toast-added-to-collection = Added { $count } to { $name }
toast-removed-from-collection = Took { $count } out of { $name }
toast-collection-renamed = Renamed to { $name }
toast-collection-deleted = Deleted { $name }

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Organize Macros…
macros-title = Macros
macros-hint = A macro stands for a search: name it here, then type its name and a colon in a search, as in work:. Write $1$ in its search to take one value, as in by:lovelace.
macros-empty = No macros yet.
macros-name = Name
macros-add = Add
macros-save = Save
macros-edit = Edit
macros-refused = Not kept: { $reason }
macros-query = Search

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Save Snapshot…
menu-search-snapshots = Snapshots…
snapshots-title = Snapshots
snapshots-save-label = Save the search on screen as
snapshots-save = Save Snapshot
snapshots-empty = No snapshots yet.
snapshots-meta = Files: { $count } · taken { $date }
snapshots-compare = Compare with Now
snapshots-since = Since “{ $name }”
snapshots-added = Added: { $count }
snapshots-gone = Gone: { $count }
snapshots-changed = Changed: { $count }
snapshots-unchanged = Nothing has changed since.
snapshots-refused = Not done: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Monitor This Search…
monitors-title = Monitors
monitors-add-label = Watch the search on screen as
monitors-add = Monitor
monitors-empty = No monitors yet.
monitors-new-count = New: { $count }
monitors-paused = Paused while Privacy mode is on
monitors-open = Open
monitors-opened = New since you last looked: { $count }
monitors-none-new = Nothing new since you last looked.
monitors-refused = Not done: { $reason }
monitors-toast = { $name }: { $count } new
sidebar-monitors = Monitors
sidebar-no-monitors = No monitors

## Build 9 (TASK-053): file hashes
checksum-ask = Finding this checksum reads { $files } files ({ $size }). Read them now?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Search
tui-hint = ↑↓ move · Tab next lens · Enter print the path · Esc quit
tui-type-to-search = Type to search
tui-searching = Searching…
tui-no-matches = No matches
tui-error = The indexer did not answer: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Catalogues
catalogues-hint = Every drive Sourcerer has indexed, plugged in or not. An unplugged drive's files stay findable; rename a catalogue to tell drives apart, or forget one you will not plug in again.
catalogues-empty = No drive has been indexed yet.
catalogues-online = Plugged in
catalogues-offline = Not plugged in
catalogues-name = Name
catalogues-rename = Rename
catalogues-mount = Mounted at
catalogues-last-seen = Last seen
catalogues-holds = Holds
catalogues-totals = Files: { $files } · { $size }
catalogues-forget = Forget…
catalogues-forget-plugged-in = A drive that is plugged in cannot be forgotten.
catalogues-forget-confirm = Forget “{ $name }”? Its files leave Sourcerer's index (files: { $files }, { $size }); the files on the drive are not touched. Plugged in again, it is indexed afresh.
catalogues-forgotten = Forgot “{ $name }” (files: { $files }).
catalogues-failed = The catalogues could not be changed: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Accessibility
a11y-hint = Colours that carry a meaning are repainted for the mode you choose; every meaning also has a word or a mark.
a11y-color-vision = Colour vision
a11y-color-vision-none = Standard
a11y-color-vision-red-green = Red-green
a11y-color-vision-blue-yellow = Blue-yellow
a11y-color-vision-mono = Monochrome
a11y-contrast = Contrast
a11y-contrast-system = Follow the system
a11y-contrast-normal = Normal
a11y-contrast-high = High
a11y-motion = Motion
a11y-motion-system = Follow the system
a11y-motion-on = Reduced
a11y-motion-off = Full
a11y-text-size = Text size

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Let your other PCs on the same home network search this PC's index. They see the names of files and folders, where they are, their sizes and dates, never what is inside a file. Only a PC on a private network address that holds the token gets in. Nothing listens until you turn it on, and nothing is announced on the network.
lan-enable = Let other PCs search this one
lan-listening = Listening on { $address }.
lan-not-listening = Not listening: { $error }
lan-off = Off: nothing listens.
lan-started = Other PCs can search this one now.
lan-fingerprint = This PC's certificate (the other PC shows the same when it first connects):
lan-token-section = Token
lan-token-once = The token, shown this once. Copy it to the other PC:
lan-token-copy = Copy the token
lan-token-copied = Token copied.
lan-token-kept = A token is set. It is shown only when it is made: make a new one if you need it again (the old one then stops working).
lan-token-none = A token is made when you first turn this on.
lan-token-made = New token made; the old one no longer works.
lan-failed = Failed: { $error }
lan-remotes-intro = The PCs this one has connected to, and the certificate each showed the first time. Forget one to connect to it afresh after it has made a new certificate.
lan-remotes-none = None yet. Tools › Connect to Another Sourcerer… connects to one.
lan-remotes-forget = Forget
lan-remotes-forget-named = Forget { $name }
lan-remotes-searched = searched now
connect-title = Connect to Another Sourcerer
connect-address = Address:
connect-token = Token:
connect-hint = The other PC's address on your home network, such as 192.168.1.20 (add :port if it is not 7437), and the token shown in its Options › Search From Another PC. Leave the token empty for a PC you have connected to before.
connect-go = Connect
connect-trust-question = This certificate answered. Compare it with the one in Options › Search From Another PC on that PC, and connect only if they match:
connect-trust = They match: connect
connect-connected = Now searching { $name }.
connect-error-address = That is not an address.
connect-error-unreachable = Could not reach it: { $error }
connect-error-changed = Its certificate has changed since you last connected. If that PC made a new one, forget it in Options › Other PCs, then connect again.
connect-error-token = The token was refused.
connect-error-tries = Too many wrong tokens: try again in a minute.
connect-error-not-connected = Not connected to another PC.
connect-error-refused = It refused: { $error }
results-remote-badge = on { $name }
results-remote-badge-title = Found on another PC: it opens on that PC, not this one
remote-open-there = { $name } is on { $pc }: open it on that PC.
