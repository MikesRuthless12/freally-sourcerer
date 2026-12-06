// Stable IPC type contract — UI side. Mirrors the Rust commands in
// src-tauri/src/commands/. Phase 11 ships a mock backend; Phase 12+ swap the
// real freally-indexd implementation behind these types without touching
// the UI.

// ---- query.parse (real, routed to freally-query::parse_to_report) ----

export interface TokenSpan {
  start: number;
  end: number;
}

export type TokenKind =
  | { kind: "literal" }
  | { kind: "quoted" }
  | { kind: "wildcard" }
  | { kind: "regex" }
  | { kind: "modifier"; name: string }
  | { kind: "quick_filter"; name: string }
  | { kind: "lens_prefix"; lens: string }
  | { kind: "l_paren" }
  | { kind: "r_paren" }
  | { kind: "bang" }
  | { kind: "and" }
  | { kind: "or" }
  | { kind: "not" };

export interface TokenInfo {
  kind: TokenKind;
  span: TokenSpan;
  text: string;
}

export type ErrorCode =
  | "empty"
  | "unexpected_eof"
  | "unexpected_token"
  | "unbalanced_parens"
  | "invalid_regex"
  | "invalid_wildcard"
  | "unknown_modifier"
  | "invalid_modifier_value"
  | "strict_everything_violation"
  | "macro";

/** Build 9 (TASK-050): a name a search can use as `name:`, standing for `query`. */
export interface SearchMacro {
  name: string;
  query: string;
}

export interface ErrorInfo {
  span: TokenSpan;
  message: string;
  code: ErrorCode;
}

export type AstNode =
  | { kind: "literal"; text: string }
  | { kind: "wildcard"; raw: string }
  | { kind: "regex"; raw: string }
  | { kind: "modifier"; name: string; detail: unknown }
  | { kind: "quick_filter"; name: string }
  | { kind: "lens"; lens: string; inner: AstNode }
  | { kind: "and"; children: AstNode[] }
  | { kind: "or"; children: AstNode[] }
  | { kind: "not"; inner: AstNode }
  | { kind: "true" };

export interface ParseReport {
  source: string;
  strict_everything: boolean;
  ast: AstNode | null;
  tokens: TokenInfo[];
  errors: ErrorInfo[];
}

export interface ParseOpts {
  strict_everything: boolean;
  /** Search › Enable Regex: the whole search is one pattern, as the daemon reads it. */
  regex?: boolean;
}

// ---- query.run (mock) ----

export type LensId = "filename" | "content" | "audio" | "similarity";

export interface QueryHit {
  file_id: string;
  lens: LensId;
  name: string;
  path: string;
  ext: string;
  size: number;
  modified_ms: number;
  type: string;
  score: number;
  /** Win32 FILE_ATTRIBUTE_* bitmask. Bit 0x10 = FILE_ATTRIBUTE_DIRECTORY,
   *  used by ResultRow to render a folder icon. Optional for backward
   *  compat with older daemon responses. */
  attrs?: number;
  /** SRC-M14. Volume id this row was indexed from. Absent for rows
   *  indexed before M14 and for paths outside any known mount point. */
  volume?: string;
  /** Catalog display name for `volume`, when one is known. */
  volume_label?: string;
  /** True when the device this row came from is not currently attached —
   *  what the "offline — Orange WD 4TB" badge keys off. */
  volume_offline?: boolean;
  /** Build 13 (TASK-071): the other PC this row was found on. A row from another PC is
   *  never opened, previewed, renamed or moved here: its path is that PC's, not this one's. */
  remote?: string;
  /** SRC-N06. Property values for the columns this client asked for,
   *  keyed by registry key (`width`, `camera-model`, …). Absent when the
   *  active column profile has no property columns, which is the
   *  default. */
  props?: Record<string, number | string | boolean>;
}

// ---- bulk rename (SRC-M15) ----

export type NamePart = "stem" | "full";
export type CaseTransform = "none" | "lower" | "upper" | "title";

export interface RenameRule {
  find: string;
  replace: string;
  use_regex: boolean;
  ignore_case: boolean;
  case: CaseTransform;
  part: NamePart;
  counter_start: number;
  counter_step: number;
}

export type RenameStatus = "ok" | "unchanged" | "invalid" | "collision" | "exists";

export type InvalidReason =
  | "empty"
  | "path_separator"
  | "dot_name"
  | "forbidden_character"
  | "reserved_name"
  | "bad_pattern";

export interface RenameItem {
  from: string;
  from_name: string;
  to_name: string;
  status: RenameStatus;
  reason?: InvalidReason;
}

export interface RenamePreview {
  items: RenameItem[];
  will_apply: number;
  /** True when any row would collide, overwrite, or is invalid. Apply is
   *  refused by the backend in this state, not merely disabled here. */
  blocked: boolean;
}

export interface RenameOutcome {
  renamed: number;
  operation_id?: string;
}

// ---- undo / redo (SRC-M16) ----

export type OperationKind = "rename" | "bulk_rename" | "delete";
export type NotUndoable = "trash_restore_unsupported" | "source_changed";

export interface OperationItem {
  from: string;
  to: string;
}

export interface OperationEntry {
  id: string;
  kind: OperationKind;
  at_ms: number;
  items: OperationItem[];
  undone: boolean;
  undoable: boolean;
  not_undoable_reason?: NotUndoable;
}

export interface OperationListing {
  entries: OperationEntry[];
  /** What Ctrl+Z would act on; absent when there is nothing to undo. */
  undo_id?: string | null;
  redo_id?: string | null;
}

export interface UndoOutcome {
  moved: number;
  id: string;
}

/** SRC-M14 — one device Freally has indexed, attached or not. */
export interface CatalogInfo {
  id: string;
  name: string;
  mount_point: string;
  fs_kind: string;
  first_seen_ms: number;
  last_seen_ms: number;
  online: boolean;
}

export interface LensTimings {
  filename_ms: number;
  content_ms: number;
  audio_ms: number;
  similarity_ms: number;
  total_ms: number;
}

export interface QueryRunHandle {
  handle: string;
}

/** One application the OS registers for a file type (SRC-M04).
 *  Mirrors `shell_actions::AppHandler`. */
export interface AppHandler {
  /** Opaque OS launch token — never shown to the user. */
  id: string;
  name: string;
}

/** A user-defined result action (SRC-M06). Mirrors
 *  `shell_actions::CustomCommand`. */
export interface CustomCommand {
  id: string;
  name: string;
  program: string;
  /** Argument templates. `{path}` `{dir}` `{name}` `{stem}` `{ext}`
   *  expand per-invocation; each becomes one argv slot, never a shell
   *  command line. */
  args: string[];
  /** Lowercase extensions this command applies to. Empty = all files. */
  extensions: string[];
}

/** How a multi-selection path list is written to the clipboard
 *  (SRC-M05). Mirrors `commands::shell_verbs::QuoteStyle`. */
export type QuoteStyle = "lines" | "quoted" | "space_separated" | "escaped";

/** Interop formats Freally reads and writes (SRC-M03). Mirrors
 *  `freally_rpc::filelist::FileListFormat`. */
export type FileListFormat = "efu" | "csv" | "txt" | "m3u" | "m3u8" | "ndjson" | "json";

/** One row of an imported file list. Mirrors
 *  `freally_rpc::filelist::FileListEntry`. */
export interface FileListEntry {
  path: string;
  size: number;
  modified_ms: number;
  created_ms: number;
  attrs: number;
}

/** A contiguous run of hits that share a header row. Emitted by the
 *  SRC-M07 `dupe:` family; `start`/`len` index into `QueryBatch.hits`.
 *  Carries the shared values — the header text is localised and
 *  byte-formatted here, not in the daemon. */
export interface HitGroup {
  /** Shared file name, when the query grouped by name. */
  name?: string;
  /** Shared byte size, when the query grouped by size (or by content). */
  size?: number;
  /** SRC-N22: the members hold the same bytes (`dupe:content`). */
  content?: boolean;
  start: number;
  len: number;
}

export interface QueryBatch {
  handle: string;
  lens: LensId;
  hits: QueryHit[];
  done: boolean;
  /** Absent on pre-Build-1 daemons and on ungrouped queries. */
  groups?: HitGroup[];
}

/** A spelling correction for a query that matched nothing (SRC-M11).
 *  Mirrors `freally_rpc::dto::DidYouMean`. `query` is the original
 *  source with `typed` swapped for `suggested`, so accepting the
 *  suggestion is a single run with no re-parsing on this side. */
export interface DidYouMean {
  typed: string;
  suggested: string;
  query: string;
  distance: number;
}

/** How many rows one lens matched — not how many it sent. */
export interface LensTotal {
  lens: LensId;
  matched: number;
  /** True when the search stopped at its candidate ceiling, so `matched`
   *  is a floor. Render `1,000,000+`, not a number that looks exact. */
  truncated: boolean;
  /** SRC-N22, `dupe:content`: files that had another of their size to
   *  compare with, and how many this pass ran out of time for. */
  to_compare?: number;
  compare_left?: number;
  /** Build 9 (TASK-053): a checksum would read this many files and bytes,
   *  past what is read without asking; nothing was read. */
  ask_files?: number;
  ask_bytes?: number;
}

export interface QueryDone {
  handle: string;
  timings: LensTimings;
  /** Per-lens match counts. Empty on a pre-Build-4 daemon, in which case
   *  the caller counts the hits it received, as it did before. */
  totals?: LensTotal[];
  /** Absent on pre-Build-2 daemons, and whenever the query matched
   *  something or no plausible correction exists. */
  did_you_mean?: DidYouMean;
}

// ---- query.stats (SRC-N07) ----

/** One row of a breakdown — an extension, or a kind. */
export interface StatBreakdown {
  key: string;
  count: number;
  bytes: number;
}

/** The largest / oldest / newest row of a result set. */
export interface StatRow {
  name: string;
  path: string;
  size: number;
  modified_ms: number;
}

export interface StatBucket {
  label: string;
  count: number;
}

/** The distribution of one property across the result set. */
export interface StatHistogram {
  /** Registry key, so a bucket can be turned back into a query. */
  key: string;
  buckets: StatBucket[];
  /** Rows that carried this property at all. */
  counted: number;
}

/** What the status-bar result count opens onto. Numbers, not rendered
 *  text: the popover formats bytes with the user's size format and
 *  dates in their locale, like every other number on screen. */
export interface ResultStats {
  files: number;
  folders: number;
  total_bytes: number;
  by_extension: StatBreakdown[];
  by_kind: StatBreakdown[];
  largest?: StatRow;
  oldest?: StatRow;
  newest?: StatRow;
  histograms?: StatHistogram[];
  /** True when the summary stopped at its row ceiling, so every number
   *  is a floor. */
  truncated?: boolean;
  /** SRC-N24: a search that groups copies of the same size: its groups, and the bytes keeping one
   *  of each frees. Absent for any other search. */
  duplicates?: { groups: number; freed: number };
}

// ---- index.state ----

export type IndexPhase = "indexing" | "indexed" | "paused" | "error";

export interface IndexState {
  phase: IndexPhase;
  files_indexed: number;
  files_total: number;
  message: string;
}

// ---- index health (SRC-M13) ----

export type AdvisoryId =
  | "journal_stream_reset"
  | "events_dropped"
  | "not_monitoring"
  | "high_lag"
  | "queue_saturated";

export type AdvisorySeverity = "info" | "warning" | "critical";

export type AdvisoryFix = "none" | "rebuild_index";

export interface HealthAdvisory {
  id: AdvisoryId;
  severity: AdvisorySeverity;
  root?: string;
  count: number;
  fix: AdvisoryFix;
}

export interface VolumeHealth {
  root: string;
  label: string;
  monitoring: boolean;
  unavailable_reason?: string;
  events_seen: number;
  events_applied: number;
  events_dropped: number;
  events_coalesced: number;
  /** Unix ms; 0 means never. */
  last_event_ms: number;
  last_drop_ms: number;
  last_apply_ms: number;
  last_lag_ms: number;
  max_lag_ms: number;
  queue_depth: number;
  queue_capacity: number;
  stream_reset: boolean;
}

export interface IndexHealth {
  volumes: VolumeHealth[];
  /** Absent when the daemon runs no eager-extraction worker. */
  extraction_backlog?: number;
  advisories: HealthAdvisory[];
}

// ---- bookmarks ----

export interface Bookmark {
  id: string;
  name: string;
  query: string;
  created_ms: number;
  /** Type-filter chip set active when the bookmark was saved. Optional
   *  for forward compatibility — older bookmarks have no filters. */
  filters?: string[];
}

// ---- extractors ----

export type ExtractorMode = "eager" | "lazy" | "disabled";

export interface ExtractorInfo {
  id: string;
  display_name: string;
  mode: ExtractorMode;
  formats: string[];
}

// ---- settings ----

/** The six built-in columns. */
export type BuiltinColumnId = "name" | "path" | "size" | "modified" | "type" | "ext";

/** A column id: one of the six built-ins, or `prop:<registry key>`
 *  (SRC-N06). A string rather than a closed union because the property
 *  half is data-driven — the set grows with the registry, not with this
 *  file. `propertyKeyOf` in `lib/properties.ts` is what tells the two
 *  apart. */
export type ColumnId = BuiltinColumnId | (string & {});

export interface ColumnProfile {
  id: string;
  name: string;
  columns: { id: ColumnId; width_px: number; visible: boolean }[];
}

export type RowDensity = "compact" | "comfortable";

export type ThumbSize = "xl" | "l" | "m" | "details";

export interface SearchOpts {
  match_case: boolean;
  match_whole_word: boolean;
  match_path: boolean;
  match_diacritics: boolean;
  /** SRC-M12 — `wenjian` matches `文件`, romaji matches kana, lead
   *  jamo matches Hangul. Off by default: it widens what a query can
   *  hit, so it is opt-in like Match Diacritics beside it. */
  match_phonetic: boolean;
  /** SRC-M23 — `foobar` finds `foo-bar`, and `foo-bar` finds `foobar`.
   *  Punctuation is dropped from both sides before comparing. */
  ignore_punctuation: boolean;
  /** SRC-M23 — `myreport` finds `my report`. */
  ignore_whitespace: boolean;
  enable_regex: boolean;
}

export type OnTopMode = "never" | "always" | "while_searching";

export type LastValueOption = "use_last" | "on" | "off";
export type FilterChoice =
  | "use_last"
  | "all"
  | "audio"
  | "video"
  | "image"
  | "document"
  | "executable"
  | "archive";
export type SortChoice =
  | "use_last"
  | "name_asc"
  | "name_desc"
  | "path"
  | "size_asc"
  | "size_desc"
  | "modified_asc"
  | "modified_desc";
export type ViewChoice = "use_last" | "compact" | "comfortable" | "details" | "thumbnails";
export type IndexSourceChoice = "local" | "file_list" | "https_endpoint";
export type SingleClickOpenChoice = "system_settings" | "always_single" | "always_double";
export type UnderlineTitlesChoice = "system_settings" | "always" | "on_hover" | "never";
export type OperatorPrecedenceChoice = "or_first" | "and_first";
export type ResultListFocusChoice = "clamp" | "wrap" | "none";
export type LoadPriorityChoice = "high" | "normal" | "low" | "disabled";
export type SizeFormatChoice = "b" | "kb" | "mb" | "gb" | "auto_binary" | "auto_decimal";
export type SelectionRectChoice = "system" | "drag_select" | "none";
export type PreviewPaneChoice = "right" | "bottom" | "off";
export type AutoUpdateCadence = "default" | "weekly" | "monthly" | "off";
export type LogLevelChoice = "error" | "warn" | "info" | "debug" | "trace";
export type IntegrityPolicyChoice = "strict" | "lenient";
export type BackgroundThrottleChoice = "off" | "on_battery" | "always";
export type ContextMenuVisibility = "show" | "shift_only" | "hide";

export interface ContextMenuEntry {
  visibility: ContextMenuVisibility;
  command: string;
}

export interface ContextMenuConfig {
  open_folders: ContextMenuEntry;
  open_files: ContextMenuEntry;
  open_path: ContextMenuEntry;
  explore: ContextMenuEntry;
  explore_path: ContextMenuEntry;
  copy_name: ContextMenuEntry;
  copy_path: ContextMenuEntry;
  copy_full_name: ContextMenuEntry;
  reveal_in_freally: ContextMenuEntry;
  send_to_freally: ContextMenuEntry;
}

export interface RgbColor {
  r: number;
  g: number;
  b: number;
}

export interface ItemStateStyle {
  fg: RgbColor | null;
  bg: RgbColor | null;
  bold: boolean;
  italic: boolean;
}

export interface FontsAndColorsState {
  font: string;
  size_px: number;
  states: {
    normal: ItemStateStyle;
    highlighted: ItemStateStyle;
    current_sort: ItemStateStyle;
    current_sort_highlighted: ItemStateStyle;
    selected: ItemStateStyle;
    selected_highlighted: ItemStateStyle;
    inactive_selected: ItemStateStyle;
    inactive_selected_highlighted: ItemStateStyle;
  };
  per_lens_accent: Record<LensId, RgbColor | null>;
  theme_inheritance_toggle: boolean;
}

export interface KeyboardChord {
  command: string;
  binding: string;
}

export interface KeyboardState {
  new_window_hotkey: string;
  show_window_hotkey: string;
  toggle_window_hotkey: string;
  per_action: KeyboardChord[];
}

export interface IndexCoreSettings {
  database_location: string;
  multi_user_database_filename: boolean;
  compress_database: boolean;
  index_recent_changes: boolean;
  index_file_size: boolean;
  fast_size_sort: boolean;
  index_folder_size: boolean;
  fast_folder_size_sort: boolean;
  index_date_created: boolean;
  fast_date_created_sort: boolean;
  index_date_modified: boolean;
  fast_date_modified_sort: boolean;
  index_date_accessed: boolean;
  fast_date_accessed_sort: boolean;
  index_attributes: boolean;
  fast_attributes_sort: boolean;
  fast_path_sort: boolean;
  fast_extension_sort: boolean;
  integrity_policy: IntegrityPolicyChoice;
  memory_budget_mb: number;
  background_throttle: BackgroundThrottleChoice;
}

export interface FilenameLensSettings {
  trigram_aggressiveness: "low" | "normal" | "high";
  suffix_array_memory_mb: number;
  wildcard_expansion_limit: number;
  regex_timeout_ms: number;
}

export interface ContentLensSettings {
  enabled: boolean;
  per_format: Record<string, "eager" | "lazy" | "disabled">;
  time_budget_ms: number;
  memory_ceiling_mb: number;
  snippet_length: number;
  stop_words_language: string;
  re_extract_on_settings_change: boolean;
  verify_blob_checksums_on_read: boolean;
}

export interface AudioLensSettings {
  enabled: boolean;
  per_format: Record<string, "eager" | "lazy" | "disabled">;
  lufs_reference: "ebu_r128" | "atsc_a85" | "spotify" | "apple_music" | "broadcast_film";
  peak_compute: "true_peak" | "sample_peak";
  silence_threshold_dbfs: number;
  re_extract_on_modify: boolean;
}

/** SRC-N01 — Settings → Lenses → Properties. */
export interface PropertyLensSettings {
  enabled: boolean;
  /** Property groups the user switched off, by registry group name
   *  (`image`, `exif`, `font`, …). Empty is the default: everything on. */
  disabled_groups: string[];
  /** Per-extraction budget, in milliseconds. */
  budget_ms: number;
  /** SRC-N15 — index the first rows of `.db` text columns. Off. */
  sqlite_row_peek: boolean;
  /** SRC-N06 — apply a quick filter's automatic column set when it is
   *  clicked. */
  auto_layouts: boolean;
}

export interface SimilarityLensSettings {
  enabled: boolean;
  signature_size: 64 | 128 | 256;
  bands: 8 | 16 | 32;
  recall_threshold: number;
  result_cap: number;
}

export interface PrivacyAndUpdatesSettings {
  auto_update: AutoUpdateCadence;
  pre_release_channel: boolean;
  // crash_reports + telemetry are always-disabled per PRD §8.23.
}

export interface LogsAndDebugSettings {
  log_level: LogLevelChoice;
  log_file_location: string;
  log_retention_mb: number;
  show_debug_overlay: boolean;
}

export interface LocaleSettings {
  locale: string;
  date_format: "os" | "iso8601" | "rfc3339" | "custom";
  date_format_custom: string;
  number_format: "os" | "custom";
  thousands_separator: string;
  decimal_separator: string;
}

export interface SettingsState {
  // ---- General → UI (§8.2) ----
  theme: "system" | "light" | "dark";
  /** Options › UI › Run in background: closing the first window leaves the app in the tray
   *  (record 101, real since Build 13; off by default). */
  background_on_close: boolean;
  show_tray_icon: boolean;
  single_click_tray: boolean;
  open_new_window_from_tray: boolean;
  open_new_window_when_launching: boolean;
  search_as_you_type: boolean;
  select_search_on_mouse_click: boolean;
  focus_search_on_activate: boolean;
  full_row_select: boolean;
  single_click_open: SingleClickOpenChoice;
  underline_icon_titles: UnderlineTitlesChoice;
  row_density: RowDensity;
  show_timing_badges: boolean;
  animated_theme_crossfade: boolean;

  // ---- General → Accessibility (2026-12-05; the UI kit's ids, ui-kit/a11y.js) ----
  color_vision: "none" | "red-green" | "blue-yellow" | "mono";
  contrast: "system" | "normal" | "high";
  reduce_motion: "system" | "on" | "off";
  /** The whole interface's size, 1 to 2 (100 % to 200 %). */
  text_scale: number;

  // ---- General → Home (§8.3) ----
  default_match_case: LastValueOption;
  default_match_whole_word: LastValueOption;
  default_match_path: LastValueOption;
  default_match_diacritics: LastValueOption;
  default_match_regex: LastValueOption;
  default_search: string;
  default_filter: FilterChoice;
  default_sort: SortChoice;
  default_view: ViewChoice;
  default_index: IndexSourceChoice;
  default_file_list: string;
  default_https_endpoint: { url: string; token_fingerprint: string };
  default_lens_visibility: Record<LensId, boolean>;
  default_lens_result_limits: Record<LensId, number>;
  /** SRC-M06 user-defined result actions. */
  custom_commands: CustomCommand[];
  /** Build 9 (TASK-050): Search › Organize Macros, `name:` in a search. */
  macros: SearchMacro[];

  // ---- General → Search (§8.4) ----
  fast_ascii_search: boolean;
  match_path_when_term_contains_separator: boolean;
  match_whole_filename_with_wildcards: boolean;
  allow_literal_operators: boolean;
  allow_round_bracket_grouping: boolean;
  expand_environment_variables: boolean;
  replace_forward_with_backslashes: boolean;
  operator_precedence: OperatorPrecedenceChoice;
  strict_everything_mode: boolean;
  auto_detect_regex: boolean;
  modifier_completions: boolean;
  show_parse_tree_on_hover: boolean;

  // ---- General → Results (§8.5) ----
  hide_results_when_empty: boolean;
  clear_selection_on_search: boolean;
  close_window_on_execute: boolean;
  open_path_with_double_click_in_path_column: boolean;
  automatically_scroll_view: boolean;
  double_quote_copy_as_path: boolean;
  do_not_select_extension_when_renaming: boolean;
  sort_date_descending_first: boolean;
  sort_size_descending_first: boolean;
  /** SRC-M24 — read digit runs as numbers, so `file2` precedes `file10`. */
  natural_sort: boolean;
  /** SRC-M22 — the optional left sidebar (View → Sidebar). */
  show_sidebar: boolean;
  /** SRC-M22 — most-recent-first; empty when history is off. */
  recent_searches: string[];
  /** SRC-M22 — bookmark ids in the sidebar's drag order. */
  sidebar_bookmark_order: string[];
  result_list_focus: ResultListFocusChoice;
  load_icon_priority: LoadPriorityChoice;
  load_thumbnail_priority: LoadPriorityChoice;
  load_extended_information_priority: LoadPriorityChoice;
  group_by_lens: boolean;
  show_snippet_preview_inline: boolean;

  // ---- General → View (§8.6) ----
  double_buffer: boolean;
  alternate_row_color: boolean;
  show_row_mouseover: boolean;
  show_highlighted_search_terms: boolean;
  show_selected_item_in_status_bar: boolean;
  show_result_count_with_selection_count: boolean;
  show_size_in_status_bar: boolean;
  show_tooltips: boolean;
  update_display_immediately_after_scrolling: boolean;
  size_format: SizeFormatChoice;
  selection_rectangle: SelectionRectChoice;
  show_lufs_codec_length_badges: boolean;
  show_minhash_similarity_score: boolean;
  preview_pane: PreviewPaneChoice;
  /** The hover preview (the owner, 2026-11-18): shown at all; the rest it waits for, ms (250 to
   *  1500 in quarter seconds); a sound or a video played with its sound. */
  hover_preview: boolean;
  hover_preview_delay_ms: number;
  hover_preview_sound: boolean;

  // ---- General → Context Menu (§8.7) ----
  context_menu: ContextMenuConfig;

  // ---- General → Fonts & Colors (§8.8) ----
  fonts_and_colors: FontsAndColorsState;

  // ---- General → Keyboard (§8.9) ----
  keyboard: KeyboardState;

  // ---- Indexes top-level (§8.11) ----
  index_core: IndexCoreSettings;

  // ---- Lenses (§8.16-§8.19) ----
  lens_filename: FilenameLensSettings;
  lens_content: ContentLensSettings;
  lens_audio: AudioLensSettings;
  lens_property: PropertyLensSettings;
  lens_similarity: SimilarityLensSettings;

  // ---- Privacy & Updates (§8.23) ----
  privacy_and_updates: PrivacyAndUpdatesSettings;

  // ---- Logs & Debug (§8.24) ----
  logs_and_debug: LogsAndDebugSettings;

  // ---- Locale (§8.26) ----
  locale_settings: LocaleSettings;

  // ---- carry-over fields kept for back-compat ----
  locale: string;
  show_status_bar: boolean;
  show_preview: boolean;
  thumb_size: ThumbSize;
  active_column_profile: string;
  column_profiles: ColumnProfile[];
  lens_visibility: Record<LensId, boolean>;
  search_opts: SearchOpts;
  on_top: OnTopMode;
  zoom: number;
  hotkey: string;
  /** Read by nothing since Build 13 (TASK-071): the PC a window searches is the session's
   *  (`remote.svelte.ts`), never saved. Kept so a settings file written before still loads
   *  (the app's `SettingsState` requires it). */
  endpoint: { name: string; kind: "local" | "remote" };
  extractor_modes: Record<string, "eager" | "lazy" | "disabled">;
  first_run_complete: boolean;
  privacy_mode: boolean;
  /** Persisted window size from the View → Window Size menu, restored on launch. */
  window_size?: { w: number; h: number };
}

// ---- files ----

export interface PreviewPayload {
  kind: "text" | "image" | "unsupported";
  text?: string;
  data_url?: string;
  message?: string;
}

// ---- volumes (Phase 12) ----

export type VolumeStatus = "indexed" | "indexing" | "paused" | "offline" | "error";

export interface VolumeInfo {
  /** Where the volume is mounted — reusable, and what per-volume
   *  settings are keyed on. */
  id: string;
  /** Which physical device this is (serial / filesystem UUID / volume
   *  label). SRC-M14 keys catalogs on this so a drive that returns on a
   *  different letter is still the same catalog. Empty when the platform
   *  cannot tell. */
  device_id?: string;
  label: string;
  mount_point: string;
  fs_kind: string;
  used_bytes: number;
  total_bytes: number;
  status: VolumeStatus;
  indexed: boolean;
  journal_enabled: boolean;
  journal_buffer_kb: number;
  allocation_delta_kb: number | null;
  include_only: string | null;
  load_recent_changes: boolean;
  monitor_changes: boolean;
}

export interface VolumeUpdate {
  id: string;
  indexed?: boolean;
  journal_enabled?: boolean;
  journal_buffer_kb?: number;
  allocation_delta_kb?: number;
  include_only?: string;
  load_recent_changes?: boolean;
  monitor_changes?: boolean;
}

// ---- folders (Phase 12) ----

export type RescanSchedule =
  | { kind: "at_time"; hour: number; minute: number }
  | { kind: "every_hours"; hours: number }
  /** Build 13 (TASK-072): a network folder's, every 30 minutes unless the person says (5 to 1440). */
  | { kind: "every_minutes"; minutes: number }
  | { kind: "never" };

export interface WatchedFolder {
  id: string;
  path: string;
  monitor_changes: boolean;
  buffer_kb: number;
  rescan_on_full_buffer: boolean;
  rescan_schedule: RescanSchedule;
  /** Build 13 (TASK-072): on another machine, as the indexer says: rescanned, never watched. */
  network?: boolean;
}

// ---- excludes (Phase 12) ----

export interface ExcludeRules {
  exclude_hidden: boolean;
  exclude_system: boolean;
  list_enabled: boolean;
  folders: string[];
  include_only_files: string | null;
  exclude_files: string | null;
}

// ---- network (Phase 12) ----

/** Build 13 (TASK-070): the server another PC searches, as the indexer reports it
 *  (`freally-indexd/src/lan.rs`, `Status`). */
export interface NetworkStatus {
  /** As the person left it. */
  server_on: boolean;
  /** Where it listens now; null while it does not. */
  listening: string | null;
  bind: string;
  port: number;
  /** This PC's certificate, to compare on the other PC; null until it first started. */
  fingerprint: string | null;
  token_set: boolean;
  /** Why it is not listening though it is on. */
  error: string | null;
}

// ---- custom extractors (Phase 12) ----

export interface SandboxView {
  network: boolean;
  filesystem_write: boolean;
  clock: boolean;
}

export interface CustomExtractorEntry {
  id: string;
  display_name: string;
  version: string;
  hash_blake3: string;
  formats: string[];
  time_budget_ms: number;
  memory_budget_mb: number;
  trusted: boolean;
  sandbox_view: SandboxView;
}

// ---- history (Phase 12) ----

export interface PerLensHistory {
  filename: boolean;
  content: boolean;
  audio: boolean;
  similarity: boolean;
}

export interface HistoryConfig {
  search_history_enabled: boolean;
  search_history_keep_days: number;
  run_history_enabled: boolean;
  run_history_keep_days: number;
  privacy_mode: boolean;
  per_lens: PerLensHistory;
}

export type HistoryUpdate = Partial<HistoryConfig>;

/** Build 11 (TASK-060): one file's runs from the app (`run_history.rs`). */
export interface Run {
  count: number;
  /** When it last ran, in milliseconds since the Unix epoch. */
  last_ms: number;
}
