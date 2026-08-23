// UI-side formatters. Keep them deterministic; tests pin against them.

/** View → Display format → Size format. `auto_binary` matches voidtools
 *  Everything's behavior (picks the unit that fits); `auto_decimal` does
 *  the same in powers of a thousand, the way a disk vendor counts; the
 *  fixed units force KB / MB / GB regardless of magnitude.
 *
 *  The vocabulary is the settings schema's
 *  ([`SizeFormatChoice`](../ipc/types)), so a caller passes what the
 *  user chose without a translation step in between. It used not to be:
 *  every call site cast its way past the mismatch, and the two values
 *  the formatter did not know — `b` and `auto_decimal` — fell through
 *  and rendered as `auto_binary`. Two of the six settings did nothing. */
export type SizeFormat = "auto_binary" | "auto_decimal" | "b" | "kb" | "mb" | "gb";

export function formatBytes(n: number, fmt: SizeFormat = "auto_binary"): string {
  if (!Number.isFinite(n) || n < 0) return "—";
  if (fmt === "b") return `${n.toLocaleString()} B`;
  if (fmt === "kb") return `${(n / 1024).toFixed(1)} KB`;
  if (fmt === "mb") return `${(n / 1024 / 1024).toFixed(2)} MB`;
  if (fmt === "gb") return `${(n / 1024 / 1024 / 1024).toFixed(2)} GB`;
  // Pick the unit that fits, in the base the user asked for.
  const step = fmt === "auto_decimal" ? 1000 : 1024;
  if (n < step) return `${n} B`;
  const units =
    fmt === "auto_decimal" ? ["kB", "MB", "GB", "TB"] : ["KB", "MB", "GB", "TB"];
  let v = n / step;
  let i = 0;
  while (v >= step && i < units.length - 1) {
    v /= step;
    i++;
  }
  return `${v.toFixed(v < 10 ? 1 : 0)} ${units[i]}`;
}

/// JS `Date` max ≈ ±8.64e15 ms (1970 ± ~285 000 years). Values past
/// that point produce `Invalid Date` whose getters return NaN, which
/// is how we used to render `NaN-NaN-NaN NaN:NaN` for rows whose
/// `mtime_ns` was missing or had wrapped through a u64 cast on the
/// daemon side.
const MAX_DATE_MS = 8_640_000_000_000_000;

export function formatDateMs(ms: number | null | undefined): string {
  if (ms === null || ms === undefined) return "—";
  if (!Number.isFinite(ms)) return "—";
  // ms = 0 is "Jan 1 1970" — the daemon's standard "unknown timestamp"
  // sentinel after PR #17's mtime clamp. Render as em-dash rather than
  // an actual 1970 date that would mislead the user.
  if (ms <= 0) return "—";
  if (ms > MAX_DATE_MS) return "—";
  const d = new Date(ms);
  if (Number.isNaN(d.getTime())) return "—";
  const yyyy = d.getFullYear();
  const mm = String(d.getMonth() + 1).padStart(2, "0");
  const dd = String(d.getDate()).padStart(2, "0");
  const hh = String(d.getHours()).padStart(2, "0");
  const mi = String(d.getMinutes()).padStart(2, "0");
  return `${yyyy}-${mm}-${dd} ${hh}:${mi}`;
}

export function formatCount(n: number): string {
  return n.toLocaleString();
}

export function formatLensTiming(ms: number): string {
  if (ms < 1) return "<1 ms";
  return `${Math.round(ms)} ms`;
}

/** Seconds as `m:ss`. Used by the media player's transport and by
 *  SRC-N06's `duration` column, which are the same number shown in two
 *  places and should not drift apart. */
export function formatClock(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const m = Math.floor(seconds / 60);
  const s = Math.floor(seconds % 60);
  return `${m}:${String(s).padStart(2, "0")}`;
}
