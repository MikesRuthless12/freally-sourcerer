// SRC-N01 — the property registry, as the UI sees it.
//
// A mirror of `freally_properties::PROPERTIES`. It is a second copy of
// one table, which is a thing worth avoiding and is avoided everywhere
// it can be: the daemon sends *values* keyed by these strings and never
// the table itself, so the alternative would be a startup round trip
// before the first column could render.
//
// The two copies are held together by a Rust test —
// `crates/freally-properties/tests/ui_registry_lockstep.rs` reads this
// file and asserts the key sets match. A property added on one side and
// not the other fails the build rather than rendering a blank column.
//
// **Labels are derived, not translated.** `aspect-ratio` shows as
// "Aspect ratio" in every locale. Seventy-odd property names across
// eighteen locales is a translation job, not a code change, and a
// machine-guessed Hungarian for "chroma subsampling" would be worse
// than the English key it replaced. The UI chrome around them — the
// panel, the menus, the popover — is localised normally.

export type PropertyKind = "int" | "float" | "text" | "bool" | "date";

export type PropertyGroup =
  | "image"
  | "exif"
  | "video"
  | "document"
  | "binary"
  | "package"
  | "link"
  | "archive"
  | "font"
  | "email"
  | "sqlite";

export interface PropertySpec {
  /** DSL key, column id suffix, and JSON key in `QueryHit.props`. */
  key: string;
  kind: PropertyKind;
  group: PropertyGroup;
  /** True when an older modifier owns the bare spelling of this key. */
  shadowed?: boolean;
}

export const PROPERTY_GROUPS: PropertyGroup[] = [
  "image",
  "exif",
  "video",
  "document",
  "binary",
  "package",
  "link",
  "archive",
  "font",
  "email",
  "sqlite"
];

export const PROPERTIES: PropertySpec[] = [
  // SRC-N02 / N04 — image containers
  { key: "width", kind: "int", group: "image" },
  { key: "height", kind: "int", group: "image" },
  { key: "dimensions", kind: "text", group: "image" },
  { key: "aspect-ratio", kind: "float", group: "image" },
  { key: "orientation", kind: "text", group: "image" },
  { key: "megapixels", kind: "float", group: "image" },
  { key: "bit-depth", kind: "int", group: "image" },
  { key: "color-space", kind: "text", group: "image" },
  { key: "has-alpha", kind: "bool", group: "image" },
  { key: "animated", kind: "bool", group: "image" },
  { key: "frame-count", kind: "int", group: "image" },
  { key: "progressive", kind: "bool", group: "image" },
  { key: "icc-profile", kind: "bool", group: "image" },
  // SRC-N03 — EXIF
  { key: "date-taken", kind: "date", group: "exif" },
  { key: "camera-make", kind: "text", group: "exif" },
  { key: "camera-model", kind: "text", group: "exif" },
  { key: "iso", kind: "int", group: "exif" },
  { key: "aperture", kind: "float", group: "exif" },
  { key: "focal-length", kind: "float", group: "exif" },
  { key: "flash", kind: "bool", group: "exif" },
  { key: "has-gps", kind: "bool", group: "exif" },
  // SRC-N05 — video
  { key: "video-codec", kind: "text", group: "video" },
  { key: "container", kind: "text", group: "video" },
  { key: "duration", kind: "float", group: "video", shadowed: true },
  { key: "resolution", kind: "text", group: "video" },
  { key: "framerate", kind: "float", group: "video" },
  { key: "video-bitrate", kind: "int", group: "video" },
  { key: "audio-tracks", kind: "int", group: "video" },
  { key: "subtitle-tracks", kind: "int", group: "video" },
  // SRC-N08 — documents
  { key: "author", kind: "text", group: "document" },
  { key: "title", kind: "text", group: "document" },
  { key: "subject", kind: "text", group: "document" },
  { key: "keywords", kind: "text", group: "document" },
  { key: "page-count", kind: "int", group: "document" },
  { key: "word-count", kind: "int", group: "document" },
  { key: "created-with", kind: "text", group: "document" },
  // SRC-N09 — binaries
  { key: "binary-type", kind: "text", group: "binary" },
  { key: "product-name", kind: "text", group: "binary" },
  { key: "company", kind: "text", group: "binary" },
  { key: "file-version", kind: "text", group: "binary" },
  { key: "product-version", kind: "text", group: "binary" },
  { key: "signature", kind: "text", group: "binary" },
  { key: "publisher", kind: "text", group: "binary" },
  // SRC-N10 — installers
  { key: "package-name", kind: "text", group: "package" },
  { key: "package-version", kind: "text", group: "package" },
  { key: "package-arch", kind: "text", group: "package" },
  { key: "package-vendor", kind: "text", group: "package" },
  { key: "package-format", kind: "text", group: "package" },
  { key: "bundle-id", kind: "text", group: "package" },
  // SRC-N11 — shortcuts and links
  { key: "link-target", kind: "text", group: "link" },
  { key: "link-args", kind: "text", group: "link" },
  { key: "link-type", kind: "text", group: "link" },
  { key: "broken-link", kind: "bool", group: "link" },
  // SRC-N12 — archives
  { key: "entry-count", kind: "int", group: "archive" },
  { key: "compression-ratio", kind: "float", group: "archive" },
  { key: "encrypted-archive", kind: "bool", group: "archive" },
  { key: "multi-volume", kind: "bool", group: "archive" },
  { key: "uncompressed-size", kind: "int", group: "archive" },
  // SRC-N13 — fonts
  { key: "font-family", kind: "text", group: "font" },
  { key: "font-style", kind: "text", group: "font" },
  { key: "font-weight", kind: "int", group: "font" },
  { key: "glyph-count", kind: "int", group: "font" },
  { key: "font-scripts", kind: "text", group: "font" },
  { key: "font-embedding", kind: "text", group: "font" },
  // SRC-N14 — email
  { key: "from", kind: "text", group: "email" },
  { key: "mail-to", kind: "text", group: "email" },
  { key: "mail-date", kind: "date", group: "email" },
  { key: "attachment-count", kind: "int", group: "email" },
  { key: "message-count", kind: "int", group: "email" },
  // SRC-N15 — SQLite
  { key: "table-count", kind: "int", group: "sqlite" },
  { key: "table-names", kind: "text", group: "sqlite" },
  { key: "column-names", kind: "text", group: "sqlite" },
  { key: "row-count", kind: "int", group: "sqlite" }
];

const BY_KEY = new Map(PROPERTIES.map((p) => [p.key, p]));

export function propertyByKey(key: string): PropertySpec | undefined {
  return BY_KEY.get(key);
}

/** Column id for a property. `prop:` keeps the namespace separate from
 *  the six built-in column ids, which are bare words. */
export function propertyColumnId(key: string): string {
  return `prop:${key}`;
}

/** The property key inside a column id, or `null` for a built-in. */
export function propertyKeyOf(columnId: string): string | null {
  return columnId.startsWith("prop:") ? columnId.slice("prop:".length) : null;
}

/** `aspect-ratio` → `Aspect ratio`. See the note at the top of the file
 *  on why this is derived rather than translated. */
export function propertyLabel(key: string): string {
  const words = key.split("-");
  const head = words[0] ?? "";
  return [head.charAt(0).toUpperCase() + head.slice(1), ...words.slice(1)].join(" ");
}

/** Properties grouped for a menu, in registry order within each group. */
export function propertiesByGroup(): { group: PropertyGroup; items: PropertySpec[] }[] {
  return PROPERTY_GROUPS.map((group) => ({
    group,
    items: PROPERTIES.filter((p) => p.group === group)
  })).filter((g) => g.items.length > 0);
}

/** SRC-N06 — the automatic column set for a quick filter.
 *
 *  "Pictures shows dimensions, Video shows duration/resolution", from
 *  the roadmap. Only the kinds with an obvious answer are listed; the
 *  rest keep whatever profile the user had, because guessing at columns
 *  for `document:` would be churn rather than help. */
export const AUTO_LAYOUTS: Record<string, string[]> = {
  image: ["dimensions", "megapixels", "camera-model"],
  video: ["duration", "resolution", "video-codec"],
  audio: ["duration"],
  archive: ["entry-count", "compression-ratio"],
  executable: ["binary-type", "file-version", "signature"]
};
