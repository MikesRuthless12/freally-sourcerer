import { openUrl } from "@tauri-apps/plugin-opener";

// The Help menu's links (`bootstrap.ts` opens them). Found 2026-11-16: every
// one pointed at the GitHub wiki of the app's private repository, which no one
// but the owner can open. They open the documentation on the public site.
const SITE = "https://freallyproducts.com/freally-sourcerer/";
const DOCS = `${SITE}documentation.html`;

export const HELP_URLS: Record<string, string> = {
  "help.help": DOCS,
  "help.search_syntax": `${DOCS}#syntax`,
  "help.regex_syntax": `${DOCS}#syntax-modes`,
  "help.audio_modifier_reference": `${DOCS}#lenses`,
  "help.similarity_modifier_reference": `${DOCS}#lenses`,
  "help.command_line_options": `${DOCS}#cli`,
  "help.website": SITE,
  // Where this points, if anywhere, is the owner's Open decision 18.
  "help.sponsor": "https://github.com/sponsors/MikesRuthless12"
};

/**
 * A Help item's page, opened in the person's browser through the opener
 * plugin. ⛔ Never `files_open`: that opens only a file the current search
 * found, so it refused every link (found 2026-11-16: the whole Help menu
 * opened nothing).
 */
export async function openHelp(id: string): Promise<void> {
  const url = HELP_URLS[id];
  if (!url) throw new Error(`no page for ${id}`);
  await openUrl(url);
}