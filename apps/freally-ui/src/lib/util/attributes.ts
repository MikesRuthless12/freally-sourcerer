// Build 10 (TASK-056): a file's Windows attributes as Explorer and Everything spell them, one letter
// each in their order (read-only, hidden, system, directory, archive, compressed, encrypted), for
// View › Sort by › Attributes.

const LETTERS: ReadonlyArray<readonly [number, string]> = [
  [0x1, "R"],
  [0x2, "H"],
  [0x4, "S"],
  [0x10, "D"],
  [0x20, "A"],
  [0x800, "C"],
  [0x4000, "E"]
];

/** The letters for the attribute bits `attrs`; empty for none or unknown. */
export function attributeLetters(attrs: number | undefined): string {
  if (!attrs) return "";
  return LETTERS.filter(([bit]) => (attrs & bit) !== 0)
    .map(([, letter]) => letter)
    .join("");
}
