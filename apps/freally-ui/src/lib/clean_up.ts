// Build 7 (TASK-041A): the disk clean-up. Keep one of each group of duplicates and select the rest;
// Delete sends what is selected to the Recycle Bin (the Trash elsewhere) after saying how many and
// naming them, and Edit › Undo brings it back where the platform can (Windows, Linux).

/** Which copy of each group is kept. */
export type Keep = "oldest" | "newest" | "shortest";

interface Row {
  file_id: string;
  path: string;
  modified_ms: number;
}

interface Group {
  start: number;
  len: number;
}

/** Every row of each group but the kept one, by id. Ties are broken by path, so the same copy is
 *  kept every time. */
export function allButOne(hits: Row[], groups: Group[], keep: Keep): string[] {
  const better = (a: Row, b: Row): number => {
    const by =
      keep === "oldest"
        ? a.modified_ms - b.modified_ms
        : keep === "newest"
          ? b.modified_ms - a.modified_ms
          : a.path.length - b.path.length;
    return by !== 0 ? by : a.path < b.path ? -1 : a.path > b.path ? 1 : 0;
  };
  return groups.flatMap((g) => {
    const rows = hits.slice(g.start, g.start + g.len);
    if (rows.length < 2) return [];
    const kept = [...rows].sort(better)[0]!;
    return rows.filter((r) => r !== kept).map((r) => r.file_id);
  });
}

/** How many names Delete's question shows before "…". */
const NAMED = 5;

/** The names Delete's question shows: the first five, one a line, and "…" when there are more. */
export function deleteNames(paths: string[]): string {
  const names = paths.slice(0, NAMED).map((p) => p.split(/[\\/]/).pop() ?? p);
  return [...names, ...(paths.length > NAMED ? ["…"] : [])].join("\n");
}

/** Whether the trash is Windows' Recycle Bin (the question names it). */
export function recycleBin(): boolean {
  return typeof navigator !== "undefined" && (navigator.platform || "").toLowerCase().startsWith("win");
}

/** Whether a key press is the Delete key acting on the results: the focus in the results list or
 *  nowhere in particular (the page itself); never in a field (it deletes a character there), a
 *  dialog or a menu, and never with a modifier held. */
export function deleteKeyActs(ev: KeyboardEvent): boolean {
  if (ev.key !== "Delete" || ev.ctrlKey || ev.altKey || ev.metaKey || ev.shiftKey) return false;
  const el = ev.target as HTMLElement | null;
  if (!el || el === document.body || el === document.documentElement) return true;
  return el.closest?.('[data-testid="results"]') != null && el.closest('[role="dialog"], [role="menu"], input, textarea, select, [contenteditable="true"]') == null;
}
